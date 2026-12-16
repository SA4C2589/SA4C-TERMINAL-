use crate::buffer::{Buffer, Pos};
use crate::config::*;
use crate::theme::Theme;
use crate::util::{self, is_word};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use regex::RegexBuilder;
use unicode_width::UnicodeWidthChar;

pub fn char_w(ch: char, col: usize, tw: usize) -> usize {
    if ch == '\t' { tw - col % tw } else { UnicodeWidthChar::width(ch).unwrap_or(1) }
}

pub fn segments(line: &[char], tw: usize, wrap: bool, tabw: usize, extra: bool) -> Vec<(usize, usize)> {
    if !wrap || tw < 2 { return vec![(0, line.len())]; }
    let (mut segs, mut start, mut w) = (Vec::new(), 0usize, 0usize);
    for (i, &ch) in line.iter().enumerate() {
        let mut cw = char_w(ch, w, tabw);
        if w + cw > tw && i > start { segs.push((start, i)); start = i; w = 0; cw = char_w(ch, 0, tabw); }
        w += cw;
    }
    segs.push((start, line.len()));
    if extra && w >= tw && !line.is_empty() { segs.push((line.len(), line.len())); }
    segs
}

pub enum Matcher { Plain(Vec<char>, bool), Re(regex::Regex) }

impl Matcher {
    /// All non-empty matches in a line as (start, end) char indices.
    pub fn find_all(&self, line: &[char]) -> Vec<(usize, usize)> {
        match self {
            Matcher::Plain(q, ci) => Editor::find_in_line(line, q, *ci).into_iter().map(|m| (m, m + q.len())).collect(),
            Matcher::Re(re) => {
                let s: String = line.iter().collect();
                let starts: Vec<usize> = s.char_indices().map(|(i, _)| i).collect();
                let idx = |b: usize| starts.binary_search(&b).unwrap_or_else(|x| x).min(line.len());
                re.find_iter(&s).filter(|m| m.start() < m.end()).map(|m| (idx(m.start()), idx(m.end()))).collect()
            }
        }
    }
}

/// Where position `p` ends up after deleting [a,b) and inserting `t` at `a`.
pub fn map_pos(p: Pos, a: Pos, b: Pos, t: &str) -> Pos {
    let mut q = p;
    if p >= b { q = if p.0 == b.0 { (a.0, a.1 + p.1 - b.1) } else { (p.0 - (b.0 - a.0), p.1) }; }
    else if p > a { q = a; }
    if !t.is_empty() && q > a {
        let nl = t.matches('\n').count();
        let last = t.rsplit('\n').next().unwrap_or("").chars().count();
        return if q.0 == a.0 { if nl == 0 { (q.0, q.1 + last) } else { (q.0 + nl, last + q.1 - a.1) } } else { (q.0 + nl, q.1) };
    }
    q
}

pub fn norm_chord(s: &str) -> String {
    let mut rest = s.trim().to_lowercase();
    let (mut c, mut a, mut sh) = (false, false, false);
    loop {
        let try_strip = |rest: &str, names: &[&str]| -> Option<String> {
            names.iter().find_map(|n| rest.strip_prefix(*n).map(|r| r.to_string()))
        };
        if let Some(r) = try_strip(&rest, &["ctrl-", "control-"]) { c = true; rest = r; continue; }
        if let Some(r) = try_strip(&rest, &["alt-", "meta-", "opt-"]) { a = true; rest = r; continue; }
        if let Some(r) = try_strip(&rest, &["shift-"]) { sh = true; rest = r; continue; }
        break;
    }
    format!("{}{}{}{}", if c { "ctrl-" } else { "" }, if a { "alt-" } else { "" }, if sh { "shift-" } else { "" }, rest)
}

pub fn chord_of(k: &KeyEvent) -> String {
    let m = k.modifiers;
    let (ctrl, alt, mut shift) = (m.contains(KeyModifiers::CONTROL), m.contains(KeyModifiers::ALT), m.contains(KeyModifiers::SHIFT));
    let name: String = match k.code {
        KeyCode::Char(c) => {
            if c.is_uppercase() { shift = true; }
            let lc = c.to_lowercase().next().unwrap_or(c);
            if ctrl {
                match lc { '4' => "\\".into(), '5' => "]".into(), '6' => "^".into(), '7' | '_' => "/".into(), _ => lc.to_string() }
            } else if lc == ' ' { "space".into() } else { lc.to_string() }
        }
        KeyCode::Enter => "enter".into(), KeyCode::Tab => "tab".into(),
        KeyCode::BackTab => { shift = true; "tab".into() }
        KeyCode::Backspace => "backspace".into(), KeyCode::Delete => "delete".into(), KeyCode::Esc => "esc".into(),
        KeyCode::Left => "left".into(), KeyCode::Right => "right".into(), KeyCode::Up => "up".into(), KeyCode::Down => "down".into(),
        KeyCode::Home => "home".into(), KeyCode::End => "end".into(), KeyCode::PageUp => "pageup".into(),
        KeyCode::PageDown => "pagedown".into(), KeyCode::Insert => "insert".into(),
        KeyCode::F(n) => format!("f{n}"),
        _ => "?".into(),
    };
    format!("{}{}{}{}", if ctrl { "ctrl-" } else { "" }, if alt { "alt-" } else { "" }, if shift { "shift-" } else { "" }, name)
}

#[derive(Clone, PartialEq)]
pub enum PromptKind { Find, ReplaceFind, ReplaceWith(String), Goto, SaveAs, Open, Shell, Grep, ConfirmQuit, ConfirmClose }
pub struct Prompt { pub kind: PromptKind, pub label: String, pub text: Vec<char>, pub cur: usize, pub origin: Pos, pub fresh: bool }

#[derive(Clone, Copy, PartialEq)]
pub enum PickKind { Command, File, Buffer, Theme, Grep }
pub struct PickItem { pub label: String, pub detail: String, pub data: String }
pub struct Picker { pub kind: PickKind, pub title: String, pub items: Vec<PickItem>, pub query: Vec<char>, pub filtered: Vec<usize>, pub sel: usize }

pub struct TreeEntry { pub path: PathBuf, pub name: String, pub depth: usize, pub is_dir: bool, pub expanded: bool }
pub struct Sidebar { pub visible: bool, pub focus: bool, pub entries: Vec<TreeEntry>, pub sel: usize, pub scroll: usize, pub expanded: HashSet<PathBuf>, pub root: PathBuf }

#[derive(Default, Clone, Copy)]
pub struct Layout { pub main_y: usize, pub main_h: usize, pub side_w: usize, pub gutter_w: usize, pub text_x: usize, pub text_w: usize, pub status_y: usize, pub msg_y: usize }

struct Comp { start: Pos, end: Pos, cands: Vec<String>, idx: usize }

pub struct Editor {
    pub bufs: Vec<Buffer>, pub cur: usize, pub cfg: Config, pub theme: Theme, pub themes: Vec<Theme>,
    pub keymap: HashMap<String, String>, pub prompt: Option<Prompt>, pub picker: Option<Picker>,
    pub msg: Option<(String, Instant, bool)>, pub sidebar: Sidebar, pub clip: String, pub clip_line: bool,
    pub last_find: String, pub find_regex: bool, pub w: usize, pub h: usize, pub quit: bool, pub branch: Option<String>,
    pub layout: Layout, pub follow: bool, pub tab_hits: Vec<(usize, usize, usize)>, pub hl_search: bool,
    comp: Option<Comp>, mouse_down: bool, last_autosave: Instant, last_mtime_check: Instant, pub cwd: PathBuf,
}

impl Editor {
    pub fn new(cfg: Config, w: usize, h: usize) -> Editor {
        let mut themes = Theme::builtin();
        let base = themes[0].clone();
        if let Ok(rd) = std::fs::read_dir(config_dir().join("themes")) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) == Some("theme") {
                    if let (Some(stem), Ok(t)) = (p.file_stem().and_then(|s| s.to_str()), std::fs::read_to_string(&p)) {
                        themes.retain(|x| x.name != stem);
                        themes.push(Theme::from_file_text(stem, &base, &t));
                    }
                }
            }
        }
        let theme = themes.iter().find(|t| t.name == cfg.theme).cloned().unwrap_or_else(|| themes[0].clone());
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let mut ed = Editor {
            bufs: vec![Buffer::empty()], cur: 0, cfg, theme, themes, keymap: HashMap::new(), prompt: None, picker: None,
            msg: None, sidebar: Sidebar { visible: false, focus: false, entries: Vec::new(), sel: 0, scroll: 0, expanded: HashSet::new(), root: cwd.clone() },
            clip: String::new(), clip_line: false, last_find: String::new(), find_regex: false, w, h, quit: false, branch: util::git_branch(&cwd),
            layout: Layout::default(), follow: true, tab_hits: Vec::new(), hl_search: false, comp: None, mouse_down: false,
            last_autosave: Instant::now(), last_mtime_check: Instant::now(), cwd,
        };
        ed.rebuild_keymap();
        let c = ed.cfg.clone();
        ed.apply_settings(0, None, &c);
        ed.relayout();
        ed
    }

    pub fn rebuild_keymap(&mut self) {
        self.keymap.clear();
        for (k, v) in default_keys() { self.keymap.insert(norm_chord(&k), v); }
        for (k, v) in self.cfg.keys.clone() {
            if v == "none" { self.keymap.remove(&norm_chord(&k)); } else { self.keymap.insert(norm_chord(&k), v); }
        }
    }

    pub fn apply_settings(&mut self, idx: usize, path: Option<&Path>, cfg: &Config) {
        let b = &mut self.bufs[idx];
        b.tab_width = cfg.tab_width; b.expand_tab = cfg.expand_tab && !b.lang.tabs;
        b.trim_ws = cfg.trim_trailing; b.final_nl = cfg.final_newline;
        if let Some(p) = path {
            let ec = editorconfig_for(p);
            if let Some(t) = ec.tabs { b.expand_tab = !t; }
            if let Some(s) = ec.size { b.tab_width = s; }
            if let Some(t) = ec.trim { b.trim_ws = t; }
            if let Some(f) = ec.final_nl { b.final_nl = f; }
        }
    }

    // ------------------------------------------------------------ basics
    pub fn b(&mut self) -> &mut Buffer { &mut self.bufs[self.cur] }
    pub fn bi(&self) -> &Buffer { &self.bufs[self.cur] }
    pub fn say(&mut self, s: impl Into<String>) { self.msg = Some((s.into(), Instant::now(), false)); }
    pub fn err(&mut self, s: impl Into<String>) { self.msg = Some((s.into(), Instant::now(), true)); }

    pub fn relayout(&mut self) {
        let (w, h) = (self.w, self.h);
        let side_w = if self.sidebar.visible { self.cfg.sidebar_width.min(w / 2) } else { 0 };
        let sep = if side_w > 0 { 1 } else { 0 };
        let n = self.bi().lines.len();
        let digits = n.max(1).to_string().len().max(2);
        let gutter = (if self.cfg.line_numbers == LineNum::Off { 0 } else { digits + 1 }) + (if self.cfg.git_gutter { 1 } else { 0 });
        let text_x = side_w + sep + gutter;
        self.layout = Layout {
            main_y: 1, main_h: h.saturating_sub(3).max(1), side_w, gutter_w: gutter, text_x,
            text_w: w.saturating_sub(text_x).max(4), status_y: h.saturating_sub(2), msg_y: h.saturating_sub(1),
        };
    }

    pub fn segs(&self, row: usize) -> Vec<(usize, usize)> {
        let b = self.bi();
        let line = &b.lines[row];
        let extra = self.cfg.wrap && row == b.cursor.0 && b.cursor.1 == line.len();
        segments(line, self.layout.text_w, self.cfg.wrap, b.tab_width, extra)
    }

    fn width_of(&self, row: usize, a: usize, b: usize) -> usize {
        let buf = self.bi();
        let line = &buf.lines[row];
        let mut w = 0;
        for &c in &line[a.min(line.len())..b.min(line.len())] { w += char_w(c, w, buf.tab_width); }
        w
    }

    pub fn cursor_vis(&self) -> (usize, usize) {
        let (r, c) = self.bi().cursor;
        let segs = self.segs(r);
        let mut si = 0;
        for (i, s) in segs.iter().enumerate() { if s.0 <= c { si = i; } }
        (si, self.width_of(r, segs[si].0, c))
    }

    fn sync_want(&mut self) { let (_, off) = self.cursor_vis(); self.b().want_col = off; }

    fn col_in_seg(&self, row: usize, si: usize, want: usize) -> usize {
        let segs = self.segs(row);
        let si = si.min(segs.len() - 1);
        let (s, e) = segs[si];
        let buf = self.bi();
        let (mut i, mut w) = (s, 0usize);
        while i < e {
            let cw = char_w(buf.lines[row][i], w, buf.tab_width);
            if w + cw > want { break; }
            w += cw; i += 1;
        }
        if i >= e && si + 1 < segs.len() { i = e.saturating_sub(1).max(s); }
        i
    }

    pub fn set_cursor(&mut self, p: Pos, extend: bool) {
        let b = self.b();
        if extend { if b.anchor.is_none() { b.anchor = Some(b.cursor); } } else { b.anchor = None; }
        b.cursor = b.clamp(p);
    }

    // --------------------------------------------------------- movement
    fn move_vertical(&mut self, dir: isize, extend: bool) {
        let (si, _) = self.cursor_vis();
        let want = self.bi().want_col;
        let row = self.bi().cursor.0;
        let nrows = self.bi().lines.len();
        let segs = self.segs(row);
        let target: Option<(usize, usize)> = if dir > 0 {
            if si + 1 < segs.len() { Some((row, si + 1)) } else if row + 1 < nrows { Some((row + 1, 0)) } else { None }
        } else if si > 0 { Some((row, si - 1)) } else if row > 0 {
            let n = self.segs(row - 1).len(); Some((row - 1, n - 1))
        } else { None };
        match target {
            Some((r2, s2)) => {
                // segs() of another row doesn't force an extra segment, so compute col directly
                let col = self.col_in_seg(r2, s2, want);
                self.set_cursor((r2, col), extend);
            }
            None => {
                let p = if dir > 0 { (row, self.bi().line_len(row)) } else { (0, 0) };
                self.set_cursor(p, extend);
                self.sync_want();
            }
        }
    }

    fn class(c: char) -> u8 { if c.is_whitespace() { 0 } else if is_word(c) { 1 } else { 2 } }

    fn word_left(&self, p: Pos) -> Pos {
        let b = self.bi();
        let (r, c) = p;
        if c == 0 { return if r > 0 { (r - 1, b.line_len(r - 1)) } else { (0, 0) }; }
        let line = &b.lines[r];
        let mut i = c;
        while i > 0 && line[i - 1].is_whitespace() { i -= 1; }
        if i > 0 { let k = Self::class(line[i - 1]); while i > 0 && Self::class(line[i - 1]) == k { i -= 1; } }
        (r, i)
    }

    fn word_right(&self, p: Pos) -> Pos {
        let b = self.bi();
        let (r, c) = p;
        let line = &b.lines[r];
        if c >= line.len() { return if r + 1 < b.lines.len() { (r + 1, 0) } else { (r, line.len()) }; }
        let mut i = c;
        let k = Self::class(line[i]);
        while i < line.len() && Self::class(line[i]) == k { i += 1; }
        while i < line.len() && line[i].is_whitespace() { i += 1; }
        (r, i)
    }

    fn first_nonblank(&self, r: usize) -> usize {
        self.bi().lines[r].iter().position(|c| *c != ' ' && *c != '\t').unwrap_or(self.bi().line_len(r))
    }

    pub fn do_move(&mut self, kind: &str, extend: bool) {
        let (r, c) = self.bi().cursor;
        let n = self.bi().lines.len();
        if !extend {
            if let Some((s, e)) = self.bi().selection() {
                match kind {
                    "left" => { self.set_cursor(s, false); self.sync_want(); return; }
                    "right" => { self.set_cursor(e, false); self.sync_want(); return; }
                    _ => {}
                }
            }
        }
        match kind {
            "up" => self.move_vertical(-1, extend),
            "down" => self.move_vertical(1, extend),
            "page_up" | "page_down" => {
                let d = if kind == "page_up" { -1 } else { 1 };
                for _ in 0..self.layout.main_h.saturating_sub(1).max(1) { self.move_vertical(d, extend); }
            }
            _ => {
                let p = match kind {
                    "left" => if c > 0 { (r, c - 1) } else if r > 0 { (r - 1, self.bi().line_len(r - 1)) } else { (0, 0) },
                    "right" => if c < self.bi().line_len(r) { (r, c + 1) } else if r + 1 < n { (r + 1, 0) } else { (r, c) },
                    "word_left" => self.word_left((r, c)),
                    "word_right" => self.word_right((r, c)),
                    "home" => { let f = self.first_nonblank(r); (r, if c != f { f } else { 0 }) }
                    "end" => (r, self.bi().line_len(r)),
                    "doc_start" => (0, 0),
                    "doc_end" => (n - 1, self.bi().line_len(n - 1)),
                    _ => (r, c),
                };
                self.set_cursor(p, extend);
                self.sync_want();
            }
        }
    }

    // ----------------------------------------------------------- editing
    pub fn indent_unit(&self) -> String {
        let b = self.bi();
        if b.expand_tab { " ".repeat(b.tab_width) } else { "\t".to_string() }
    }

    pub fn delete_selection(&mut self) -> bool {
        if let Some((s, e)) = self.bi().selection() {
            self.b().delete(s, e);
            self.b().cursor = s; self.b().anchor = None;
            true
        } else { self.b().anchor = None; false }
    }

    pub fn insert_text(&mut self, text: &str) {
        self.delete_selection();
        let pos = self.bi().cursor;
        let end = self.b().insert(pos, text);
        self.b().cursor = end;
        self.sync_want();
    }

    fn type_char(&mut self, c: char) {
        let (r, col) = self.bi().cursor;
        let line = self.bi().lines[r].clone();
        let next = line.get(col).copied();
        let prev = if col > 0 { line.get(col - 1).copied() } else { None };
        let lang = self.bi().lang.name;
        if self.cfg.auto_pairs {
            let close = match c { '(' => Some(')'), '[' => Some(']'), '{' => Some('}'), '"' => Some('"'), '\'' => Some('\''), '`' => Some('`'), _ => None };
            let is_quote = matches!(c, '"' | '\'' | '`');
            if let (Some(cl), Some(sel)) = (close, self.bi().selection()) {
                let text = self.bi().text_in(sel.0, sel.1);
                self.b().break_group();
                self.delete_selection();
                let pos = self.bi().cursor;
                let end = self.b().insert(pos, &format!("{c}{text}{cl}"));
                self.b().cursor = if sel.0.0 == sel.1.0 { (end.0, end.1 - 1) } else { end };
                self.b().anchor = None; self.sync_want();
                return;
            }
            if matches!(c, ')' | ']' | '}' | '"' | '\'' | '`') && next == Some(c) {
                self.set_cursor((r, col + 1), false); self.sync_want(); return;
            }
            if let Some(cl) = close {
                let quote_ok = !is_quote || (!(matches!(lang, "plain" | "markdown")) && !(lang == "rust" && c == '\'')
                    && !prev.map(is_word).unwrap_or(false) && !next.map(is_word).unwrap_or(false));
                let next_ok = next.map(|n| n.is_whitespace() || ")]}>,;:.".contains(n)).unwrap_or(true);
                if quote_ok && next_ok {
                    self.delete_selection();
                    self.b().break_group();
                    let pos = self.bi().cursor;
                    self.b().insert(pos, &format!("{c}{cl}"));
                    self.b().cursor = (pos.0, pos.1 + 1);
                    self.sync_want();
                    return;
                }
            }
        }
        if !is_word(c) { self.b().break_group(); }
        self.insert_text(&c.to_string());
    }

    fn newline(&mut self) {
        self.delete_selection();
        self.b().break_group();
        let (r, c) = self.bi().cursor;
        let line = self.bi().lines[r].clone();
        let indent: String = if self.cfg.auto_indent { line.iter().take(c).take_while(|x| **x == ' ' || **x == '\t').collect() } else { String::new() };
        let prev = if c > 0 { Some(line[c - 1]) } else { None };
        let next = line.get(c).copied();
        let lang = self.bi().lang.name;
        let opener = self.cfg.auto_indent && (matches!(prev, Some('{') | Some('[') | Some('(')) || (prev == Some(':') && matches!(lang, "python" | "yaml")));
        let unit = self.indent_unit();
        let pos = self.bi().cursor;
        let closer_match = matches!((prev, next), (Some('{'), Some('}')) | (Some('['), Some(']')) | (Some('('), Some(')')));
        if opener && closer_match {
            let text = format!("\n{indent}{unit}\n{indent}");
            self.b().insert(pos, &text);
            self.b().cursor = (r + 1, indent.chars().count() + unit.chars().count());
        } else {
            let text = if opener { format!("\n{indent}{unit}") } else { format!("\n{indent}") };
            let end = self.b().insert(pos, &text);
            self.b().cursor = end;
        }
        self.b().break_group();
        self.sync_want();
    }

    fn backspace(&mut self) {
        if self.delete_selection() { self.sync_want(); return; }
        let (r, c) = self.bi().cursor;
        if r == 0 && c == 0 { return; }
        if c == 0 {
            let l = self.bi().line_len(r - 1);
            self.b().break_group();
            self.b().delete((r - 1, l), (r, 0));
            self.b().cursor = (r - 1, l);
        } else {
            let line = self.bi().lines[r].clone();
            let pair = self.cfg.auto_pairs && matches!((line[c - 1], line.get(c).copied()),
                ('(', Some(')')) | ('[', Some(']')) | ('{', Some('}')) | ('"', Some('"')) | ('\'', Some('\'')) | ('`', Some('`')));
            let tw = self.bi().tab_width;
            let lead_ws = line[..c].iter().all(|x| *x == ' ');
            if pair {
                self.b().delete((r, c - 1), (r, c + 1));
                self.b().cursor = (r, c - 1);
            } else if lead_ws && self.bi().expand_tab && c > 1 {
                let n = ((c - 1) % tw) + 1;
                self.b().delete((r, c - n), (r, c));
                self.b().cursor = (r, c - n);
            } else {
                if !is_word(line[c - 1]) { self.b().break_group(); }
                self.b().delete((r, c - 1), (r, c));
                self.b().cursor = (r, c - 1);
            }
        }
        self.sync_want();
    }

    fn delete_fwd(&mut self) {
        if self.delete_selection() { self.sync_want(); return; }
        let (r, c) = self.bi().cursor;
        let len = self.bi().line_len(r);
        if c < len { self.b().delete((r, c), (r, c + 1)); }
        else if r + 1 < self.bi().lines.len() { self.b().break_group(); self.b().delete((r, c), (r + 1, 0)); }
    }

    fn delete_word(&mut self, back: bool) {
        if self.delete_selection() { return; }
        let cur = self.bi().cursor;
        let other = if back { self.word_left(cur) } else { self.word_right(cur) };
        self.b().break_group();
        self.b().delete(cur, other);
        self.b().cursor = if back { other } else { cur };
        self.b().break_group();
        self.sync_want();
    }

    pub fn sel_rows(&self) -> (usize, usize) {
        match self.bi().selection() {
            Some((s, e)) => (s.0, if e.1 == 0 && e.0 > s.0 { e.0 - 1 } else { e.0 }),
            None => (self.bi().cursor.0, self.bi().cursor.0),
        }
    }

    fn adjust_cols(&mut self, rows: (usize, usize), f: impl Fn(usize, usize) -> usize) {
        let b = self.b();
        if b.cursor.0 >= rows.0 && b.cursor.0 <= rows.1 { b.cursor.1 = f(b.cursor.0, b.cursor.1); }
        if let Some(a) = b.anchor.as_mut() { if a.0 >= rows.0 && a.0 <= rows.1 { a.1 = f(a.0, a.1); } }
    }

    fn indent_rows(&mut self) {
        let (r1, r2) = self.sel_rows();
        let unit = self.indent_unit();
        let ul = unit.chars().count();
        self.b().break_group();
        for r in r1..=r2 { if self.bi().line_len(r) > 0 { self.b().insert((r, 0), &unit); } }
        let lens: Vec<usize> = (r1..=r2).map(|r| self.bi().line_len(r)).collect();
        self.adjust_cols((r1, r2), |r, c| if lens[r - r1] > ul || c > 0 { c + ul } else { c });
        self.b().break_group(); self.sync_want();
    }

    fn dedent_rows(&mut self) {
        let (r1, r2) = self.sel_rows();
        let tw = self.bi().tab_width;
        self.b().break_group();
        let mut removed = vec![0usize; r2 - r1 + 1];
        for r in r1..=r2 {
            let line = self.bi().lines[r].clone();
            let n = if line.first() == Some(&'\t') { 1 } else { line.iter().take(tw).take_while(|c| **c == ' ').count() };
            if n > 0 { self.b().delete((r, 0), (r, n)); removed[r - r1] = n; }
        }
        self.adjust_cols((r1, r2), |r, c| c.saturating_sub(removed[r - r1]));
        self.b().break_group(); self.sync_want();
    }

    fn tab(&mut self) {
        if let Some((s, e)) = self.bi().selection() { if s.0 != e.0 { self.indent_rows(); return; } }
        self.delete_selection();
        let tw = self.bi().tab_width;
        if self.bi().expand_tab {
            let (_, off) = { let (r, c) = self.bi().cursor; (0, self.width_of(r, 0, c)) };
            let n = tw - off % tw;
            self.insert_text(&" ".repeat(n));
        } else { self.insert_text("\t"); }
    }

    fn toggle_comment(&mut self) {
        let (r1, r2) = self.sel_rows();
        let lang = self.bi().lang;
        let (open, close) = match (lang.line_comment, lang.block) {
            (Some(p), _) => (p.to_string(), String::new()),
            (None, Some((s, e))) => (s.to_string(), e.to_string()),
            _ => { self.err("no comment syntax for this language"); return; }
        };
        let rows: Vec<usize> = (r1..=r2).filter(|&r| !self.bi().lines[r].iter().all(|c| c.is_whitespace())).collect();
        if rows.is_empty() { return; }
        let is_commented = |ed: &Editor, r: usize| -> bool {
            let s: String = ed.bi().lines[r].iter().collect();
            let t = s.trim();
            t.starts_with(&open) && (close.is_empty() || t.ends_with(&close))
        };
        let all = rows.iter().all(|&r| is_commented(self, r));
        self.b().break_group();
        let plen = open.chars().count();
        if all {
            for &r in &rows {
                let line = self.bi().lines[r].clone();
                let ind = line.iter().take_while(|c| c.is_whitespace()).count();
                let mut n = plen; if line.get(ind + plen) == Some(&' ') { n += 1; }
                self.b().delete((r, ind), (r, ind + n));
                if !close.is_empty() {
                    let line = self.bi().lines[r].clone();
                    let cl = close.chars().count();
                    let mut end = line.len(); while end > 0 && line[end - 1].is_whitespace() { end -= 1; }
                    let mut st = end - cl; if st > 0 && line[st - 1] == ' ' { st -= 1; }
                    self.b().delete((r, st), (r, end));
                }
            }
            self.adjust_cols((r1, r2), |_, c| c.saturating_sub(plen + 1));
        } else {
            let min_ind = rows.iter().map(|&r| self.bi().lines[r].iter().take_while(|c| c.is_whitespace()).count()).min().unwrap_or(0);
            for &r in &rows {
                if close.is_empty() { self.b().insert((r, min_ind), &format!("{open} ")); }
                else { let l = self.bi().line_len(r); self.b().insert((r, l), &format!(" {close}")); self.b().insert((r, min_ind), &format!("{open} ")); }
            }
            self.adjust_cols((r1, r2), |_, c| if c >= min_ind { c + plen + 1 } else { c });
        }
        self.b().break_group(); self.sync_want();
    }

    fn duplicate(&mut self, down: bool) {
        let (r1, r2) = self.sel_rows();
        let text = self.bi().text_in((r1, 0), (r2, self.bi().line_len(r2)));
        let n = r2 - r1 + 1;
        self.b().break_group();
        if down {
            let l = self.bi().line_len(r2);
            self.b().insert((r2, l), &format!("\n{text}"));
            let b = self.b(); b.cursor.0 += n; if let Some(a) = b.anchor.as_mut() { a.0 += n; }
        } else {
            self.b().insert((r1, 0), &format!("{text}\n"));
        }
        self.b().break_group();
    }

    fn delete_lines(&mut self) {
        let (r1, r2) = self.sel_rows();
        let n = self.bi().lines.len();
        self.b().break_group();
        if r2 + 1 < n { self.b().delete((r1, 0), (r2 + 1, 0)); }
        else if r1 > 0 { let l = self.bi().line_len(r1 - 1); let e = self.bi().line_len(r2); self.b().delete((r1 - 1, l), (r2, e)); }
        else { let e = self.bi().line_len(r2); self.b().delete((0, 0), (r2, e)); }
        let row = r1.min(self.bi().lines.len() - 1);
        self.b().cursor = (row, 0); self.b().anchor = None;
        let fnb = self.first_nonblank(row); self.b().cursor.1 = fnb;
        self.b().break_group(); self.sync_want();
    }

    fn move_lines(&mut self, down: bool) {
        let (r1, r2) = self.sel_rows();
        let n = self.bi().lines.len();
        if (!down && r1 == 0) || (down && r2 + 1 >= n) { return; }
        self.b().break_group();
        if !down {
            let prev: String = self.bi().lines[r1 - 1].iter().collect();
            self.b().delete((r1 - 1, 0), (r1, 0));
            let l = self.bi().line_len(r2 - 1);
            self.b().insert((r2 - 1, l), &format!("\n{prev}"));
            let b = self.b(); b.cursor.0 -= 1; if let Some(a) = b.anchor.as_mut() { a.0 -= 1; }
        } else {
            let next: String = self.bi().lines[r2 + 1].iter().collect();
            let l2 = self.bi().line_len(r2); let l3 = self.bi().line_len(r2 + 1);
            self.b().delete((r2, l2), (r2 + 1, l3));
            self.b().insert((r1, 0), &format!("{next}\n"));
            let b = self.b(); b.cursor.0 += 1; if let Some(a) = b.anchor.as_mut() { a.0 += 1; }
        }
        let b = self.b(); b.cursor = b.clamp(b.cursor);
        self.b().break_group();
    }

    fn join_lines(&mut self) {
        let r = self.bi().cursor.0;
        if r + 1 >= self.bi().lines.len() { return; }
        let l = self.bi().line_len(r);
        let ws = self.bi().lines[r + 1].iter().take_while(|c| c.is_whitespace()).count();
        let sep = if l > 0 && self.bi().line_len(r + 1) > ws { " " } else { "" };
        self.b().break_group();
        self.b().delete((r, l), (r + 1, ws));
        self.b().insert((r, l), sep);
        self.b().cursor = (r, l); self.b().anchor = None;
        self.b().break_group(); self.sync_want();
    }

    fn map_selection(&mut self, f: impl Fn(&str) -> String) {
        if let Some((s, e)) = self.bi().selection() {
            let t = self.bi().text_in(s, e);
            self.b().break_group();
            self.b().delete(s, e);
            let end = self.b().insert(s, &f(&t));
            self.b().anchor = Some(s); self.b().cursor = end;
            self.b().break_group();
        } else { self.err("select some text first"); }
    }

    fn sort_lines(&mut self) {
        let (r1, r2) = self.sel_rows();
        if r1 == r2 { self.err("select multiple lines to sort"); return; }
        let text = self.bi().text_in((r1, 0), (r2, self.bi().line_len(r2)));
        let mut v: Vec<&str> = text.split('\n').collect();
        v.sort_by_key(|s| s.to_lowercase());
        let sorted = v.join("\n");
        self.b().break_group();
        let e = self.bi().line_len(r2);
        self.b().delete((r1, 0), (r2, e));
        self.b().insert((r1, 0), &sorted);
        self.b().break_group();
        self.say(format!("sorted {} lines", r2 - r1 + 1));
    }

    fn insert_line(&mut self, below: bool) {
        let r = self.bi().cursor.0;
        let indent: String = if self.cfg.auto_indent { self.bi().lines[r].iter().take_while(|c| **c == ' ' || **c == '\t').collect() } else { String::new() };
        self.b().break_group();
        if below {
            let l = self.bi().line_len(r);
            let end = self.b().insert((r, l), &format!("\n{indent}"));
            self.b().cursor = end;
        } else {
            self.b().insert((r, 0), &format!("{indent}\n"));
            self.b().cursor = (r, indent.chars().count());
        }
        self.b().anchor = None; self.b().break_group(); self.sync_want();
    }

    // --------------------------------------------------------- clipboard
    fn copy(&mut self, cut: bool) {
        if let Some((s, e)) = self.bi().selection() {
            self.clip = self.bi().text_in(s, e); self.clip_line = false;
            util::set_system_clipboard(&self.clip);
            if cut { self.b().break_group(); self.delete_selection(); self.b().break_group(); self.sync_want(); }
        } else {
            let r = self.bi().cursor.0;
            self.clip = format!("{}\n", self.bi().lines[r].iter().collect::<String>()); self.clip_line = true;
            util::set_system_clipboard(&self.clip);
            if cut { self.delete_lines(); }
        }
    }

    fn paste(&mut self) {
        let mut text = self.clip.clone(); let mut line_mode = self.clip_line;
        if text.is_empty() { if let Some(t) = util::get_system_clipboard() { text = t; line_mode = false; } }
        if text.is_empty() { self.err("clipboard is empty"); return; }
        self.paste_text(&text, line_mode);
    }

    pub fn paste_text(&mut self, text: &str, line_mode: bool) {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        self.b().break_group();
        if line_mode && self.bi().selection().is_none() {
            let r = self.bi().cursor.0; let c = self.bi().cursor.1;
            self.b().insert((r, 0), &text);
            self.b().cursor = (r + 1, c.min(self.bi().line_len(r + 1)));
        } else { self.insert_text(&text); }
        self.b().break_group(); self.sync_want();
    }


    // ------------------------------------------------------ multi-cursor
    pub fn all_sels(&self) -> Vec<(Pos, Pos)> {
        let b = self.bi();
        let mut v = vec![(b.anchor.unwrap_or(b.cursor), b.cursor)];
        v.extend(b.extra.iter().copied());
        v
    }

    fn set_sels(&mut self, mut v: Vec<(Pos, Pos)>) {
        let p = v.remove(0);
        let mut seen = HashSet::new();
        seen.insert(p.1);
        let extra: Vec<(Pos, Pos)> = v.into_iter().filter(|s| seen.insert(s.1)).collect();
        let b = self.b();
        b.anchor = if p.0 == p.1 { None } else { Some(p.0) };
        b.cursor = p.1;
        b.extra = extra;
    }

    fn clear_extras(&mut self) { self.b().extra.clear(); }

    /// Apply one edit per cursor. `plan` returns ((start,end), replacement) for a selection.
    fn multi_apply(&mut self, plan: impl Fn(&Editor, usize, (Pos, Pos)) -> ((Pos, Pos), String)) {
        let mut sels = self.all_sels();
        let mut order: Vec<usize> = (0..sels.len()).collect();
        let start = |s: &(Pos, Pos)| s.0.min(s.1);
        order.sort_by(|&i, &j| start(&sels[j]).cmp(&start(&sels[i])));
        let rank: Vec<usize> = { let mut asc = order.clone(); asc.reverse(); let mut r = vec![0; sels.len()]; for (k, i) in asc.into_iter().enumerate() { r[i] = k; } r };
        self.b().break_group();
        for &i in &order {
            let ((a, b), text) = plan(self, rank[i], sels[i]);
            if a != b { self.b().delete(a, b); }
            let end = if text.is_empty() { a } else { self.b().insert(a, &text) };
            for (j, s) in sels.iter_mut().enumerate() {
                if j == i { *s = (end, end); } else { s.0 = map_pos(s.0, a, b, &text); s.1 = map_pos(s.1, a, b, &text); }
            }
        }
        self.set_sels(sels);
        self.b().break_group();
        self.sync_want();
    }

    fn multi_insert(&mut self, text: &str) {
        let t = text.to_string();
        self.multi_apply(move |_, _, (an, cu)| ((an.min(cu), an.max(cu)), t.clone()));
    }

    fn multi_backspace(&mut self) {
        self.multi_apply(|ed, _, (an, cu)| {
            if an != cu { return ((an.min(cu), an.max(cu)), String::new()); }
            let (r, c) = cu;
            if c > 0 { (((r, c - 1), (r, c)), String::new()) }
            else if r > 0 { (((r - 1, ed.bi().line_len(r - 1)), (r, 0)), String::new()) }
            else { ((cu, cu), String::new()) }
        });
    }

    fn multi_delete(&mut self) {
        self.multi_apply(|ed, _, (an, cu)| {
            if an != cu { return ((an.min(cu), an.max(cu)), String::new()); }
            let (r, c) = cu;
            if c < ed.bi().line_len(r) { (((r, c), (r, c + 1)), String::new()) }
            else if r + 1 < ed.bi().lines.len() { (((r, c), (r + 1, 0)), String::new()) }
            else { ((cu, cu), String::new()) }
        });
    }

    fn multi_newline(&mut self) {
        let auto = self.cfg.auto_indent;
        self.multi_apply(move |ed, _, (an, cu)| {
            let line = &ed.bi().lines[cu.0];
            let ind: String = if auto { line.iter().take(cu.1).take_while(|c| **c == ' ' || **c == '\t').collect() } else { String::new() };
            ((an.min(cu), an.max(cu)), format!("\n{ind}"))
        });
    }

    fn multi_paste(&mut self, text: &str) {
        let text = text.replace("\r\n", "\n");
        let n = self.all_sels().len();
        let trimmed = text.trim_end_matches('\n');
        let parts: Vec<String> = trimmed.split('\n').map(|x| x.to_string()).collect();
        if parts.len() == n {
            self.multi_apply(move |_, rank, (an, cu)| ((an.min(cu), an.max(cu)), parts[rank].clone()));
        } else { self.multi_insert(&text); }
    }

    fn col_at_width(&self, row: usize, want: usize) -> usize {
        let b = self.bi();
        let (mut i, mut w) = (0, 0);
        while i < b.lines[row].len() {
            let cw = char_w(b.lines[row][i], w, b.tab_width);
            if w + cw > want { break; }
            w += cw; i += 1;
        }
        i
    }

    fn multi_move(&mut self, kind: &str, extend: bool) {
        let n = self.bi().lines.len();
        let mut sels = self.all_sels();
        for s in sels.iter_mut() {
            let (an, cu) = *s;
            let (r, c) = cu;
            let new = if !extend && an != cu && (kind == "left" || kind == "right") {
                if kind == "left" { an.min(cu) } else { an.max(cu) }
            } else {
                match kind {
                    "left" => if c > 0 { (r, c - 1) } else if r > 0 { (r - 1, self.bi().line_len(r - 1)) } else { (0, 0) },
                    "right" => if c < self.bi().line_len(r) { (r, c + 1) } else if r + 1 < n { (r + 1, 0) } else { (r, c) },
                    "word_left" => self.word_left(cu),
                    "word_right" => self.word_right(cu),
                    "home" => { let f = self.first_nonblank(r); (r, if c != f { f } else { 0 }) }
                    "end" => (r, self.bi().line_len(r)),
                    "up" | "down" => {
                        let r2 = if kind == "up" { r.saturating_sub(1) } else { (r + 1).min(n - 1) };
                        if r2 == r { cu } else { (r2, self.col_at_width(r2, self.width_of(r, 0, c))) }
                    }
                    _ => cu,
                }
            };
            *s = (if extend { an } else { new }, new);
        }
        self.set_sels(sels);
        self.sync_want();
    }

    fn word_bounds_at(&self, p: Pos) -> Option<(Pos, Pos)> {
        let line = &self.bi().lines[p.0];
        let c = p.1.min(line.len());
        let (mut s, mut e) = (c, c);
        while s > 0 && is_word(line[s - 1]) { s -= 1; }
        while e < line.len() && is_word(line[e]) { e += 1; }
        if s == e { None } else { Some(((p.0, s), (p.0, e))) }
    }

    fn add_next_occurrence(&mut self) {
        if self.bi().selection().is_none() {
            match self.word_bounds_at(self.bi().cursor) {
                Some((s, e)) => { self.b().anchor = Some(s); self.b().cursor = e; self.sync_want(); }
                None => self.err("put the cursor on a word first"),
            }
            return;
        }
        let (s, e) = self.bi().selection().unwrap();
        if s.0 != e.0 { self.err("multi-cursor works on single-line selections"); return; }
        let text = self.bi().text_in(s, e);
        let m = Matcher::Plain(text.chars().collect(), false);
        let sels = self.all_sels();
        let last = sels.iter().map(|x| x.0.max(x.1)).max().unwrap();
        let mut from = last;
        for _ in 0..=self.bi().lines.len() {
            match self.find_with(&m, from, true) {
                Some((a, b)) => {
                    if sels.iter().any(|x| x.0.min(x.1) == a) { from = b; if from == last { break; } continue; }
                    self.b().extra.push((a, b));
                    let n = self.bi().extra.len() + 1;
                    self.say(format!("{n} cursors"));
                    return;
                }
                None => break,
            }
        }
        self.say("no more occurrences");
    }

    fn select_all_occurrences(&mut self) {
        if self.bi().selection().is_none() {
            match self.word_bounds_at(self.bi().cursor) {
                Some((s, e)) => { self.b().anchor = Some(s); self.b().cursor = e; }
                None => { self.err("put the cursor on a word first"); return; }
            }
        }
        let (s, e) = self.bi().selection().unwrap();
        if s.0 != e.0 { self.err("multi-cursor works on single-line selections"); return; }
        let text = self.bi().text_in(s, e);
        let m = Matcher::Plain(text.chars().collect(), false);
        let mut extras = Vec::new();
        for r in 0..self.bi().lines.len() {
            for (a, b) in m.find_all(&self.bi().lines[r]) { if (r, a) != s { extras.push(((r, a), (r, b))); } }
        }
        let n = extras.len() + 1;
        self.b().extra = extras;
        self.say(format!("{n} cursors"));
    }

    fn add_cursor_vertical(&mut self, down: bool) {
        let sels = self.all_sels();
        let n = self.bi().lines.len();
        let pivot = if down { sels.iter().map(|s| s.1).max().unwrap() } else { sels.iter().map(|s| s.1).min().unwrap() };
        let r2 = if down { pivot.0 + 1 } else { pivot.0.wrapping_sub(1) };
        if r2 >= n { return; }
        let col = self.col_at_width(r2, self.bi().want_col.max(self.width_of(pivot.0, 0, pivot.1)));
        self.b().extra.push(((r2, col), (r2, col)));
        let c = self.bi().extra.len() + 1;
        self.say(format!("{c} cursors"));
    }

    fn multi_copy(&mut self, cut: bool) {
        let mut sels = self.all_sels();
        sels.sort_by_key(|s| s.0.min(s.1));
        let texts: Vec<String> = sels.iter().filter(|s| s.0 != s.1).map(|s| self.bi().text_in(s.0, s.1)).collect();
        if texts.is_empty() { self.err("nothing selected"); return; }
        self.clip = texts.join("\n"); self.clip_line = false;
        util::set_system_clipboard(&self.clip);
        if cut { self.multi_backspace(); } else { self.say(format!("copied {} selections", texts.len())); }
    }

    // ------------------------------------------------------------ search
    fn ci(q: &str) -> bool { !q.chars().any(|c| c.is_uppercase()) }

    pub fn find_in_line(line: &[char], q: &[char], ci: bool) -> Vec<usize> {
        let mut out = Vec::new();
        if q.is_empty() || line.len() < q.len() { return out; }
        let eq = |a: char, b: char| if ci { a.to_lowercase().eq(b.to_lowercase()) } else { a == b };
        let mut i = 0;
        while i + q.len() <= line.len() {
            if (0..q.len()).all(|k| eq(line[i + k], q[k])) { out.push(i); i += q.len(); } else { i += 1; }
        }
        out
    }

    pub fn matcher(&self, q: &str) -> Result<Matcher, String> {
        if q.is_empty() { return Err("empty".into()); }
        if self.find_regex {
            let pat = if Self::ci(q) { format!("(?i){q}") } else { q.to_string() };
            RegexBuilder::new(&pat).size_limit(1 << 22).build().map(Matcher::Re)
                .map_err(|e| e.to_string().lines().last().unwrap_or("invalid regex").trim().to_string())
        } else { Ok(Matcher::Plain(q.chars().collect(), Self::ci(q))) }
    }

    pub fn find_from(&self, from: Pos, q: &str, forward: bool) -> Option<(Pos, Pos)> {
        let m = self.matcher(q).ok()?;
        self.find_with(&m, from, forward)
    }

    pub fn find_with(&self, m: &Matcher, from: Pos, forward: bool) -> Option<(Pos, Pos)> {
        let b = self.bi();
        let n = b.lines.len();
        for k in 0..=n {
            let row = if forward { (from.0 + k) % n } else { (from.0 + n - k % n) % n };
            let ms = m.find_all(&b.lines[row]);
            let hit = if forward {
                if k == 0 { ms.into_iter().find(|x| x.0 >= from.1) } else if k == n { ms.into_iter().find(|x| x.0 < from.1) } else { ms.into_iter().next() }
            } else if k == 0 { ms.into_iter().rev().find(|x| x.0 < from.1) } else if k == n { ms.into_iter().rev().find(|x| x.0 >= from.1) } else { ms.into_iter().last() };
            if let Some((s, e)) = hit { return Some(((row, s), (row, e))); }
        }
        None
    }

    fn goto_match(&mut self, m: (Pos, Pos)) {
        self.b().anchor = Some(m.0);
        self.b().cursor = m.1;
        self.sync_want();
    }

    fn find_step(&mut self, forward: bool) {
        if self.last_find.is_empty() { self.err("nothing to find (Ctrl+F)"); return; }
        let q = self.last_find.clone();
        if let Err(e) = self.matcher(&q) { self.err(format!("regex: {e}")); return; }
        let from = match (forward, self.bi().selection()) {
            (true, Some((_, e))) => e,
            (false, Some((s, _))) => s,
            _ => self.bi().cursor,
        };
        match self.find_from(from, &q, forward) {
            Some(m) => { self.hl_search = true; self.goto_match(m); }
            None => self.err(format!("not found: {q}")),
        }
    }

    fn replace_all(&mut self, find: &str, with: &str) {
        let m = match self.matcher(find) { Ok(m) => m, Err(e) => { self.err(format!("regex: {e}")); return; } };
        let with = with.replace("\\n", "\n").replace("\\t", "\t");
        let mut count = 0;
        self.b().break_group();
        let mut r = 0;
        while r < self.bi().lines.len() {
            let mut added = 0;
            match &m {
                Matcher::Plain(q, _) => {
                    let ms = m.find_all(&self.bi().lines[r]);
                    for &(s, e) in ms.iter().rev() {
                        self.b().delete((r, s), (r, e));
                        self.b().insert((r, s), &with);
                        count += 1;
                    }
                    let _ = q;
                    added = ms.len() * with.matches('\n').count();
                }
                Matcher::Re(re) => {
                    let line: String = self.bi().lines[r].iter().collect();
                    let n = re.find_iter(&line).filter(|x| x.start() < x.end()).count();
                    if n > 0 {
                        let new = re.replace_all(&line, with.as_str()).into_owned();
                        if new != line {
                            let len = self.bi().line_len(r);
                            self.b().delete((r, 0), (r, len));
                            self.b().insert((r, 0), &new);
                            count += n;
                            added = new.matches('\n').count();
                        }
                    }
                }
            }
            r += 1 + added;
        }
        self.b().break_group();
        let c = self.bi().clamp(self.bi().cursor); self.b().cursor = c; self.b().anchor = None;
        self.say(format!("replaced {count} occurrence(s)"));
    }

    pub fn bracket_match(&self) -> Option<(Pos, Pos)> {
        let b = self.bi();
        let (r, c) = b.cursor;
        let line = &b.lines[r];
        let cand = [(r, c), (r, c.wrapping_sub(1))];
        for &(rr, cc) in &cand {
            let Some(&ch) = (if cc < line.len() { line.get(cc) } else { None }) else { continue };
            let (open, close, fwd) = match ch { '(' => ('(', ')', true), '[' => ('[', ']', true), '{' => ('{', '}', true), ')' => ('(', ')', false), ']' => ('[', ']', false), '}' => ('{', '}', false), _ => continue };
            let mut depth = 0i32; let mut budget = 40000;
            let (mut row, mut col) = (rr as isize, cc as isize);
            loop {
                let l = &b.lines[row as usize];
                if col >= 0 && (col as usize) < l.len() {
                    let x = l[col as usize];
                    if x == open { depth += if fwd { 1 } else { -1 }; }
                    if x == close { depth += if fwd { -1 } else { 1 }; }
                    if depth == 0 { return Some(((rr, cc), (row as usize, col as usize))); }
                }
                budget -= 1; if budget == 0 { break; }
                if fwd {
                    col += 1;
                    if col as usize >= l.len() + 1 { row += 1; col = 0; if row as usize >= b.lines.len() { break; } }
                } else {
                    col -= 1;
                    if col < 0 { row -= 1; if row < 0 { break; } col = b.lines[row as usize].len() as isize; }
                }
            }
        }
        None
    }

    // ------------------------------------------------------- completion
    fn complete_word(&mut self) {
        let cur = self.bi().cursor;
        if let Some(c) = &self.comp {
            if c.end == cur && !c.cands.is_empty() {
                let (start, end) = (c.start, c.end);
                let idx = (c.idx + 1) % c.cands.len();
                let cand = c.cands[idx].clone();
                self.b().delete(start, end);
                let e = self.b().insert(start, &cand);
                self.b().cursor = e;
                if let Some(c) = self.comp.as_mut() { c.idx = idx; c.end = e; }
                return;
            }
        }
        let (r, c) = cur;
        let line = self.bi().lines[r].clone();
        let mut s = c; while s > 0 && is_word(line[s - 1]) { s -= 1; }
        if s == c { self.err("nothing to complete"); return; }
        let prefix: String = line[s..c].iter().collect();
        let mut cands: Vec<(usize, String)> = Vec::new();
        let mut seen = HashSet::new();
        for (row, l) in self.bi().lines.iter().enumerate() {
            let mut i = 0;
            while i < l.len() {
                if is_word(l[i]) {
                    let st = i; while i < l.len() && is_word(l[i]) { i += 1; }
                    let w: String = l[st..i].iter().collect();
                    if w.starts_with(&prefix) && w != prefix && !(row == r && st == s) && seen.insert(w.clone()) {
                        cands.push((row.abs_diff(r), w));
                    }
                } else { i += 1; }
            }
        }
        cands.sort();
        if cands.is_empty() { self.err("no completions"); return; }
        let cands: Vec<String> = cands.into_iter().map(|x| x.1).collect();
        self.b().break_group();
        self.b().delete((r, s), (r, c));
        let e = self.b().insert((r, s), &cands[0]);
        self.b().cursor = e; self.b().anchor = None;
        self.comp = Some(Comp { start: (r, s), end: e, cands, idx: 0 });
        self.sync_want();
    }

    // --------------------------------------------------------- files
    pub fn open_path(&mut self, path: &Path, line: Option<usize>) {
        let abs = if path.is_absolute() { path.to_path_buf() } else { self.cwd.join(path) };
        let canon = std::fs::canonicalize(&abs).unwrap_or(abs.clone());
        if let Some(i) = self.bufs.iter().position(|b| b.path.as_ref().map(|p| std::fs::canonicalize(p).unwrap_or(p.clone()) == canon).unwrap_or(false)) {
            self.cur = i;
        } else {
            match Buffer::load(abs.clone()) {
                Ok(mut buf) => {
                    if abs.is_dir() { self.err("that is a directory"); return; }
                    if self.bufs.len() == 1 && self.bufs[0].path.is_none() && !self.bufs[0].modified && self.bufs[0].lines.len() == 1 && self.bufs[0].lines[0].is_empty() {
                        self.bufs.clear();
                    }
                    if buf.lossy { self.msg = Some(("file is not valid UTF-8 — invalid bytes will be replaced on save".into(), Instant::now(), true)); }
                    if self.cfg.git_gutter { buf.git = util::git_marks(&abs, buf.lines.len()); }
                    self.bufs.push(buf);
                    self.cur = self.bufs.len() - 1;
                    let c = self.cfg.clone();
                    let idx = self.cur;
                    self.apply_settings(idx, Some(&abs), &c);
                }
                Err(e) => { self.err(format!("cannot open {}: {e}", path.display())); return; }
            }
        }
        if let Some(l) = line { self.b().cursor = (l.saturating_sub(1).min(self.bi().lines.len() - 1), 0); self.b().anchor = None; self.sync_want(); }
        self.branch = abs.parent().and_then(util::git_branch).or_else(|| self.branch.clone());
        self.follow = true;
    }

    pub fn save(&mut self) {
        if self.bi().path.is_none() { self.open_prompt(PromptKind::SaveAs, "Save as: ", ""); return; }
        match self.b().save() {
            Ok(()) => {
                let n = self.bi().lines.len();
                let name = self.bi().display_name();
                let c = self.bi().clamp(self.bi().cursor); self.b().cursor = c;
                if self.cfg.git_gutter { if let Some(p) = self.bi().path.clone() { let m = util::git_marks(&p, n); self.b().git = m; } }
                self.say(format!("saved {name}  ({n} lines)"));
            }
            Err(e) => self.err(format!("save failed: {e}")),
        }
    }

    fn save_all(&mut self) {
        let mut n = 0;
        let cur = self.cur;
        for i in 0..self.bufs.len() {
            if self.bufs[i].modified && self.bufs[i].path.is_some() { self.cur = i; self.save(); n += 1; }
        }
        self.cur = cur;
        self.say(format!("saved {n} buffer(s)"));
    }

    fn quit_cmd(&mut self) {
        let n = self.bufs.iter().filter(|b| b.modified && !b.is_scratch).count();
        if n == 0 { self.quit = true; }
        else { self.open_prompt(PromptKind::ConfirmQuit, &format!("{n} unsaved buffer(s): [s]ave all & quit, [q]uit anyway, [c]ancel? "), ""); }
    }

    fn close_buffer(&mut self, force: bool) {
        if self.bi().modified && !force {
            let name = self.bi().display_name();
            self.open_prompt(PromptKind::ConfirmClose, &format!("{name} has unsaved changes: [s]ave, [d]iscard, [c]ancel? "), "");
            return;
        }
        self.bufs.remove(self.cur);
        if self.bufs.is_empty() { self.bufs.push(Buffer::empty()); let c = self.cfg.clone(); self.apply_settings(0, None, &c); }
        self.cur = self.cur.min(self.bufs.len() - 1);
        self.follow = true;
    }

    pub fn new_scratch(&mut self, title_text: &str) {
        let mut b = Buffer::from_text(title_text);
        b.is_scratch = true;
        self.bufs.push(b);
        self.cur = self.bufs.len() - 1;
        let c = self.cfg.clone(); let i = self.cur;
        self.apply_settings(i, None, &c);
        self.follow = true;
    }

    // ----------------------------------------------------------- prompts
    pub fn open_prompt(&mut self, kind: PromptKind, label: &str, init: &str) {
        let text: Vec<char> = init.chars().collect();
        let origin = self.bi().cursor;
        let fresh = !text.is_empty();
        self.prompt = Some(Prompt { kind, label: label.to_string(), cur: text.len(), text, origin, fresh });
    }

    fn selection_or_word(&self) -> String {
        if let Some((s, e)) = self.bi().selection() { if s.0 == e.0 { return self.bi().text_in(s, e); } }
        String::new()
    }

    fn prompt_key(&mut self, k: KeyEvent) {
        let p = self.prompt.as_mut().unwrap();
        let kind = p.kind.clone();
        if matches!(kind, PromptKind::ConfirmQuit | PromptKind::ConfirmClose) {
            if let KeyCode::Char(c) = k.code {
                self.prompt = None;
                match (kind, c.to_ascii_lowercase()) {
                    (PromptKind::ConfirmQuit, 's') => { self.save_all(); if self.bufs.iter().all(|b| !b.modified || b.path.is_none()) { self.quit = true; } }
                    (PromptKind::ConfirmQuit, 'q') => self.quit = true,
                    (PromptKind::ConfirmClose, 's') => { self.save(); if !self.bi().modified { self.close_buffer(true); } }
                    (PromptKind::ConfirmClose, 'd') => self.close_buffer(true),
                    _ => {}
                }
            } else if k.code == KeyCode::Esc { self.prompt = None; }
            return;
        }
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        if chord_of(&k) == "alt-r" && matches!(kind, PromptKind::Find | PromptKind::ReplaceFind) {
            self.find_regex = !self.find_regex;
            let on = self.find_regex;
            let p = self.prompt.as_mut().unwrap();
            p.label = if on { p.label.replace(": ", " [.*]: ") } else { p.label.replace(" [.*]: ", ": ") };
            if kind == PromptKind::Find { self.find_live(); }
            return;
        }
        let mut changed = false;
        if p.fresh {
            match k.code {
                KeyCode::Char(_) if !ctrl => { p.text.clear(); p.cur = 0; }
                KeyCode::Backspace | KeyCode::Delete => { p.text.clear(); p.cur = 0; changed = true; }
                KeyCode::Enter | KeyCode::Esc => {}
                _ => {}
            }
            p.fresh = false;
        }
        match k.code {
            KeyCode::Esc => {
                let origin = p.origin;
                self.prompt = None;
                if matches!(kind, PromptKind::Find) { self.set_cursor(origin, false); self.hl_search = false; }
                return;
            }
            KeyCode::Enter => { self.prompt_accept(); return; }
            KeyCode::Left => { if p.cur > 0 { p.cur -= 1; } }
            KeyCode::Right => { if p.cur < p.text.len() { p.cur += 1; } }
            KeyCode::Home => p.cur = 0,
            KeyCode::End => p.cur = p.text.len(),
            KeyCode::Up | KeyCode::Down if kind == PromptKind::Find => {
                let q: String = p.text.iter().collect();
                self.last_find = q.clone();
                self.find_step(k.code == KeyCode::Down);
                return;
            }
            KeyCode::Backspace => { if p.cur > 0 { p.cur -= 1; p.text.remove(p.cur); changed = true; } }
            KeyCode::Delete => { if p.cur < p.text.len() { p.text.remove(p.cur); changed = true; } }
            KeyCode::Char('u') if ctrl => { p.text.clear(); p.cur = 0; changed = true; }
            KeyCode::Char('w') if ctrl => { while p.cur > 0 && p.text[p.cur - 1] == ' ' { p.cur -= 1; p.text.remove(p.cur); } while p.cur > 0 && p.text[p.cur - 1] != ' ' { p.cur -= 1; p.text.remove(p.cur); } changed = true; }
            KeyCode::Char(c) if !ctrl => { p.text.insert(p.cur, c); p.cur += 1; changed = true; }
            _ => {}
        }
        if changed && kind == PromptKind::Find { self.find_live(); }
    }

    fn find_live(&mut self) {
        let Some(p) = self.prompt.as_ref() else { return };
        let q: String = p.text.iter().collect();
        let origin = p.origin;
        self.last_find = q.clone(); self.hl_search = true;
        if q.is_empty() { self.set_cursor(origin, false); return; }
        match self.matcher(&q) {
            Err(e) => { self.err(format!("regex: {e}")); self.set_cursor(origin, false); }
            Ok(m) => { match self.find_with(&m, origin, true) { Some(r) => self.goto_match(r), None => self.set_cursor(origin, false) } }
        }
    }

    fn prompt_accept(&mut self) {
        let p = self.prompt.take().unwrap();
        let text: String = p.text.iter().collect();
        match p.kind {
            PromptKind::Find => { self.last_find = text; }
            PromptKind::ReplaceFind => {
                if text.is_empty() { return; }
                self.last_find = text.clone();
                self.open_prompt(PromptKind::ReplaceWith(text.clone()), &format!("Replace '{text}' with: "), "");
            }
            PromptKind::ReplaceWith(find) => self.replace_all(&find, &text),
            PromptKind::Goto => {
                let mut it = text.split(':');
                if let Some(l) = it.next().and_then(|x| x.trim().parse::<usize>().ok()) {
                    let row = l.saturating_sub(1).min(self.bi().lines.len() - 1);
                    let col = it.next().and_then(|x| x.trim().parse::<usize>().ok()).map(|c| c.saturating_sub(1)).unwrap_or(0);
                    self.b().break_group();
                    self.set_cursor((row, col.min(self.bi().line_len(row))), false);
                    self.sync_want();
                } else { self.err("expected a line number"); }
            }
            PromptKind::SaveAs => {
                if text.trim().is_empty() { return; }
                let path = PathBuf::from(text.trim());
                let path = if path.is_absolute() { path } else { self.cwd.join(path) };
                let c = self.cfg.clone(); let idx = self.cur;
                self.b().path = Some(path.clone());
                self.b().lang = crate::syntax::detect(Some(&path));
                self.b().is_scratch = false;
                self.apply_settings(idx, Some(&path), &c);
                self.save();
            }
            PromptKind::Open => { if !text.trim().is_empty() { self.open_path(Path::new(text.trim()), None); } }
            PromptKind::Shell => { if !text.trim().is_empty() { self.run_shell(text.trim()); } }
            PromptKind::Grep => { if !text.trim().is_empty() { self.grep(text.trim()); } }
            _ => {}
        }
    }

    fn run_shell(&mut self, cmd: &str) {
        let out = std::process::Command::new("sh").arg("-c").arg(cmd).current_dir(&self.cwd).output();
        match out {
            Ok(o) => {
                let mut t = format!("$ {cmd}\n\n");
                t.push_str(&String::from_utf8_lossy(&o.stdout));
                t.push_str(&String::from_utf8_lossy(&o.stderr));
                t.push_str(&format!("\n[exit {}]", o.status.code().unwrap_or(-1)));
                self.new_scratch(&t);
            }
            Err(e) => self.err(format!("cannot run: {e}")),
        }
    }

    // ------------------------------------------------------------ picker
    pub fn list_files(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![(self.cwd.clone(), 0usize)];
        while let Some((dir, depth)) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            let mut ents: Vec<_> = rd.flatten().collect();
            ents.sort_by_key(|e| e.file_name());
            for e in ents {
                let name = e.file_name().to_string_lossy().into_owned();
                let p = e.path();
                let Ok(ft) = e.file_type() else { continue };
                if ft.is_dir() {
                    if name.starts_with('.') || matches!(name.as_str(), "target" | "node_modules" | "build" | "__pycache__" | "dist" | ".gradle") || depth >= 8 { continue; }
                    stack.push((p, depth + 1));
                } else if ft.is_file() {
                    if name.starts_with('.') && !matches!(name.as_str(), ".gitignore" | ".editorconfig" | ".env") { continue; }
                    if let Ok(r) = p.strip_prefix(&self.cwd) { out.push(r.to_string_lossy().into_owned()); }
                }
                if out.len() >= 8000 { return out; }
            }
        }
        out
    }

    fn bindings_for(&self, cmd: &str) -> String {
        let mut v: Vec<&String> = self.keymap.iter().filter(|(_, c)| c.as_str() == cmd).map(|(k, _)| k).collect();
        v.sort_by_key(|k| (k.len(), (*k).clone()));
        v.into_iter().take(2).cloned().collect::<Vec<_>>().join(", ")
    }

    pub fn open_picker(&mut self, kind: PickKind) {
        let (title, items): (&str, Vec<PickItem>) = match kind {
            PickKind::Command => ("Command palette", COMMANDS.iter().map(|(n, d)| PickItem { label: d.to_string(), detail: self.bindings_for(n), data: n.to_string() }).collect()),
            PickKind::File => ("Open file", self.list_files().into_iter().map(|f| PickItem { label: f.clone(), detail: String::new(), data: f }).collect()),
            PickKind::Buffer => ("Switch buffer", self.bufs.iter().enumerate().map(|(i, b)| PickItem { label: format!("{}{}", b.display_name(), if b.modified { " ●" } else { "" }), detail: b.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default(), data: i.to_string() }).collect()),
            PickKind::Theme => ("Color theme", self.themes.iter().map(|t| PickItem { label: t.name.clone(), detail: if t.name == self.theme.name { "current".into() } else { String::new() }, data: t.name.clone() }).collect()),
            PickKind::Grep => ("Search results", Vec::new()),
        };
        let mut p = Picker { kind, title: title.to_string(), items, query: Vec::new(), filtered: Vec::new(), sel: 0 };
        Self::refilter(&mut p);
        self.picker = Some(p);
    }

    fn refilter(p: &mut Picker) {
        let q: String = p.query.iter().collect();
        let mut scored: Vec<(i32, usize)> = p.items.iter().enumerate().filter_map(|(i, it)| {
            let hay = if p.kind == PickKind::Grep { it.label.clone() } else { format!("{} {}", it.label, it.data) };
            util::fuzzy(&q, &hay).map(|s| (s, i))
        }).collect();
        if !q.is_empty() { scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1))); }
        p.filtered = scored.into_iter().map(|x| x.1).take(500).collect();
        p.sel = 0;
    }

    fn picker_key(&mut self, k: KeyEvent) {
        let p = self.picker.as_mut().unwrap();
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        match k.code {
            KeyCode::Esc => { self.picker = None; }
            KeyCode::Up => { if p.sel > 0 { p.sel -= 1; } }
            KeyCode::Down => { if p.sel + 1 < p.filtered.len() { p.sel += 1; } }
            KeyCode::PageUp => p.sel = p.sel.saturating_sub(8),
            KeyCode::PageDown => p.sel = (p.sel + 8).min(p.filtered.len().saturating_sub(1)),
            KeyCode::Backspace => { p.query.pop(); Self::refilter(p); }
            KeyCode::Char('u') if ctrl => { p.query.clear(); Self::refilter(p); }
            KeyCode::Char('n') if ctrl => { if p.sel + 1 < p.filtered.len() { p.sel += 1; } }
            KeyCode::Char('p') if ctrl => { if p.sel > 0 { p.sel -= 1; } }
            KeyCode::Char(c) if !ctrl => { p.query.push(c); Self::refilter(p); }
            KeyCode::Enter => {
                let Some(&idx) = p.filtered.get(p.sel) else { self.picker = None; return };
                let data = p.items[idx].data.clone();
                let kind = p.kind;
                self.picker = None;
                match kind {
                    PickKind::Command => self.run(&data),
                    PickKind::File => self.open_path(Path::new(&data), None),
                    PickKind::Buffer => { if let Ok(i) = data.parse::<usize>() { self.cur = i.min(self.bufs.len() - 1); self.follow = true; } }
                    PickKind::Theme => { if let Some(t) = self.themes.iter().find(|t| t.name == data) { self.theme = t.clone(); self.cfg.theme = data; } }
                    PickKind::Grep => {
                        if let Some((path, line)) = data.rsplit_once('\t') { self.open_path(Path::new(path), line.parse().ok()); }
                    }
                }
            }
            _ => {}
        }
    }

    fn grep(&mut self, q: &str) {
        let mut items: Vec<PickItem> = Vec::new();
        if util::have("rg") {
            if let Ok(o) = std::process::Command::new("rg").args(["--line-number", "--no-heading", "--color", "never", "-S", "--max-columns", "200", "--max-count", "20", "--", q]).current_dir(&self.cwd).output() {
                for l in String::from_utf8_lossy(&o.stdout).lines().take(500) {
                    let mut it = l.splitn(3, ':');
                    if let (Some(f), Some(n), Some(t)) = (it.next(), it.next(), it.next()) {
                        items.push(PickItem { label: format!("{f}:{n}: {}", t.trim()), detail: String::new(), data: format!("{f}\t{n}") });
                    }
                }
            }
        } else {
            let ci = Self::ci(q);
            let ql = if ci { q.to_lowercase() } else { q.to_string() };
            'files: for f in self.list_files() {
                let p = self.cwd.join(&f);
                if std::fs::metadata(&p).map(|m| m.len() > 1_000_000).unwrap_or(true) { continue; }
                let Ok(text) = std::fs::read_to_string(&p) else { continue };
                for (i, l) in text.lines().enumerate() {
                    let hit = if ci { l.to_lowercase().contains(&ql) } else { l.contains(&ql) };
                    if hit {
                        items.push(PickItem { label: format!("{f}:{}: {}", i + 1, l.trim()), detail: String::new(), data: format!("{f}\t{}", i + 1) });
                        if items.len() >= 500 { break 'files; }
                    }
                }
            }
        }
        if items.is_empty() { self.err(format!("no matches for '{q}'")); return; }
        let mut p = Picker { kind: PickKind::Grep, title: format!("{} matches for '{q}'", items.len()), items, query: Vec::new(), filtered: Vec::new(), sel: 0 };
        Self::refilter(&mut p);
        self.picker = Some(p);
    }

    // ----------------------------------------------------------- sidebar
    pub fn rebuild_tree(&mut self) {
        let mut out = Vec::new();
        fn walk(dir: &Path, depth: usize, exp: &HashSet<PathBuf>, out: &mut Vec<TreeEntry>) {
            let Ok(rd) = std::fs::read_dir(dir) else { return };
            let mut ents: Vec<_> = rd.flatten().filter(|e| e.file_name() != ".git").collect();
            ents.sort_by_key(|e| (!e.file_type().map(|t| t.is_dir()).unwrap_or(false), e.file_name().to_string_lossy().to_lowercase()));
            for e in ents {
                let p = e.path();
                let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
                let expanded = is_dir && exp.contains(&p);
                out.push(TreeEntry { name: e.file_name().to_string_lossy().into_owned(), path: p.clone(), depth, is_dir, expanded });
                if expanded && depth < 12 { walk(&p, depth + 1, exp, out); }
            }
        }
        walk(&self.sidebar.root.clone(), 0, &self.sidebar.expanded, &mut out);
        self.sidebar.entries = out;
        self.sidebar.sel = self.sidebar.sel.min(self.sidebar.entries.len().saturating_sub(1));
    }

    fn sidebar_activate(&mut self) {
        let Some(e) = self.sidebar.entries.get(self.sidebar.sel) else { return };
        let path = e.path.clone();
        if e.is_dir {
            if !self.sidebar.expanded.remove(&path) { self.sidebar.expanded.insert(path); }
            self.rebuild_tree();
        } else {
            self.open_path(&path, None);
            self.sidebar.focus = false;
        }
    }

    fn sidebar_key(&mut self, k: KeyEvent) {
        let n = self.sidebar.entries.len();
        match k.code {
            KeyCode::Up => { if self.sidebar.sel > 0 { self.sidebar.sel -= 1; } }
            KeyCode::Down => { if self.sidebar.sel + 1 < n { self.sidebar.sel += 1; } }
            KeyCode::Enter | KeyCode::Right => self.sidebar_activate(),
            KeyCode::Left => {
                if let Some(e) = self.sidebar.entries.get(self.sidebar.sel) {
                    if e.is_dir && e.expanded { let p = e.path.clone(); self.sidebar.expanded.remove(&p); self.rebuild_tree(); }
                    else if let Some(parent) = e.path.parent().map(|p| p.to_path_buf()) {
                        if let Some(i) = self.sidebar.entries.iter().position(|x| x.path == parent) { self.sidebar.sel = i; }
                    }
                }
            }
            KeyCode::Esc | KeyCode::Tab => self.sidebar.focus = false,
            KeyCode::Char('r') => { self.rebuild_tree(); self.say("refreshed"); }
            _ => {
                if self.keymap.get(&chord_of(&k)).map(|c| c.as_str()) == Some("toggle_sidebar") { self.run("toggle_sidebar"); }
            }
        }
    }

    // ---------------------------------------------------------- commands
    pub fn run(&mut self, cmd: &str) {
        if cmd != "complete_word" { self.comp = None; }
        let multi_kinds = ["left", "right", "up", "down", "home", "end", "word_left", "word_right"];
        if let Some(m) = cmd.strip_prefix("move_").filter(|m| MOVES.iter().any(|x| x.0 == *m)) {
            if !self.bi().extra.is_empty() { if multi_kinds.contains(&m) { self.multi_move(m, false); return; } self.clear_extras(); }
            self.do_move(m, false); return;
        }
        if let Some(m) = cmd.strip_prefix("select_").filter(|m| MOVES.iter().any(|x| x.0 == *m)) {
            if !self.bi().extra.is_empty() { if multi_kinds.contains(&m) { self.multi_move(m, true); return; } self.clear_extras(); }
            self.do_move(m, true); return;
        }
        if let Some(n) = cmd.strip_prefix("goto_buffer_").and_then(|n| n.parse::<usize>().ok()) {
            if n >= 1 && n <= self.bufs.len() { self.cur = n - 1; self.follow = true; }
            return;
        }
        if !self.bi().extra.is_empty() {
            match cmd {
                "backspace" => { self.multi_backspace(); return; }
                "delete" => { self.multi_delete(); return; }
                "newline" => { self.multi_newline(); return; }
                "tab" => { let u = self.indent_unit(); let t = if self.bi().expand_tab { let tw = self.bi().tab_width; " ".repeat(tw) } else { u }; self.multi_insert(&t); return; }
                "paste" => { let t = if self.clip.is_empty() { util::get_system_clipboard().unwrap_or_default() } else { self.clip.clone() }; if !t.is_empty() { self.multi_paste(&t); } return; }
                "copy" => { self.multi_copy(false); return; }
                "cut" => { self.multi_copy(true); return; }
                "add_next_occurrence" | "select_all_occurrences" | "add_cursor_above" | "add_cursor_below" | "escape" => {}
                _ => { self.clear_extras(); }
            }
        }
        let nonbreaking = matches!(cmd, "tab" | "backspace" | "delete" | "newline" | "complete_word" | "toggle_comment");
        if !nonbreaking { self.b().break_group(); }
        match cmd {
            "save" => self.save(), "save_all" => self.save_all(),
            "save_as" => { let init = self.bi().path.as_ref().map(|p| p.display().to_string()).unwrap_or_default(); self.open_prompt(PromptKind::SaveAs, "Save as: ", &init) }
            "open" => self.open_prompt(PromptKind::Open, "Open file: ", ""),
            "quick_open" => self.open_picker(PickKind::File),
            "new" => self.new_scratch(""),
            "close" => self.close_buffer(false), "quit" => self.quit_cmd(),
            "reload" => {
                if let Some(p) = self.bi().path.clone() {
                    match std::fs::read_to_string(&p) {
                        Ok(t) => {
                            let cur = self.bi().cursor;
                            self.b().break_group();
                            let end = (self.bi().lines.len() - 1, self.bi().line_len(self.bi().lines.len() - 1));
                            self.b().delete((0, 0), end); self.b().insert((0, 0), &t.replace("\r\n", "\n"));
                            let c = self.bi().clamp(cur); self.b().cursor = c; self.b().anchor = None; self.b().modified = false;
                            self.say("reloaded from disk (undo available)");
                        }
                        Err(e) => self.err(format!("reload failed: {e}")),
                    }
                }
            }
            "goto_line" => self.open_prompt(PromptKind::Goto, "Go to line[:col]: ", ""),
            "goto_bracket" => { if let Some((a, b)) = self.bracket_match() { let target = if a == self.bi().cursor || (a.0 == self.bi().cursor.0 && a.1 + 1 == self.bi().cursor.1) { b } else { a }; self.set_cursor(target, false); self.sync_want(); } else { self.err("no bracket here"); } }
            "next_buffer" => { self.cur = (self.cur + 1) % self.bufs.len(); self.follow = true; }
            "prev_buffer" => { self.cur = (self.cur + self.bufs.len() - 1) % self.bufs.len(); self.follow = true; }
            "buffers" => self.open_picker(PickKind::Buffer),
            "toggle_sidebar" => {
                if !self.sidebar.visible { self.sidebar.visible = true; self.sidebar.focus = true; self.rebuild_tree(); }
                else if !self.sidebar.focus { self.sidebar.focus = true; }
                else { self.sidebar.visible = false; self.sidebar.focus = false; }
            }
            "undo" => { self.clear_extras(); match self.b().undo() { Some(p) => { self.b().cursor = p; self.b().anchor = None; self.sync_want(); } None => self.say("nothing to undo") } }
            "redo" => { self.clear_extras(); match self.b().redo() { Some(p) => { self.b().cursor = p; self.b().anchor = None; self.sync_want(); } None => self.say("nothing to redo") } }
            "cut" => self.copy(true), "copy" => { self.copy(false); self.say("copied"); }
            "paste" => self.paste(),
            "select_all" => { let n = self.bi().lines.len(); self.b().anchor = Some((0, 0)); let e = (n - 1, self.bi().line_len(n - 1)); self.b().cursor = e; }
            "select_line" => { let (r1, r2) = self.sel_rows(); self.b().anchor = Some((r1, 0)); let e = if r2 + 1 < self.bi().lines.len() { (r2 + 1, 0) } else { (r2, self.bi().line_len(r2)) }; self.b().cursor = e; self.sync_want(); }
            "duplicate_line_down" => self.duplicate(true), "duplicate_line_up" => self.duplicate(false),
            "delete_line" => self.delete_lines(),
            "move_line_up" => self.move_lines(false), "move_line_down" => self.move_lines(true),
            "toggle_comment" => self.toggle_comment(),
            "indent" => self.indent_rows(), "dedent" => self.dedent_rows(), "tab" => self.tab(),
            "complete_word" => self.complete_word(),
            "join_lines" => self.join_lines(), "sort_lines" => self.sort_lines(),
            "upper_case" => self.map_selection(|s| s.to_uppercase()), "lower_case" => self.map_selection(|s| s.to_lowercase()),
            "trim_whitespace" => {
                let mut n = 0;
                self.b().break_group();
                for r in 0..self.bi().lines.len() {
                    let line = self.bi().lines[r].clone();
                    let mut e = line.len(); while e > 0 && (line[e - 1] == ' ' || line[e - 1] == '\t') { e -= 1; }
                    if e < line.len() { self.b().delete((r, e), (r, line.len())); n += 1; }
                }
                self.b().break_group();
                let c = self.bi().clamp(self.bi().cursor); self.b().cursor = c;
                self.say(format!("trimmed {n} line(s)"));
            }
            "insert_line_below" => self.insert_line(true), "insert_line_above" => self.insert_line(false),
            "delete_word_back" => self.delete_word(true), "delete_word_forward" => self.delete_word(false),
            "backspace" => self.backspace(), "delete" => self.delete_fwd(), "newline" => self.newline(),
            "find" => { let init = self.selection_or_word(); let o = if init.is_empty() { self.last_find.clone() } else { init }; self.open_prompt(PromptKind::Find, "Find: ", &o); }
            "find_next" => self.find_step(true), "find_prev" => self.find_step(false),
            "replace" => { let init = self.selection_or_word(); let o = if init.is_empty() { self.last_find.clone() } else { init }; self.open_prompt(PromptKind::ReplaceFind, "Replace: ", &o); }
            "find_in_files" => { let init = self.selection_or_word(); self.open_prompt(PromptKind::Grep, "Search in project: ", &init); }
            "toggle_wrap" => { self.cfg.wrap = !self.cfg.wrap; self.b().left_col = 0; self.say(if self.cfg.wrap { "soft wrap: on" } else { "soft wrap: off" }); }
            "cycle_line_numbers" => { self.cfg.line_numbers = match self.cfg.line_numbers { LineNum::Abs => LineNum::Rel, LineNum::Rel => LineNum::Off, LineNum::Off => LineNum::Abs }; }
            "theme_picker" => self.open_picker(PickKind::Theme),
            "toggle_guides" => self.cfg.indent_guides = !self.cfg.indent_guides,
            "command_palette" => self.open_picker(PickKind::Command),
            "run_shell" => self.open_prompt(PromptKind::Shell, "Run: ", ""),
            "git_refresh" => {
                if let Some(p) = self.bi().path.clone() { let n = self.bi().lines.len(); let m = util::git_marks(&p, n); self.b().git = m; }
                self.branch = util::git_branch(&self.cwd); self.say("git refreshed");
            }
            "reload_config" => {
                let (c, warns) = Config::load();
                let name = c.theme.clone();
                self.cfg = c; self.rebuild_keymap();
                if let Some(t) = self.themes.iter().find(|t| t.name == name) { self.theme = t.clone(); }
                if warns.is_empty() { self.say("config reloaded"); } else { self.err(format!("config: {}", warns[0])); }
            }
            "help" => { let t = self.help_text(); self.new_scratch(&t); }
            "escape" => { self.b().anchor = None; self.b().extra.clear(); self.hl_search = false; }
            "toggle_regex" => { self.find_regex = !self.find_regex; self.say(if self.find_regex { "regex search: on (find/replace patterns are regular expressions; $1 in replacement)" } else { "regex search: off" }); }
            "add_next_occurrence" => self.add_next_occurrence(),
            "select_all_occurrences" => self.select_all_occurrences(),
            "add_cursor_above" => self.add_cursor_vertical(false),
            "add_cursor_below" => self.add_cursor_vertical(true),
            _ => self.err(format!("unknown command: {cmd}")),
        }
    }

    pub fn help_text(&self) -> String {
        let mut t = String::from("SA Editor — keybindings (customize in ~/.config/sae/sae.conf, [keys])\n\n");
        for (name, desc) in COMMANDS {
            let b = self.bindings_for(name);
            t.push_str(&format!("  {:<22} {:<38} {}\n", name, desc, b));
        }
        t.push_str("\n  alt-1 … alt-9          jump to buffer n\n  arrows / home / end / pageup / pagedown, with shift = select\n");
        t
    }

    // ------------------------------------------------------------ input
    pub fn handle_event(&mut self, ev: Event) {
        self.relayout();
        match ev {
            Event::Resize(w, h) => { self.w = w as usize; self.h = h as usize; self.relayout(); }
            Event::Key(k) => { if k.kind != KeyEventKind::Release { self.handle_key(k); } }
            Event::Mouse(m) => self.handle_mouse(m),
            Event::Paste(s) => {
                if let Some(p) = self.prompt.as_mut() { for c in s.chars().filter(|c| *c != '\n') { p.text.insert(p.cur, c); p.cur += 1; } }
                else if self.picker.is_none() { if self.bi().extra.is_empty() { self.paste_text(&s, false); } else { self.multi_paste(&s); } }
            }
            _ => {}
        }
    }

    pub fn handle_key(&mut self, k: KeyEvent) {
        self.follow = true;
        self.msg = self.msg.take().filter(|m| m.1.elapsed() < Duration::from_secs(6));
        if self.prompt.is_some() { self.prompt_key(k); return; }
        if self.picker.is_some() { self.picker_key(k); return; }
        if self.sidebar.visible && self.sidebar.focus { self.sidebar_key(k); return; }
        let chord = chord_of(&k);
        if let Some(cmd) = self.keymap.get(&chord).cloned() { self.run(&cmd); return; }
        if let KeyCode::Char(c) = k.code {
            if !k.modifiers.contains(KeyModifiers::CONTROL) && !k.modifiers.contains(KeyModifiers::ALT) {
                self.comp = None;
                if !self.bi().extra.is_empty() { if !is_word(c) { self.b().break_group(); } self.multi_insert(&c.to_string()); } else { self.type_char(c); }
            }
        }
    }

    pub fn pos_at(&self, x: usize, y: usize) -> Pos {
        let b = self.bi();
        let (mut row, mut sub) = (b.top_row, b.top_sub);
        let mut yy = self.layout.main_y;
        while yy < y {
            let n = self.segs(row.min(b.lines.len() - 1)).len();
            if sub + 1 < n { sub += 1; } else if row + 1 < b.lines.len() { row += 1; sub = 0; } else { break; }
            yy += 1;
        }
        let row = row.min(b.lines.len() - 1);
        let segs = self.segs(row);
        let sub = sub.min(segs.len() - 1);
        let want = x.saturating_sub(self.layout.text_x) + if self.cfg.wrap { 0 } else { b.left_col };
        let (s, e) = segs[sub];
        let (mut i, mut w) = (s, 0usize);
        while i < e {
            let cw = char_w(b.lines[row][i], w, b.tab_width);
            if want < w + (cw + 1) / 2 { break; }
            w += cw; i += 1;
        }
        (row, i)
    }

    fn handle_mouse(&mut self, m: MouseEvent) {
        if self.prompt.is_some() { return; }
        let (x, y) = (m.column as usize, m.row as usize);
        if self.picker.is_some() {
            let mut click = false;
            let (w, h) = (self.w, self.h);
            if let Some(p) = self.picker.as_mut() {
                match m.kind {
                    MouseEventKind::ScrollUp => { if p.sel > 0 { p.sel -= 1; } }
                    MouseEventKind::ScrollDown => { if p.sel + 1 < p.filtered.len() { p.sel += 1; } }
                    MouseEventKind::Down(MouseButton::Left) => {
                        let (bx, by, bw, _) = crate::ui::picker_box(w, h);
                        if x >= bx && x < bx + bw && y >= by + 2 {
                            let row = y - by - 2 + crate::ui::pick_start(p.sel);
                            if row < p.filtered.len() && y < by + 2 + crate::ui::PICK_ROWS { p.sel = row; click = true; }
                        }
                    }
                    _ => {}
                }
            }
            if click { self.picker_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)); }
            return;
        }
        let l = self.layout;
        match m.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if y == 0 {
                    if let Some(&(_, _, i)) = self.tab_hits.iter().find(|h| x >= h.0 && x < h.1) { self.cur = i; self.follow = true; }
                } else if x < l.side_w && y >= l.main_y && y < l.main_y + l.main_h {
                    let i = self.sidebar.scroll + (y - l.main_y);
                    if i < self.sidebar.entries.len() { self.sidebar.sel = i; self.sidebar.focus = true; self.sidebar_activate(); }
                } else if x >= l.text_x && y >= l.main_y && y < l.main_y + l.main_h {
                    self.sidebar.focus = false;
                    let p = self.pos_at(x, y);
                    self.set_cursor(p, false); self.sync_want(); self.mouse_down = true; self.follow = true;
                }
            }
            MouseEventKind::Drag(MouseButton::Left) if self.mouse_down => {
                let y2 = y.clamp(l.main_y, l.main_y + l.main_h - 1);
                let p = self.pos_at(x.max(l.text_x), y2);
                self.set_cursor(p, true); self.sync_want(); self.follow = true;
            }
            MouseEventKind::Up(_) => self.mouse_down = false,
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                if x < l.side_w { 
                    let n = self.sidebar.entries.len();
                    if m.kind == MouseEventKind::ScrollUp { self.sidebar.scroll = self.sidebar.scroll.saturating_sub(3); } else { self.sidebar.scroll = (self.sidebar.scroll + 3).min(n.saturating_sub(1)); }
                } else {
                    self.follow = false;
                    self.scroll_view(if m.kind == MouseEventKind::ScrollUp { -3 } else { 3 });
                }
            }
            _ => {}
        }
    }

    pub fn scroll_view(&mut self, d: isize) {
        let nrows = self.bi().lines.len();
        for _ in 0..d.unsigned_abs() {
            let (row, sub) = (self.bi().top_row.min(nrows - 1), self.bi().top_sub);
            let n = self.segs(row).len();
            if d > 0 {
                if sub + 1 < n { self.b().top_sub = sub + 1; } else if row + 1 < nrows { self.b().top_row = row + 1; self.b().top_sub = 0; }
            } else if sub > 0 { self.b().top_sub = sub - 1; } else if row > 0 {
                let pn = self.segs(row - 1).len(); self.b().top_row = row - 1; self.b().top_sub = pn - 1;
            }
        }
    }

    fn back_rows(&self, mut row: usize, mut sub: usize, n: usize) -> (usize, usize) {
        for _ in 0..n {
            if sub > 0 { sub -= 1; } else if row > 0 { row -= 1; sub = self.segs(row).len() - 1; } else { break; }
        }
        (row, sub)
    }

    pub fn ensure_visible(&mut self) {
        let h = self.layout.main_h;
        let so = self.cfg.scrolloff.min(h.saturating_sub(1) / 2);
        let (cr, _) = self.bi().cursor;
        let (cs, off) = self.cursor_vis();
        let (tr, ts) = (self.bi().top_row.min(self.bi().lines.len() - 1), self.bi().top_sub);
        if (cr, cs) < (tr, ts) {
            let (r, s) = self.back_rows(cr, cs, so);
            self.b().top_row = r; self.b().top_sub = s;
        } else {
            let dist = self.vrows(tr, ts, cr, cs);
            if dist < so && (tr, ts) != (0, 0) {
                let (r, s) = self.back_rows(cr, cs, so);
                self.b().top_row = r; self.b().top_sub = s;
            } else if dist + so >= h {
                let (r, s) = self.back_rows(cr, cs, h.saturating_sub(1 + so));
                self.b().top_row = r; self.b().top_sub = s;
            }
        }
        if !self.cfg.wrap {
            let tw = self.layout.text_w; let margin = 6.min(tw / 3);
            let left = self.bi().left_col;
            if off < left + margin { self.b().left_col = off.saturating_sub(margin); }
            else if off + margin >= left + tw { self.b().left_col = off + margin + 1 - tw; }
        } else { self.b().left_col = 0; }
    }

    fn vrows(&self, tr: usize, ts: usize, cr: usize, cs: usize) -> usize {
        if (cr, cs) < (tr, ts) { return 0; }
        if tr == cr { return cs - ts; }
        let mut n = self.segs(tr).len() - ts;
        for r in tr + 1..cr { n += self.segs(r).len(); }
        n + cs
    }

    pub fn tick(&mut self) {
        if self.cfg.autosave_secs > 0 && self.last_autosave.elapsed().as_secs() >= self.cfg.autosave_secs {
            self.last_autosave = Instant::now();
            if self.bufs.iter().any(|b| b.modified && b.path.is_some()) { self.save_all(); }
        }
        if self.last_mtime_check.elapsed() >= Duration::from_secs(2) {
            self.last_mtime_check = Instant::now();
            if let Some(p) = self.bi().path.clone() {
                let m = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
                if m.is_some() && m != self.bi().mtime {
                    if self.bi().modified { self.b().mtime = m; self.err("file changed on disk (you have unsaved edits)"); }
                    else if let Ok(t) = std::fs::read_to_string(&p) {
                        let cur = self.bi().cursor;
                        self.b().set_text(&t); self.b().mtime = m;
                        let c = self.bi().clamp(cur); self.b().cursor = c; self.b().anchor = None;
                        self.say("reloaded: changed on disk");
                    }
                }
            }
        }
    }

    pub fn expire_msg(&mut self) -> bool {
        if let Some((_, t, _)) = &self.msg { if t.elapsed() > Duration::from_secs(6) { self.msg = None; return true; } }
        false
    }
}

