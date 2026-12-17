use crossterm::{
    cursor::{Hide, MoveTo, Show},
    queue,
    style::{Attribute, Color, Print, SetAttribute, SetBackgroundColor, SetForegroundColor},
    terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate},
};
use std::io::Write;
use unicode_width::UnicodeWidthChar;

#[derive(Clone, Copy, PartialEq)]
pub struct Style { pub fg: Color, pub bg: Color, pub bold: bool, pub italic: bool, pub underline: bool }
impl Style {
    pub fn new(fg: Color, bg: Color) -> Style { Style { fg, bg, bold: false, italic: false, underline: false } }
    pub fn bold(mut self) -> Style { self.bold = true; self }
    pub fn italic(mut self) -> Style { self.italic = true; self }
    #[allow(dead_code)]
    pub fn underline(mut self) -> Style { self.underline = true; self }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Cell { pub ch: char, pub w: u8, pub comb: [char; 2], pub st: Style }

pub struct Screen { pub w: usize, pub h: usize, cells: Vec<Cell>, prev: Vec<Cell>, force: bool }

impl Screen {
    pub fn new(w: usize, h: usize) -> Screen {
        let blank = Cell { ch: ' ', w: 1, comb: ['\0'; 2], st: Style::new(Color::Reset, Color::Reset) };
        Screen { w, h, cells: vec![blank; w * h], prev: vec![blank; w * h], force: true }
    }
    pub fn resize(&mut self, w: usize, h: usize) { *self = Screen::new(w, h); }
    pub fn clear(&mut self, st: Style) {
        let c = Cell { ch: ' ', w: 1, comb: ['\0'; 2], st };
        for x in self.cells.iter_mut() { *x = c; }
    }
    pub fn put(&mut self, x: usize, y: usize, ch: char, st: Style) -> usize {
        if y >= self.h || x >= self.w { return 0; }
        let cw = UnicodeWidthChar::width(ch).unwrap_or(1);
        if cw == 0 {
            if x > 0 {
                let c = &mut self.cells[y * self.w + x - 1];
                if c.comb[0] == '\0' { c.comb[0] = ch } else if c.comb[1] == '\0' { c.comb[1] = ch }
            }
            return 0;
        }
        if cw == 2 && x + 1 >= self.w { self.cells[y * self.w + x] = Cell { ch: ' ', w: 1, comb: ['\0'; 2], st }; return 1; }
        self.cells[y * self.w + x] = Cell { ch, w: cw as u8, comb: ['\0'; 2], st };
        if cw == 2 { self.cells[y * self.w + x + 1] = Cell { ch: ' ', w: 0, comb: ['\0'; 2], st }; }
        cw
    }
    /// Draw text clipped to max_w columns; returns columns used.
    pub fn text(&mut self, x: usize, y: usize, s: &str, st: Style, max_w: usize) -> usize {
        let mut used = 0;
        for ch in s.chars() {
            let cw = UnicodeWidthChar::width(ch).unwrap_or(1);
            if used + cw > max_w { break; }
            used += self.put(x + used, y, ch, st);
        }
        used
    }
    pub fn fill(&mut self, x: usize, y: usize, w: usize, st: Style) {
        for i in 0..w { self.put(x + i, y, ' ', st); }
    }
    pub fn text_of_row(&self, y: usize) -> String {
        let mut s = String::new();
        for x in 0..self.w {
            let c = self.cells[y * self.w + x];
            if c.w == 0 { continue; }
            s.push(c.ch);
            for k in c.comb { if k != '\0' { s.push(k); } }
        }
        s.trim_end().to_string()
    }

    pub fn flush<W: Write>(&mut self, out: &mut W, cursor: Option<(usize, usize)>) -> std::io::Result<()> {
        queue!(out, BeginSynchronizedUpdate, Hide)?;
        let mut cur: Option<Style> = None;
        for y in 0..self.h {
            let row = y * self.w;
            let mut first = None; let mut last = 0;
            for x in 0..self.w {
                if self.force || self.cells[row + x] != self.prev[row + x] {
                    if first.is_none() { first = Some(x); }
                    last = x;
                }
            }
            let Some(mut x0) = first else { continue };
            if x0 > 0 && self.cells[row + x0].w == 0 { x0 -= 1; }
            queue!(out, MoveTo(x0 as u16, y as u16))?;
            let mut x = x0;
            while x <= last && x < self.w {
                let c = self.cells[row + x];
                if c.w == 0 { x += 1; continue; }
                if cur != Some(c.st) {
                    queue!(out, SetAttribute(Attribute::Reset), SetForegroundColor(c.st.fg), SetBackgroundColor(c.st.bg))?;
                    if c.st.bold { queue!(out, SetAttribute(Attribute::Bold))?; }
                    if c.st.italic { queue!(out, SetAttribute(Attribute::Italic))?; }
                    if c.st.underline { queue!(out, SetAttribute(Attribute::Underlined))?; }
                    cur = Some(c.st);
                }
                let mut s = String::new();
                s.push(c.ch);
                for k in c.comb { if k != '\0' { s.push(k); } }
                queue!(out, Print(s))?;
                x += c.w.max(1) as usize;
            }
        }
        if let Some((cx, cy)) = cursor { queue!(out, MoveTo(cx as u16, cy as u16), Show)?; }
        queue!(out, SetAttribute(Attribute::Reset), EndSynchronizedUpdate)?;
        out.flush()?;
        self.prev.clone_from(&self.cells);
        self.force = false;
        Ok(())
    }
}
