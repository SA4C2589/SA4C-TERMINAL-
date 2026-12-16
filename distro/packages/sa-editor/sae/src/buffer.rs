use crate::syntax::{self, Kind, Lang};
use std::path::PathBuf;
use std::time::SystemTime;

pub type Pos = (usize, usize);

#[derive(Clone, Copy, PartialEq)]
enum OpKind { Ins, Del }

struct Op { kind: OpKind, pos: Pos, text: String, group: u32, cur_before: Pos }

pub struct Buffer {
    pub lines: Vec<Vec<char>>,
    pub path: Option<PathBuf>,
    pub modified: bool,
    pub lang: &'static Lang,
    undo: Vec<Op>,
    redo: Vec<Op>,
    clean_marker: Option<usize>,
    pub group: u32,
    pub crlf: bool,
    pub lossy: bool,
    pub mtime: Option<SystemTime>,
    hl_states: Vec<u8>,
    hl_valid: usize,
    scratch: Vec<Kind>,
    pub cursor: Pos,
    pub anchor: Option<Pos>,
    pub extra: Vec<(Pos, Pos)>,
    pub want_col: usize,
    pub top_row: usize,
    pub top_sub: usize,
    pub left_col: usize,
    pub git: Vec<u8>,
    pub tab_width: usize,
    pub expand_tab: bool,
    pub trim_ws: bool,
    pub final_nl: bool,
    pub is_scratch: bool,
}

pub fn end_pos(pos: Pos, text: &str) -> Pos {
    let nl = text.matches('\n').count();
    if nl == 0 {
        (pos.0, pos.1 + text.chars().count())
    } else {
        (pos.0 + nl, text.rsplit('\n').next().unwrap_or("").chars().count())
    }
}

impl Buffer {
    pub fn empty() -> Buffer {
        Buffer {
            lines: vec![Vec::new()], path: None, modified: false, lang: syntax::plain(),
            undo: Vec::new(), redo: Vec::new(), clean_marker: Some(0), group: 0, crlf: false, lossy: false,
            mtime: None, hl_states: vec![0], hl_valid: 1, scratch: Vec::new(), cursor: (0, 0), anchor: None, extra: Vec::new(),
            want_col: 0, top_row: 0, top_sub: 0, left_col: 0, git: Vec::new(), tab_width: 4, expand_tab: true,
            trim_ws: false, final_nl: true, is_scratch: false,
        }
    }

    pub fn from_text(text: &str) -> Buffer {
        let mut b = Buffer::empty();
        b.set_text(text);
        b
    }

    pub fn set_text(&mut self, text: &str) {
        let (t, crlf) = if text.contains("\r\n") { (text.replace("\r\n", "\n"), true) } else { (text.to_string(), false) };
        self.crlf = crlf;
        self.lines = t.split('\n').map(|l| l.chars().collect()).collect();
        if self.lines.is_empty() { self.lines.push(Vec::new()); }
        self.hl_valid = 1;
        self.hl_states = vec![0];
    }

    pub fn load(path: PathBuf) -> std::io::Result<Buffer> {
        let mut b = Buffer::empty();
        match std::fs::read(&path) {
            Ok(bytes) => {
                let (s, lossy) = match String::from_utf8(bytes) {
                    Ok(s) => (s, false),
                    Err(e) => (String::from_utf8_lossy(e.as_bytes()).into_owned(), true),
                };
                b.lossy = lossy;
                b.set_text(&s);
                b.mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        b.lang = syntax::detect(Some(&path));
        b.expand_tab = !b.lang.tabs;
        b.path = Some(path);
        Ok(b)
    }

    pub fn text(&self) -> String {
        let sep = if self.crlf { "\r\n" } else { "\n" };
        let mut out = String::new();
        for (i, l) in self.lines.iter().enumerate() {
            if i > 0 { out.push_str(sep); }
            out.extend(l.iter());
        }
        out
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        let path = self.path.clone().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, "no file name"))?;
        if self.trim_ws {
            for l in self.lines.iter_mut() { while matches!(l.last(), Some(' ') | Some('\t')) { l.pop(); } }
            self.invalidate(0);
        }
        let mut text = self.text();
        if self.final_nl && !self.lines.last().map(|l| l.is_empty()).unwrap_or(true) {
            text.push_str(if self.crlf { "\r\n" } else { "\n" });
            self.lines.push(Vec::new());
        }
        // write to temp file then rename (atomic); keep permissions when possible
        let tmp = path.with_extension(format!("{}.sae-tmp", path.extension().and_then(|e| e.to_str()).unwrap_or("")));
        let result = (|| {
            std::fs::write(&tmp, text.as_bytes())?;
            if let Ok(m) = std::fs::metadata(&path) { let _ = std::fs::set_permissions(&tmp, m.permissions()); }
            std::fs::rename(&tmp, &path)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&tmp);
            std::fs::write(&path, text.as_bytes())?; // fallback: direct write
        }
        self.mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        self.clean_marker = Some(self.undo.len());
        self.modified = false;
        self.lossy = false;
        Ok(())
    }

    pub fn line_len(&self, r: usize) -> usize { self.lines.get(r).map(|l| l.len()).unwrap_or(0) }

    pub fn clamp(&self, p: Pos) -> Pos {
        let r = p.0.min(self.lines.len() - 1);
        (r, p.1.min(self.lines[r].len()))
    }

    pub fn text_in(&self, a: Pos, b: Pos) -> String {
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        let mut s = String::new();
        if a.0 == b.0 {
            s.extend(self.lines[a.0][a.1..b.1.min(self.lines[a.0].len())].iter());
            return s;
        }
        s.extend(self.lines[a.0][a.1.min(self.lines[a.0].len())..].iter());
        for r in a.0 + 1..b.0 { s.push('\n'); s.extend(self.lines[r].iter()); }
        s.push('\n');
        s.extend(self.lines[b.0][..b.1.min(self.lines[b.0].len())].iter());
        s
    }

    fn invalidate(&mut self, row: usize) { self.hl_valid = self.hl_valid.min(row + 1); }

    fn raw_insert(&mut self, pos: Pos, text: &str) -> Pos {
        self.invalidate(pos.0);
        let parts: Vec<&str> = text.split('\n').collect();
        if parts.len() == 1 {
            let line = &mut self.lines[pos.0];
            let tail: Vec<char> = line.split_off(pos.1.min(line.len()));
            line.extend(parts[0].chars());
            let end = (pos.0, line.len());
            line.extend(tail);
            return end;
        }
        let cut = pos.1.min(self.lines[pos.0].len());
        let tail: Vec<char> = self.lines[pos.0].split_off(cut);
        self.lines[pos.0].extend(parts[0].chars());
        let mut at = pos.0 + 1;
        for mid in &parts[1..parts.len() - 1] {
            self.lines.insert(at, mid.chars().collect());
            at += 1;
        }
        let mut last: Vec<char> = parts[parts.len() - 1].chars().collect();
        let end = (at, last.len());
        last.extend(tail);
        self.lines.insert(at, last);
        end
    }

    fn raw_delete(&mut self, a: Pos, text: &str) {
        self.invalidate(a.0);
        let b = end_pos(a, text);
        if a.0 == b.0 {
            let l = &mut self.lines[a.0];
            let e = b.1.min(l.len());
            l.drain(a.1.min(e)..e);
        } else {
            let tail: Vec<char> = self.lines[b.0][b.1.min(self.lines[b.0].len())..].to_vec();
            self.lines[a.0].truncate(a.1);
            self.lines[a.0].extend(tail);
            self.lines.drain(a.0 + 1..=b.0);
        }
    }

    fn record(&mut self, kind: OpKind, pos: Pos, text: String) {
        self.redo.clear();
        let op = Op { kind, pos, text, group: self.group, cur_before: self.cursor };
        self.undo.push(op);
        let prev = self.undo.len() - 1;
        if let Some(m) = self.clean_marker { if m > prev { self.clean_marker = None; } }
        self.modified = Some(self.undo.len()) != self.clean_marker;
    }

    pub fn insert(&mut self, pos: Pos, text: &str) -> Pos {
        if text.is_empty() { return pos; }
        let pos = self.clamp(pos);
        let end = self.raw_insert(pos, text);
        self.record(OpKind::Ins, pos, text.to_string());
        end
    }

    pub fn delete(&mut self, a: Pos, b: Pos) -> String {
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        let (a, b) = (self.clamp(a), self.clamp(b));
        if a == b { return String::new(); }
        let text = self.text_in(a, b);
        self.raw_delete(a, &text);
        self.record(OpKind::Del, a, text.clone());
        text
    }

    pub fn break_group(&mut self) { self.group = self.group.wrapping_add(1); }

    pub fn undo(&mut self) -> Option<Pos> {
        let g = self.undo.last()?.group;
        let mut cur = None;
        while self.undo.last().map(|o| o.group == g).unwrap_or(false) {
            let op = self.undo.pop().unwrap();
            match op.kind {
                OpKind::Ins => self.raw_delete(op.pos, &op.text),
                OpKind::Del => { self.raw_insert(op.pos, &op.text); }
            }
            cur = Some(op.cur_before);
            self.redo.push(op);
        }
        self.modified = Some(self.undo.len()) != self.clean_marker;
        cur.map(|c| self.clamp(c))
    }

    pub fn redo(&mut self) -> Option<Pos> {
        let g = self.redo.last()?.group;
        let mut cur = None;
        while self.redo.last().map(|o| o.group == g).unwrap_or(false) {
            let op = self.redo.pop().unwrap();
            match op.kind {
                OpKind::Ins => { cur = Some(self.raw_insert(op.pos, &op.text)); }
                OpKind::Del => { self.raw_delete(op.pos, &op.text); cur = Some(op.pos); }
            }
            self.undo.push(op);
        }
        self.modified = Some(self.undo.len()) != self.clean_marker;
        cur.map(|c| self.clamp(c))
    }

    pub fn state_at(&mut self, row: usize) -> u8 {
        if self.hl_states.len() < self.lines.len() + 1 { self.hl_states.resize(self.lines.len() + 1, 0); }
        if self.hl_valid == 0 { self.hl_valid = 1; self.hl_states[0] = 0; }
        while self.hl_valid <= row && self.hl_valid <= self.lines.len() {
            let i = self.hl_valid - 1;
            let st = self.hl_states[i];
            let ns = syntax::highlight(self.lang, &self.lines[i], st, &mut self.scratch);
            self.hl_states[i + 1] = ns;
            self.hl_valid += 1;
        }
        self.hl_states[row.min(self.lines.len())]
    }

    pub fn highlight_row(&mut self, row: usize, out: &mut Vec<Kind>) {
        let st = self.state_at(row);
        syntax::highlight(self.lang, &self.lines[row], st, out);
    }

    pub fn selection(&self) -> Option<(Pos, Pos)> {
        let a = self.anchor?;
        if a == self.cursor { return None; }
        Some(if a < self.cursor { (a, self.cursor) } else { (self.cursor, a) })
    }

    pub fn display_name(&self) -> String {
        match &self.path {
            Some(p) => p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string()),
            None => "[scratch]".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_delete_undo_redo() {
        let mut b = Buffer::from_text("hello\nworld");
        let e = b.insert((0, 5), " big\nnew");
        assert_eq!(e, (1, 3));
        assert_eq!(b.text(), "hello big\nnew\nworld");
        b.break_group();
        b.cursor = (0, 5);
        let removed = b.delete((0, 5), (1, 1));
        assert_eq!(removed, " big\nn");
        assert_eq!(b.text(), "helloew\nworld");
        assert_eq!(b.undo(), Some((0, 5)));
        assert_eq!(b.text(), "hello big\nnew\nworld");
        b.undo();
        assert_eq!(b.text(), "hello\nworld");
        assert!(!b.modified);
        b.redo(); b.redo();
        assert_eq!(b.text(), "helloew\nworld");
        assert!(b.modified);
    }

    #[test]
    fn crlf_roundtrip_and_highlight_states() {
        let mut b = Buffer::from_text("a\r\nb\r\n");
        assert!(b.crlf);
        assert_eq!(b.text(), "a\r\nb\r\n");
        let mut b = Buffer::from_text("/* x\n y */ int z;");
        b.lang = syntax::LANGS.iter().find(|l| l.name == "c").unwrap();
        assert_eq!(b.state_at(1), syntax::ST_BLOCK);
        let mut out = Vec::new();
        b.highlight_row(1, &mut out);
        assert_eq!(out[0], Kind::Comment);
        assert_eq!(out[7], Kind::Type);
    }
}
