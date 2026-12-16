use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LineNum { Abs, Rel, Off }

#[derive(Clone)]
pub struct Config {
    pub tab_width: usize,
    pub expand_tab: bool,
    pub line_numbers: LineNum,
    pub wrap: bool,
    pub theme: String,
    pub auto_indent: bool,
    pub auto_pairs: bool,
    pub cursor_line: bool,
    pub indent_guides: bool,
    pub autosave_secs: u64,
    pub scrolloff: usize,
    pub mouse: bool,
    pub trim_trailing: bool,
    pub final_newline: bool,
    pub git_gutter: bool,
    pub sidebar_width: usize,
    pub keys: Vec<(String, String)>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            tab_width: 4, expand_tab: true, line_numbers: LineNum::Abs, wrap: true, theme: "sa-dark".into(),
            auto_indent: true, auto_pairs: true, cursor_line: true, indent_guides: true, autosave_secs: 0,
            scrolloff: 3, mouse: true, trim_trailing: false, final_newline: true, git_gutter: true,
            sidebar_width: 28, keys: Vec::new(),
        }
    }
}

pub fn config_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("SAE_CONFIG_DIR") { return PathBuf::from(d); }
    if let Some(d) = std::env::var_os("XDG_CONFIG_HOME") { return PathBuf::from(d).join("sae"); }
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config").join("sae")
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.to_lowercase().as_str() { "true" | "yes" | "on" | "1" => Some(true), "false" | "no" | "off" | "0" => Some(false), _ => None }
}

impl Config {
    pub fn parse(text: &str) -> (Config, Vec<String>) {
        let mut c = Config::default();
        let mut warns = Vec::new();
        let mut section = String::new();
        for (n, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') { continue; }
            if line.starts_with('[') && line.ends_with(']') { section = line[1..line.len() - 1].trim().to_lowercase(); continue; }
            let Some((k, v)) = line.split_once('=') else { warns.push(format!("line {}: expected key = value", n + 1)); continue };
            let (k, v) = (k.trim().to_lowercase(), v.split(" #").next().unwrap_or("").trim().to_string());
            if section == "keys" { c.keys.push((k, v)); continue; }
            let ok = match k.as_str() {
                "tab_width" => v.parse::<usize>().ok().filter(|x| (1..=16).contains(x)).map(|x| c.tab_width = x).is_some(),
                "expand_tab" => parse_bool(&v).map(|x| c.expand_tab = x).is_some(),
                "line_numbers" => match v.as_str() { "absolute" | "abs" | "on" => { c.line_numbers = LineNum::Abs; true } "relative" | "rel" => { c.line_numbers = LineNum::Rel; true } "off" | "none" => { c.line_numbers = LineNum::Off; true } _ => false },
                "wrap" => parse_bool(&v).map(|x| c.wrap = x).is_some(),
                "theme" => { c.theme = v.clone(); true }
                "auto_indent" => parse_bool(&v).map(|x| c.auto_indent = x).is_some(),
                "auto_pairs" => parse_bool(&v).map(|x| c.auto_pairs = x).is_some(),
                "cursor_line" => parse_bool(&v).map(|x| c.cursor_line = x).is_some(),
                "indent_guides" => parse_bool(&v).map(|x| c.indent_guides = x).is_some(),
                "autosave_secs" => v.parse::<u64>().map(|x| c.autosave_secs = x).is_ok(),
                "scrolloff" => v.parse::<usize>().map(|x| c.scrolloff = x.min(10)).is_ok(),
                "mouse" => parse_bool(&v).map(|x| c.mouse = x).is_some(),
                "trim_trailing_whitespace" => parse_bool(&v).map(|x| c.trim_trailing = x).is_some(),
                "final_newline" => parse_bool(&v).map(|x| c.final_newline = x).is_some(),
                "git_gutter" => parse_bool(&v).map(|x| c.git_gutter = x).is_some(),
                "sidebar_width" => v.parse::<usize>().ok().filter(|x| (12..=80).contains(x)).map(|x| c.sidebar_width = x).is_some(),
                _ => { warns.push(format!("line {}: unknown option '{}'", n + 1, k)); true }
            };
            if !ok { warns.push(format!("line {}: bad value '{}' for {}", n + 1, v, k)); }
        }
        (c, warns)
    }

    pub fn load() -> (Config, Vec<String>) {
        match std::fs::read_to_string(config_dir().join("sae.conf")) {
            Ok(t) => Config::parse(&t),
            Err(_) => (Config::default(), Vec::new()),
        }
    }
}

pub const DEFAULT_CONFIG: &str = "\
# SA Editor configuration  (~/.config/sae/sae.conf)
# Reload inside the editor with the 'reload_config' command (Ctrl+K).

tab_width = 4
expand_tab = true               # false = insert real tab characters
line_numbers = absolute         # absolute | relative | off
wrap = true                     # soft-wrap long lines (great for phones)
theme = sa-dark                 # sa-dark | sa-light | nord | monokai | solarized-dark | <your own>
auto_indent = true
auto_pairs = true               # auto-close () [] {} quotes
cursor_line = true
indent_guides = true
scrolloff = 3
mouse = true                    # tap / drag / scroll
autosave_secs = 0               # 0 = off
trim_trailing_whitespace = false
final_newline = true
git_gutter = true
sidebar_width = 28

# Custom key bindings:  chord = command   (use 'none' to unbind)
# Chords: ctrl-s  alt-up  ctrl-shift-left  f3  shift-tab  ...
# Run 'sae --keys' or the 'help' command to list all commands and defaults.
[keys]
# ctrl-s = save
# alt-j = move_line_down
# ctrl-e = none
";

// ------------------------------------------------------------------ keymap
pub const MOVES: &[(&str, &str)] = &[
    ("left", "left"), ("right", "right"), ("up", "up"), ("down", "down"),
    ("word_left", "ctrl-left"), ("word_right", "ctrl-right"), ("home", "home"), ("end", "end"),
    ("doc_start", "ctrl-home"), ("doc_end", "ctrl-end"), ("page_up", "pageup"), ("page_down", "pagedown"),
];

pub const COMMANDS: &[(&str, &str)] = &[
    ("save", "Save file"), ("save_as", "Save file as…"), ("save_all", "Save all buffers"),
    ("open", "Open file by path"), ("quick_open", "Quick open (fuzzy find file)"), ("new", "New scratch buffer"),
    ("close", "Close buffer"), ("quit", "Quit editor"), ("reload", "Reload file from disk"),
    ("goto_line", "Go to line[:column]"), ("goto_bracket", "Jump to matching bracket"),
    ("next_buffer", "Next buffer"), ("prev_buffer", "Previous buffer"), ("buffers", "Switch buffer"),
    ("toggle_sidebar", "Show/hide file explorer"),
    ("undo", "Undo"), ("redo", "Redo"), ("cut", "Cut"), ("copy", "Copy"), ("paste", "Paste"),
    ("select_all", "Select all"), ("add_next_occurrence", "Multi-cursor: add next occurrence"), ("select_all_occurrences", "Multi-cursor: select all occurrences"), ("add_cursor_above", "Multi-cursor: add cursor above"), ("add_cursor_below", "Multi-cursor: add cursor below"), ("select_line", "Select line"),
    ("duplicate_line_down", "Duplicate line/selection down"), ("duplicate_line_up", "Duplicate line/selection up"),
    ("delete_line", "Delete line"), ("move_line_up", "Move line up"), ("move_line_down", "Move line down"),
    ("toggle_comment", "Toggle line comment"), ("indent", "Indent"), ("dedent", "Dedent"),
    ("complete_word", "Complete word (cycle)"), ("join_lines", "Join with next line"), ("sort_lines", "Sort selected lines"),
    ("upper_case", "UPPERCASE selection"), ("lower_case", "lowercase selection"), ("trim_whitespace", "Trim trailing whitespace"),
    ("insert_line_below", "Insert line below"), ("insert_line_above", "Insert line above"),
    ("delete_word_back", "Delete word left"), ("delete_word_forward", "Delete word right"),
    ("find", "Find (live)"), ("toggle_regex", "Toggle regex search mode"), ("find_next", "Find next"), ("find_prev", "Find previous"),
    ("replace", "Replace all"), ("find_in_files", "Search in project"),
    ("toggle_wrap", "Toggle soft wrap"), ("cycle_line_numbers", "Cycle line numbers (abs/rel/off)"),
    ("theme_picker", "Choose color theme"), ("toggle_guides", "Toggle indent guides"),
    ("command_palette", "Command palette"), ("run_shell", "Run shell command → output buffer"),
    ("git_refresh", "Refresh git gutter"), ("reload_config", "Reload config & themes"), ("help", "Show keybindings"),
];

pub fn default_keys() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = Vec::new();
    for (m, chord) in MOVES { v.push((chord.to_string(), format!("move_{m}"))); v.push((format!("shift-{chord}"), format!("select_{m}"))); }
    for (k, c) in [
        ("ctrl-s","save"),("ctrl-q","quit"),("ctrl-w","close"),("ctrl-o","open"),("ctrl-p","quick_open"),("ctrl-t","new"),
        ("ctrl-k","command_palette"),("f1","command_palette"),("alt-p","command_palette"),
        ("ctrl-f","find"),("f3","find_next"),("shift-f3","find_prev"),("alt-n","find_next"),("alt-shift-n","find_prev"),
        ("ctrl-r","replace"),("ctrl-g","goto_line"),("ctrl-b","toggle_sidebar"),("ctrl-z","undo"),("ctrl-y","redo"),
        ("ctrl-c","copy"),("ctrl-x","cut"),("ctrl-v","paste"),("ctrl-a","select_all"),("ctrl-l","select_line"),
        ("ctrl-d","add_next_occurrence"),("alt-d","duplicate_line_down"),("alt-l","select_all_occurrences"),("ctrl-alt-up","add_cursor_above"),("ctrl-alt-down","add_cursor_below"),("alt-r","toggle_regex"),("alt-shift-down","duplicate_line_down"),("alt-shift-up","duplicate_line_up"),
        ("ctrl-e","delete_line"),("alt-up","move_line_up"),("alt-down","move_line_down"),
        ("ctrl-/","toggle_comment"),("alt-/","toggle_comment"),("tab","tab"),("shift-tab","dedent"),
        ("ctrl-n","complete_word"),("ctrl-]","goto_bracket"),("alt-m","goto_bracket"),("alt-left","prev_buffer"),("alt-right","next_buffer"),
        ("alt-b","buffers"),("alt-j","join_lines"),("alt-enter","insert_line_below"),("alt-shift-enter","insert_line_above"),
        ("backspace","backspace"),("ctrl-h","backspace"),("delete","delete"),("enter","newline"),
        ("alt-backspace","delete_word_back"),("ctrl-backspace","delete_word_back"),("alt-delete","delete_word_forward"),
        ("alt-z","toggle_wrap"),("f5","run_shell"),("alt-g","find_in_files"),("ctrl-shift-f","find_in_files"),("esc","escape"),
    ] { v.push((k.to_string(), c.to_string())); }
    for i in 1..=9 { v.push((format!("alt-{i}"), format!("goto_buffer_{i}"))); }
    v
}

// ------------------------------------------------------------ .editorconfig
#[derive(Default, Debug)]
pub struct Ec { pub tabs: Option<bool>, pub size: Option<usize>, pub trim: Option<bool>, pub final_nl: Option<bool> }

fn expand_braces(p: &str) -> Vec<String> {
    if let Some(s) = p.find('{') {
        if let Some(e) = p[s..].find('}') {
            let e = s + e;
            return p[s + 1..e].split(',').flat_map(|alt| expand_braces(&format!("{}{}{}", &p[..s], alt, &p[e + 1..]))).collect();
        }
    }
    vec![p.to_string()]
}

fn glob(p: &[char], t: &[char]) -> bool {
    match p.first() {
        None => t.is_empty(),
        Some('*') if p.get(1) == Some(&'*') => (0..=t.len()).any(|i| glob(&p[2..], &t[i..])),
        Some('*') => (0..=t.len()).take_while(|&i| i == 0 || t[i - 1] != '/').any(|i| glob(&p[1..], &t[i..])),
        Some('?') => !t.is_empty() && t[0] != '/' && glob(&p[1..], &t[1..]),
        Some(c) => !t.is_empty() && t[0] == *c && glob(&p[1..], &t[1..]),
    }
}

pub fn glob_match(pattern: &str, rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    expand_braces(pattern).iter().any(|p| {
        let target = if p.contains('/') { rel.to_string() } else { name.to_string() };
        let p = p.trim_start_matches('/');
        glob(&p.chars().collect::<Vec<_>>(), &target.chars().collect::<Vec<_>>())
    })
}

pub fn editorconfig_for(path: &Path) -> Ec {
    let abs = if path.is_absolute() { path.to_path_buf() } else { std::env::current_dir().unwrap_or_default().join(path) };
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    let mut dir = abs.parent().map(|p| p.to_path_buf());
    while let Some(d) = dir {
        if let Ok(t) = std::fs::read_to_string(d.join(".editorconfig")) {
            let root = t.lines().any(|l| { let l = l.trim().to_lowercase().replace(' ', ""); l == "root=true" });
            files.push((d.clone(), t));
            if root { break; }
        }
        dir = d.parent().map(|p| p.to_path_buf());
    }
    let mut ec = Ec::default();
    for (d, text) in files.iter().rev() {
        let rel = abs.strip_prefix(d).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        let mut active = false;
        for line in text.lines() {
            let l = line.trim();
            if l.is_empty() || l.starts_with('#') || l.starts_with(';') { continue; }
            if l.starts_with('[') && l.ends_with(']') { active = glob_match(&l[1..l.len() - 1], &rel); continue; }
            if !active { continue; }
            if let Some((k, v)) = l.split_once('=') {
                let (k, v) = (k.trim().to_lowercase(), v.trim().to_lowercase());
                match k.as_str() {
                    "indent_style" => ec.tabs = Some(v == "tab"),
                    "indent_size" | "tab_width" => { if let Ok(n) = v.parse::<usize>() { if (1..=16).contains(&n) { ec.size = Some(n); } } }
                    "trim_trailing_whitespace" => ec.trim = parse_bool(&v),
                    "insert_final_newline" => ec.final_nl = parse_bool(&v),
                    _ => {}
                }
            }
        }
    }
    ec
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_config_and_globs() {
        let (c, w) = Config::parse("tab_width = 2\nwrap = off\nline_numbers = relative\nbogus = 1\n[keys]\nctrl-s = save_all\n");
        assert_eq!(c.tab_width, 2); assert!(!c.wrap); assert_eq!(c.line_numbers, LineNum::Rel);
        assert_eq!(c.keys, vec![("ctrl-s".to_string(), "save_all".to_string())]);
        assert_eq!(w.len(), 1);
        assert!(glob_match("*.{rs,toml}", "src/a.rs"));
        assert!(glob_match("Makefile", "sub/Makefile"));
        assert!(!glob_match("*.py", "a.rs"));
        assert!(glob_match("src/**/*.js", "src/a/b/c.js"));
    }
}
