use crate::config::LineNum;
use crate::editor::{char_w, Editor, PickKind, PromptKind};
use crate::screen::{Screen, Style};
use crate::syntax::Kind;
use crate::theme::Theme;
use unicode_width::UnicodeWidthStr;

pub const PICK_ROWS: usize = 10;
pub fn pick_start(sel: usize) -> usize { if sel >= PICK_ROWS { sel + 1 - PICK_ROWS } else { 0 } }
pub fn picker_box(w: usize, h: usize) -> (usize, usize, usize, usize) {
    let bw = w.saturating_sub(4).clamp(20.min(w), 78);
    let bh = PICK_ROWS + 3;
    (w.saturating_sub(bw) / 2, if h > bh + 2 { 1 } else { 0 }, bw, bh)
}

impl Editor {
    pub fn draw(&mut self, sc: &mut Screen) -> Option<(usize, usize)> {
        if sc.w != self.w || sc.h != self.h { sc.resize(self.w, self.h); }
        self.relayout();
        if self.follow { self.ensure_visible(); }
        let t = self.theme.clone();
        sc.clear(Style::new(t.get("fg"), t.get("bg")));
        self.draw_tabs(sc, &t);
        if self.layout.side_w > 0 { self.draw_sidebar(sc, &t); }
        let mut cursor = self.draw_text(sc, &t);
        self.draw_status(sc, &t);
        let pc = self.draw_msg_line(sc, &t);
        if let Some(c) = self.draw_picker(sc, &t) { cursor = Some(c); }
        if let Some(c) = pc { cursor = Some(c); }
        cursor
    }

    fn draw_tabs(&mut self, sc: &mut Screen, t: &Theme) {
        self.tab_hits.clear();
        let inactive = Style::new(t.get("tab_fg"), t.get("tab_inactive"));
        sc.fill(0, 0, self.w, inactive);
        let labels: Vec<String> = self.bufs.iter().map(|b| format!(" {}{} ", b.display_name(), if b.modified { " ●" } else { "" })).collect();
        let widths: Vec<usize> = labels.iter().map(|l| l.width()).collect();
        let mut first = 0;
        while first < self.cur && widths[first..=self.cur].iter().sum::<usize>() > self.w { first += 1; }
        let mut x = 0;
        for i in first..labels.len() {
            if x >= self.w { break; }
            let st = if i == self.cur { Style::new(t.get("fg"), t.get("tab_active")).bold() } else { inactive };
            let used = sc.text(x, 0, &labels[i], st, self.w - x);
            if i == self.cur { for k in 0..used { let c = k; let _ = c; } }
            self.tab_hits.push((x, x + used, i));
            x += used;
        }
    }

    fn draw_sidebar(&mut self, sc: &mut Screen, t: &Theme) {
        let l = self.layout;
        let bg = Style::new(t.get("fg"), t.get("sidebar_bg"));
        for y in 0..l.main_h { sc.fill(0, l.main_y + y, l.side_w, bg); }
        for y in 0..l.main_h + 2 { sc.put(l.side_w, l.main_y + y - 0, '│', Style::new(t.get("gutter"), t.get("bg"))); }
        let h = l.main_h;
        let sel = self.sidebar.sel;
        if sel < self.sidebar.scroll { self.sidebar.scroll = sel; }
        if sel >= self.sidebar.scroll + h { self.sidebar.scroll = sel + 1 - h; }
        let cur_path = self.bi().path.clone().map(|p| if p.is_absolute() { p } else { self.cwd.join(p) });
        for yy in 0..h {
            let i = self.sidebar.scroll + yy;
            let Some(e) = self.sidebar.entries.get(i) else { break };
            let selected = i == sel;
            let row_bg = if selected { if self.sidebar.focus { t.get("selection") } else { t.get("cursorline") } } else { t.get("sidebar_bg") };
            let is_cur = cur_path.as_ref() == Some(&e.path);
            let fg = if e.is_dir { t.get("func") } else if is_cur { t.get("accent") } else { t.get("fg") };
            let st = Style::new(fg, row_bg);
            sc.fill(0, l.main_y + yy, l.side_w, st);
            let label = format!("{}{}{}", "  ".repeat(e.depth), if e.is_dir { if e.expanded { "▾ " } else { "▸ " } } else { "  " }, e.name);
            sc.text(0, l.main_y + yy, &label, if is_cur { st.bold() } else { st }, l.side_w);
        }
    }

    fn draw_text(&mut self, sc: &mut Screen, t: &Theme) -> Option<(usize, usize)> {
        let l = self.layout;
        let sep = if l.side_w > 0 { 1 } else { 0 };
        let gx = l.side_w + sep;
        let wrap = self.cfg.wrap;
        let tw = l.text_w;
        let (cur_row, _) = self.bi().cursor;
        let sel = self.bi().selection();
        let nrows = self.bi().lines.len();
        let left_col = if wrap { 0 } else { self.bi().left_col };
        let tab_w = self.bi().tab_width;
        let (mut row, mut sub) = (self.bi().top_row.min(nrows - 1), self.bi().top_sub);
        let matcher = if self.hl_search && !self.last_find.is_empty() { self.matcher(&self.last_find).ok() } else { None };
        let all_sels = self.all_sels();
        let extra_cursors: Vec<(usize, usize)> = self.bi().extra.iter().map(|x| x.1).collect();
        let bm = self.bracket_match();
        let (cvis_sub, coff) = self.cursor_vis();
        let digits = nrows.max(1).to_string().len().max(2);
        let mut kinds: Vec<Kind> = Vec::new();
        let mut kinds_row = usize::MAX;
        let mut cursor_scr = None;
        let (fg, bg) = (t.get("fg"), t.get("bg"));

        for yy in 0..l.main_h {
            let y = l.main_y + yy;
            if row >= nrows {
                if l.gutter_w > 0 { sc.put(gx + l.gutter_w.saturating_sub(2), y, '~', Style::new(t.get("gutter"), bg)); }
                continue;
            }
            let segs = self.segs(row);
            let si = sub.min(segs.len() - 1);
            let (s, e) = segs[si];
            let is_cur = row == cur_row;
            let row_bg = if is_cur && self.cfg.cursor_line && sel.is_none() && extra_cursors.is_empty() { t.get("cursorline") } else { bg };
            sc.fill(gx, y, l.gutter_w + tw, Style::new(fg, row_bg));

            if si == 0 {
                let mut gxx = gx;
                if self.cfg.git_gutter {
                    match self.bi().git.get(row).copied().unwrap_or(0) {
                        1 => { sc.put(gxx, y, '▎', Style::new(t.get("git_add"), row_bg)); }
                        2 => { sc.put(gxx, y, '▎', Style::new(t.get("git_mod"), row_bg)); }
                        3 => { sc.put(gxx, y, '▁', Style::new(t.get("git_del"), row_bg)); }
                        _ => {}
                    }
                    gxx += 1;
                }
                if self.cfg.line_numbers != LineNum::Off {
                    let n = match self.cfg.line_numbers { LineNum::Rel if !is_cur => row.abs_diff(cur_row), _ => row + 1 };
                    let txt = if self.cfg.line_numbers == LineNum::Rel && is_cur { format!("{:<w$}", n, w = digits) } else { format!("{:>w$}", n, w = digits) };
                    let st = if is_cur { Style::new(t.get("gutter_cur"), row_bg).bold() } else { Style::new(t.get("gutter"), row_bg) };
                    sc.text(gxx, y, &txt, st, digits);
                }
            }

            if kinds_row != row { self.b().highlight_row(row, &mut kinds); kinds_row = row; }
            let line = &self.bi().lines[row];
            let first_nb = line.iter().position(|c| *c != ' ' && *c != '\t').unwrap_or(line.len());
            let sel_ranges: Vec<(usize, usize)> = all_sels.iter().filter(|x| x.0 != x.1).filter_map(|x| {
                let (a, b) = (x.0.min(x.1), x.0.max(x.1));
                if row < a.0 || row > b.0 { None } else { Some((if row == a.0 { a.1 } else { 0 }, if row == b.0 { b.1 } else { line.len() + 1 })) }
            }).collect();
            let matches: Vec<(usize, usize)> = matcher.as_ref().map(|m| m.find_all(line)).unwrap_or_default();
            let mut w = 0usize;
            for i in s..e {
                let ch = line[i];
                let cw = char_w(ch, w, tab_w);
                let sx = w as isize - left_col as isize;
                let visible = sx >= 0 && (sx as usize) + cw <= tw;
                if visible {
                    let kind = kinds.get(i).copied().unwrap_or(Kind::Normal);
                    let mut cfg = match kind {
                        Kind::Keyword => Style::new(t.get("kw"), row_bg),
                        Kind::Type => Style::new(t.get("ty"), row_bg),
                        Kind::Str => Style::new(t.get("string"), row_bg),
                        Kind::Comment => Style::new(t.get("comment"), row_bg).italic(),
                        Kind::Number => Style::new(t.get("number"), row_bg),
                        Kind::Func => Style::new(t.get("func"), row_bg),
                        Kind::Punct => Style::new(t.get("punct"), row_bg),
                        Kind::Attr => Style::new(t.get("attr"), row_bg),
                        Kind::Normal => Style::new(fg, row_bg),
                    };
                    if matches.iter().any(|&(a, b)| i >= a && i < b) { cfg.bg = t.get("search"); }
                    if let Some((a, b)) = bm { if (row, i) == a || (row, i) == b { cfg.bg = t.get("bracket"); cfg.bold = true; } }
                    if sel_ranges.iter().any(|&(a, b)| i >= a && i < b) { cfg.bg = t.get("selection"); }
                    if extra_cursors.contains(&(row, i)) { cfg.bg = t.get("accent"); cfg.fg = t.get("bg"); }
                    let x = l.text_x + sx as usize;
                    if ch == '\t' {
                        for k in 0..cw { sc.put(x + k, y, ' ', cfg); }
                    } else if ch == ' ' && self.cfg.indent_guides && si == 0 && i < first_nb && w > 0 && w % tab_w == 0 {
                        sc.put(x, y, '│', Style::new(t.get("gutter"), cfg.bg));
                    } else if ch.is_control() {
                        sc.put(x, y, '·', Style::new(t.get("error"), cfg.bg));
                    } else {
                        sc.put(x, y, ch, cfg);
                    }
                }
                w += cw;
            }
            if e == line.len() && w >= left_col && w - left_col < tw {
                if extra_cursors.contains(&(row, line.len())) { sc.put(l.text_x + w - left_col, y, ' ', Style::new(fg, t.get("accent"))); }
                else if sel_ranges.iter().any(|&(a, b)| b > line.len() && a <= line.len()) { sc.put(l.text_x + w - left_col, y, ' ', Style::new(fg, t.get("selection"))); }
            }
            if is_cur && si == cvis_sub && coff >= left_col && coff - left_col < tw + 1 {
                cursor_scr = Some((l.text_x + (coff - left_col).min(tw - 1), y));
            }
            if si + 1 < segs.len() { sub = si + 1; } else { row += 1; sub = 0; }
        }
        cursor_scr
    }

    fn draw_status(&mut self, sc: &mut Screen, t: &Theme) {
        let l = self.layout;
        let st = Style::new(t.get("status_fg"), t.get("status_bg"));
        sc.fill(0, l.status_y, self.w, st);
        let b = self.bi();
        let (r, c) = b.cursor;
        let name = b.display_name();
        let left = format!(" {}{}", name, if b.modified { " ●" } else { "" });
        let sel_info = if !b.extra.is_empty() { format!("  [{} cursors]", b.extra.len() + 1) } else { b.selection().map(|(s, e)| format!("  ({} sel)", b.text_in(s, e).chars().count())).unwrap_or_default() };
        let indent = if b.expand_tab { format!("Spaces: {}", b.tab_width) } else { format!("Tabs: {}", b.tab_width) };
        let branch = self.branch.as_ref().map(|x| format!("  ⎇ {x}")).unwrap_or_default();
        let short_sel = if !b.extra.is_empty() { format!(" [{}]", b.extra.len() + 1) } else { b.selection().map(|(s, e)| format!(" ({})", b.text_in(s, e).chars().count())).unwrap_or_default() };
        let candidates = [
            format!("Ln {}, Col {}{}   {}   {}   {}   {}{} ", r + 1, c + 1, sel_info, indent, if b.crlf { "CRLF" } else { "LF" }, b.lang.name, if b.lossy { "UTF-8?" } else { "UTF-8" }, branch),
            format!("Ln {}, Col {}{}   {}   {} ", r + 1, c + 1, sel_info, indent, b.lang.name),
            format!("Ln {}, Col {}{} ", r + 1, c + 1, sel_info),
            format!("{}:{}{} ", r + 1, c + 1, short_sel),
        ];
        let lw = left.width();
        let right = candidates.iter().find(|x| x.width() + lw + 2 <= self.w).unwrap_or(&candidates[3]).clone();
        let rw = right.width();
        sc.text(self.w.saturating_sub(rw), l.status_y, &right, st, rw);
        sc.text(0, l.status_y, &left, st.bold(), self.w.saturating_sub(rw + 1));
        let accent = Style::new(t.get("bg"), t.get("accent")).bold();
        let tag = if self.sidebar.visible && self.sidebar.focus { " EXPLORER " } else { "" };
        if !tag.is_empty() { sc.text(self.w.saturating_sub(tag.len() + 1), l.status_y, tag, accent, tag.len()); }
    }

    fn draw_msg_line(&mut self, sc: &mut Screen, t: &Theme) -> Option<(usize, usize)> {
        let y = self.layout.msg_y;
        let base = Style::new(t.get("fg"), t.get("bg"));
        sc.fill(0, y, self.w, base);
        if let Some(p) = &self.prompt {
            let confirm = matches!(p.kind, PromptKind::ConfirmQuit | PromptKind::ConfirmClose);
            let ls = Style::new(t.get("accent"), t.get("bg")).bold();
            let lw = sc.text(0, y, &p.label, ls, self.w);
            if confirm { return None; }
            let text: String = p.text.iter().collect();
            sc.text(lw, y, &text, base, self.w.saturating_sub(lw));
            let cw: usize = p.text[..p.cur].iter().map(|c| char_w(*c, 0, 4)).sum();
            return Some(((lw + cw).min(self.w - 1), y));
        }
        if let Some((m, _, is_err)) = &self.msg {
            let st = Style::new(if *is_err { t.get("error") } else { t.get("accent") }, t.get("bg"));
            sc.text(1, y, m, st, self.w.saturating_sub(2));
        } else {
            let hint = " Ctrl+K commands  ·  Ctrl+P open  ·  Ctrl+F find  ·  Ctrl+S save  ·  Ctrl+Q quit";
            sc.text(0, y, hint, Style::new(t.get("comment"), t.get("bg")), self.w);
        }
        None
    }

    fn draw_picker(&mut self, sc: &mut Screen, t: &Theme) -> Option<(usize, usize)> {
        let p = self.picker.as_ref()?;
        let (bx, by, bw, bh) = picker_box(self.w, self.h);
        let bg = t.get("overlay_bg");
        let base = Style::new(t.get("fg"), bg);
        for y in 0..bh.min(self.h.saturating_sub(by)) { sc.fill(bx, by + y, bw, base); }
        let title = match p.kind { PickKind::Grep => p.title.clone(), _ => p.title.clone() };
        sc.text(bx + 1, by, &title, Style::new(t.get("accent"), bg).bold(), bw - 2);
        let q: String = p.query.iter().collect();
        sc.text(bx + 1, by + 1, "› ", Style::new(t.get("accent"), bg), 2);
        sc.text(bx + 3, by + 1, &q, base, bw.saturating_sub(4));
        let start = pick_start(p.sel);
        for k in 0..PICK_ROWS {
            let idx = start + k;
            let Some(&item_i) = p.filtered.get(idx) else { break };
            let it = &p.items[item_i];
            let selected = idx == p.sel;
            let row_bg = if selected { t.get("selection") } else { bg };
            let y = by + 2 + k;
            sc.fill(bx, y, bw, Style::new(t.get("fg"), row_bg));
            let dw = it.detail.width().min(bw / 3);
            let lw = sc.text(bx + 1, y, &it.label, Style::new(t.get("fg"), row_bg), bw.saturating_sub(dw + 4));
            let _ = lw;
            if dw > 0 { sc.text(bx + bw - dw - 1, y, &it.detail, Style::new(t.get("comment"), row_bg), dw); }
        }
        let foot = format!("{}/{}  ↑↓ select · Enter · Esc", if p.filtered.is_empty() { 0 } else { p.sel + 1 }, p.filtered.len());
        sc.text(bx + 1, by + bh - 1, &foot, Style::new(t.get("comment"), bg), bw - 2);
        Some(((bx + 3 + q.width()).min(bx + bw - 2), by + 1))
    }
}
