use crossterm::style::Color;
use std::collections::HashMap;

#[derive(Clone)]
pub struct Theme {
    pub name: String,
    c: HashMap<&'static str, Color>,
}

pub const KEYS: &[&str] = &[
    "bg", "fg", "gutter", "gutter_cur", "cursorline", "selection", "status_bg", "status_fg",
    "tab_active", "tab_inactive", "tab_fg", "sidebar_bg", "overlay_bg", "kw", "ty", "string",
    "comment", "number", "func", "punct", "attr", "bracket", "search", "accent", "error",
    "git_add", "git_mod", "git_del",
];

fn hex(s: &str) -> Option<Color> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 { return None; }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some(Color::Rgb { r: (v >> 16) as u8, g: (v >> 8) as u8, b: v as u8 })
}

macro_rules! theme {
    ($name:expr, [$($k:expr => $v:expr),* $(,)?]) => {{
        let mut t = Theme { name: $name.to_string(), c: HashMap::new() };
        $( t.set($k, $v); )*
        t
    }};
}

impl Theme {
    pub fn set(&mut self, key: &str, value: &str) -> bool {
        match (KEYS.iter().find(|k| **k == key), hex(value)) {
            (Some(k), Some(c)) => { self.c.insert(k, c); true }
            _ => false,
        }
    }
    pub fn get(&self, key: &'static str) -> Color {
        self.c.get(key).copied().unwrap_or(Color::Reset)
    }

    pub fn builtin() -> Vec<Theme> {
        vec![
            theme!("sa-dark", [
                "bg"=>"#14171f","fg"=>"#d6dbe6","gutter"=>"#4b5263","gutter_cur"=>"#9aa5be","cursorline"=>"#1b1f2b",
                "selection"=>"#2f3f63","status_bg"=>"#232838","status_fg"=>"#c3cbe0","tab_active"=>"#14171f","tab_inactive"=>"#1d2130",
                "tab_fg"=>"#8f9ab5","sidebar_bg"=>"#10131a","overlay_bg"=>"#1e2333","kw"=>"#c678dd","ty"=>"#56b6c2","string"=>"#98c379",
                "comment"=>"#5c6678","number"=>"#d19a66","func"=>"#61afef","punct"=>"#8a93a6","attr"=>"#e5c07b","bracket"=>"#3b4a73",
                "search"=>"#6b5a1e","accent"=>"#3ddc97","error"=>"#e06c75","git_add"=>"#98c379","git_mod"=>"#e5c07b","git_del"=>"#e06c75",
            ]),
            theme!("sa-light", [
                "bg"=>"#fafafa","fg"=>"#2a2f3a","gutter"=>"#a0a6b5","gutter_cur"=>"#4a5164","cursorline"=>"#f0f2f7",
                "selection"=>"#c9dcff","status_bg"=>"#e6e9f0","status_fg"=>"#3a4152","tab_active"=>"#fafafa","tab_inactive"=>"#e9ecf2",
                "tab_fg"=>"#5a6275","sidebar_bg"=>"#f1f3f8","overlay_bg"=>"#ffffff","kw"=>"#a626a4","ty"=>"#0b7a8a","string"=>"#3e8a2f",
                "comment"=>"#9aa0ae","number"=>"#b3600b","func"=>"#2a62c9","punct"=>"#6b7285","attr"=>"#b58900","bracket"=>"#cfdcf7",
                "search"=>"#ffe9a3","accent"=>"#0a8f5b","error"=>"#c4352f","git_add"=>"#3e8a2f","git_mod"=>"#b58900","git_del"=>"#c4352f",
            ]),
            theme!("nord", [
                "bg"=>"#2e3440","fg"=>"#d8dee9","gutter"=>"#4c566a","gutter_cur"=>"#d8dee9","cursorline"=>"#343b49",
                "selection"=>"#434c5e","status_bg"=>"#3b4252","status_fg"=>"#e5e9f0","tab_active"=>"#2e3440","tab_inactive"=>"#3b4252",
                "tab_fg"=>"#9aa5b8","sidebar_bg"=>"#2a303b","overlay_bg"=>"#3b4252","kw"=>"#81a1c1","ty"=>"#8fbcbb","string"=>"#a3be8c",
                "comment"=>"#616e88","number"=>"#b48ead","func"=>"#88c0d0","punct"=>"#a0aabb","attr"=>"#ebcb8b","bracket"=>"#4c566a",
                "search"=>"#6b5d3a","accent"=>"#88c0d0","error"=>"#bf616a","git_add"=>"#a3be8c","git_mod"=>"#ebcb8b","git_del"=>"#bf616a",
            ]),
            theme!("monokai", [
                "bg"=>"#272822","fg"=>"#f8f8f2","gutter"=>"#75715e","gutter_cur"=>"#f8f8f2","cursorline"=>"#2f302a",
                "selection"=>"#49483e","status_bg"=>"#3e3d32","status_fg"=>"#f8f8f2","tab_active"=>"#272822","tab_inactive"=>"#34352d",
                "tab_fg"=>"#a8a68f","sidebar_bg"=>"#22231d","overlay_bg"=>"#34352d","kw"=>"#f92672","ty"=>"#66d9ef","string"=>"#e6db74",
                "comment"=>"#75715e","number"=>"#ae81ff","func"=>"#a6e22e","punct"=>"#c0bfae","attr"=>"#fd971f","bracket"=>"#55543f",
                "search"=>"#6e5f1a","accent"=>"#a6e22e","error"=>"#f92672","git_add"=>"#a6e22e","git_mod"=>"#e6db74","git_del"=>"#f92672",
            ]),
            theme!("solarized-dark", [
                "bg"=>"#002b36","fg"=>"#93a1a1","gutter"=>"#586e75","gutter_cur"=>"#93a1a1","cursorline"=>"#073642",
                "selection"=>"#0e4553","status_bg"=>"#073642","status_fg"=>"#93a1a1","tab_active"=>"#002b36","tab_inactive"=>"#073642",
                "tab_fg"=>"#7b9097","sidebar_bg"=>"#00252e","overlay_bg"=>"#073642","kw"=>"#859900","ty"=>"#2aa198","string"=>"#2aa198",
                "comment"=>"#586e75","number"=>"#d33682","func"=>"#268bd2","punct"=>"#7b9097","attr"=>"#b58900","bracket"=>"#1b5563",
                "search"=>"#5c4b00","accent"=>"#b58900","error"=>"#dc322f","git_add"=>"#859900","git_mod"=>"#b58900","git_del"=>"#dc322f",
            ]),
        ]
    }

    /// Load a user theme file: `key = #rrggbb` lines on top of a base theme.
    pub fn from_file_text(name: &str, base: &Theme, text: &str) -> Theme {
        let mut t = base.clone();
        t.name = name.to_string();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("//") || line.starts_with(';') { continue; }
            if let Some((k, v)) = line.split_once('=') {
                t.set(k.trim(), v.trim());
            }
        }
        t
    }
}
