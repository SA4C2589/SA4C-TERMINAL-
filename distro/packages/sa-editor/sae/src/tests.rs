use crate::config::Config;
use crate::editor::{norm_chord, Editor};
use crate::screen::Screen;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

fn key(chord: &str) -> KeyEvent {
    let c = norm_chord(chord);
    let mut mods = KeyModifiers::NONE;
    let mut rest = c.as_str();
    loop {
        if let Some(r) = rest.strip_prefix("ctrl-") { mods |= KeyModifiers::CONTROL; rest = r; }
        else if let Some(r) = rest.strip_prefix("alt-") { mods |= KeyModifiers::ALT; rest = r; }
        else if let Some(r) = rest.strip_prefix("shift-") { mods |= KeyModifiers::SHIFT; rest = r; }
        else { break; }
    }
    let code = match rest {
        "enter" => KeyCode::Enter, "tab" if mods.contains(KeyModifiers::SHIFT) => KeyCode::BackTab, "tab" => KeyCode::Tab,
        "backspace" => KeyCode::Backspace, "delete" => KeyCode::Delete, "esc" => KeyCode::Esc,
        "left" => KeyCode::Left, "right" => KeyCode::Right, "up" => KeyCode::Up, "down" => KeyCode::Down,
        "home" => KeyCode::Home, "end" => KeyCode::End, "pageup" => KeyCode::PageUp, "pagedown" => KeyCode::PageDown,
        "space" => KeyCode::Char(' '),
        s if s.starts_with('f') && s.len() > 1 && s[1..].parse::<u8>().is_ok() => KeyCode::F(s[1..].parse().unwrap()),
        s => KeyCode::Char(s.chars().next().unwrap()),
    };
    KeyEvent::new(code, mods)
}

struct T { ed: Editor, sc: Screen }
impl T {
    fn new(w: usize, h: usize) -> T {
        let mut cfg = Config::default();
        cfg.git_gutter = false;
        T { ed: Editor::new(cfg, w, h), sc: Screen::new(w, h) }
    }
    fn press(&mut self, chord: &str) { self.ed.handle_event(Event::Key(key(chord))); }
    fn type_str(&mut self, s: &str) {
        for ch in s.chars() {
            if ch == '\n' { self.press("enter"); }
            else { self.ed.handle_event(Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE))); }
        }
    }
    fn text(&self) -> String { self.ed.bi().text() }
    fn screen(&mut self) -> Vec<String> {
        self.ed.draw(&mut self.sc);
        (0..self.sc.h).map(|y| self.sc.text_of_row(y)).collect()
    }
}

#[test]
fn typing_autopairs_and_indent() {
    let mut t = T::new(60, 15);
    t.type_str("fn main() {");
    assert_eq!(t.text(), "fn main() {}");
    t.press("enter");
    assert_eq!(t.text(), "fn main() {\n    \n}");
    t.type_str("let s = \"hi\";");
    assert_eq!(t.text(), "fn main() {\n    let s = \"hi\";\n}");
    assert_eq!(t.ed.bi().cursor, (1, 17));
}

#[test]
fn undo_redo_groups() {
    let mut t = T::new(60, 15);
    t.type_str("hello world");
    t.press("ctrl-z");
    assert_eq!(t.text(), "hello");
    t.press("ctrl-z");
    assert_eq!(t.text(), "");
    t.press("ctrl-y");
    assert_eq!(t.text(), "hello");
}

#[test]
fn line_numbers_and_highlighting_render() {
    let dir = std::env::temp_dir().join("sae_t1"); let _ = std::fs::create_dir_all(&dir);
    let p = dir.join("a.rs");
    std::fs::write(&p, "// hi\nfn main() {\n    let x = 5;\n}\n").unwrap();
    let mut t = T::new(60, 12);
    t.ed.open_path(&p, None);
    let s = t.screen();
    assert!(s[0].contains("a.rs"), "tab bar: {:?}", s[0]);
    assert!(s[1].trim_start().starts_with("1 // hi"), "row1: {:?}", s[1]);
    assert!(s[2].trim_start().starts_with("2 fn main"), "row2: {:?}", s[2]);
    assert!(s[3].trim_start().starts_with("3"), "row3: {:?}", s[3]);
    assert!(s[10].contains("Ln 1, Col 1"), "status: {:?}", s[10]);
    assert!(s[10].contains("rust"));
}

#[test]
fn find_replace_and_find_next() {
    let mut t = T::new(60, 12);
    t.type_str("foo bar foo\nbaz foo");
    t.press("ctrl-home");
    t.press("ctrl-f"); t.type_str("foo"); t.press("enter");
    assert_eq!(t.ed.bi().selection(), Some(((0, 0), (0, 3))));
    t.press("f3");
    assert_eq!(t.ed.bi().selection(), Some(((0, 8), (0, 11))));
    t.press("f3"); t.press("f3");
    assert_eq!(t.ed.bi().selection(), Some(((0, 0), (0, 3))), "wraps");
    t.press("ctrl-r"); t.type_str("foo"); t.press("enter"); t.type_str("QUX"); t.press("enter");
    assert_eq!(t.text(), "QUX bar QUX\nbaz QUX");
    t.press("ctrl-z");
    assert_eq!(t.text(), "foo bar foo\nbaz foo");
}

#[test]
fn comments_and_line_ops() {
    let dir = std::env::temp_dir().join("sae_t2"); let _ = std::fs::create_dir_all(&dir);
    let p = dir.join("x.py");
    std::fs::write(&p, "a = 1\nb = 2\nc = 3\n").unwrap();
    let mut t = T::new(60, 12);
    t.ed.open_path(&p, None);
    t.press("shift-down"); t.press("shift-down"); t.press("ctrl-/");
    assert_eq!(t.text(), "# a = 1\n# b = 2\nc = 3\n");
    t.press("ctrl-/");
    assert_eq!(t.text(), "a = 1\nb = 2\nc = 3\n");
    t.press("esc"); t.press("ctrl-home");
    t.press("alt-down");
    assert_eq!(t.text(), "b = 2\na = 1\nc = 3\n");
    t.press("alt-up");
    assert_eq!(t.text(), "a = 1\nb = 2\nc = 3\n");
    t.press("alt-d");
    assert_eq!(t.text(), "a = 1\na = 1\nb = 2\nc = 3\n");
    assert_eq!(t.ed.bi().cursor.0, 1);
    t.press("ctrl-e");
    assert_eq!(t.text(), "a = 1\nb = 2\nc = 3\n");
}

#[test]
fn save_adds_final_newline_and_clears_modified() {
    let dir = std::env::temp_dir().join("sae_t3"); let _ = std::fs::create_dir_all(&dir);
    let p = dir.join("n.txt"); let _ = std::fs::remove_file(&p);
    let mut t = T::new(60, 12);
    t.ed.open_path(&p, None);
    t.type_str("hello");
    assert!(t.ed.bi().modified);
    t.press("ctrl-s");
    assert!(!t.ed.bi().modified);
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "hello\n");
    t.type_str("!");
    t.press("ctrl-z");
    assert!(!t.ed.bi().modified);
}

#[test]
fn soft_wrap_and_bangla_text() {
    let mut t = T::new(24, 10);
    t.type_str("abcdefghijklmnopqrstuvwxyz0123456789");
    let s = t.screen();
    assert!(s[1].contains("abcdefghij"), "{:?}", s[1]);
    assert!(s[2].trim().len() > 0 && !s[2].contains("a"), "wrapped continuation: {:?}", s[2]);
    t.press("ctrl-a"); t.press("delete");
    t.type_str("আমি বাংলায় লিখি");
    assert_eq!(t.text(), "আমি বাংলায় লিখি");
    t.press("home");
    assert_eq!(t.ed.bi().cursor, (0, 0));
    t.press("ctrl-right");
    assert_eq!(t.ed.bi().cursor.1, 4);
}

#[test]
fn palette_runs_commands_and_quick_help() {
    let mut t = T::new(70, 20);
    t.press("ctrl-k");
    t.type_str("wrap");
    let s = t.screen();
    assert!(s.iter().any(|r| r.contains("Toggle soft wrap")), "{:?}", s);
    assert!(t.ed.cfg.wrap);
    t.press("enter");
    assert!(!t.ed.cfg.wrap);
    t.press("ctrl-k"); t.type_str("keybind");
    t.press("enter");
    assert!(t.text().contains("SA Editor — keybindings"));
}

#[test]
fn multiline_select_indent_dedent_and_clipboard() {
    let mut t = T::new(60, 12);
    t.type_str("a\nb\nc");
    t.press("ctrl-a"); t.press("tab");
    assert_eq!(t.text(), "    a\n    b\n    c");
    t.press("shift-tab");
    assert_eq!(t.text(), "a\nb\nc");
    t.press("ctrl-home"); t.press("ctrl-c");
    t.press("ctrl-end"); t.press("ctrl-v");
    assert_eq!(t.text(), "a\nb\na\nc");
}

#[test]
fn complete_word_and_brackets() {
    let mut t = T::new(60, 12);
    t.type_str("let counter_value = 1;\nlet cou");
    t.press("ctrl-n");
    assert!(t.text().ends_with("let counter_value"), "{:?}", t.text());
    t.press("ctrl-home");
    t.type_str("()");
    assert_eq!(t.ed.bracket_match().map(|m| m.1.0), Some(0));
}

#[test]
fn custom_keymap_from_config() {
    let (cfg, w) = Config::parse("[keys]\nctrl-s = quit\nctrl-e = none\n");
    assert!(w.is_empty());
    let mut ed = Editor::new(cfg, 60, 12);
    assert_eq!(ed.keymap.get("ctrl-s").map(|s| s.as_str()), Some("quit"));
    assert!(ed.keymap.get("ctrl-e").is_none());
    ed.handle_event(Event::Key(key("ctrl-s")));
    assert!(ed.quit);
}

#[test]
fn regex_find_replace_with_captures() {
    let mut t = T::new(70, 12);
    t.type_str("foo123 bar45 baz");
    t.press("ctrl-home");
    t.press("ctrl-r"); t.press("alt-r");
    assert!(t.ed.find_regex);
    t.type_str("([a-z]+)(\\d+)"); t.press("enter");
    t.type_str("$2-$1"); t.press("enter");
    assert_eq!(t.text(), "123-foo 45-bar baz");
    t.press("ctrl-z");
    assert_eq!(t.text(), "foo123 bar45 baz");
    // invalid regex must not panic or change the text
    t.press("ctrl-r"); t.type_str("("); t.press("enter"); t.type_str("x"); t.press("enter");
    assert_eq!(t.text(), "foo123 bar45 baz");
    // regex live find selects the first match
    t.press("esc"); t.press("ctrl-home");
    t.press("ctrl-f"); t.type_str("\\d+");
    t.press("enter");
    assert_eq!(t.ed.bi().selection(), Some(((0, 3), (0, 6))));
}

#[test]
fn multi_cursor_occurrences_typing_and_undo() {
    let mut t = T::new(70, 12);
    t.type_str("foo bar foo baz foo");
    t.press("ctrl-home");
    t.press("ctrl-d");                       // selects the word under cursor
    t.press("ctrl-d"); t.press("ctrl-d");    // adds 2 more
    assert_eq!(t.ed.bi().extra.len(), 2);
    t.type_str("X");
    assert_eq!(t.text(), "X bar X baz X");
    t.press("backspace");
    assert_eq!(t.text(), " bar  baz ");
    t.type_str("Q");
    assert_eq!(t.text(), "Q bar Q baz Q");
    t.press("ctrl-z"); t.press("ctrl-z");
    assert_eq!(t.text(), "X bar X baz X");
    t.press("ctrl-z");
    assert_eq!(t.text(), "foo bar foo baz foo");
    assert!(t.ed.bi().extra.is_empty());
}

#[test]
fn multi_cursor_vertical_newline_move_and_select_all() {
    let mut t = T::new(70, 12);
    t.type_str("ab\ncd\nef");
    t.press("ctrl-home");
    t.press("ctrl-alt-down"); t.press("ctrl-alt-down");
    assert_eq!(t.ed.all_sels().len(), 3);
    t.type_str("-");
    assert_eq!(t.text(), "-ab\n-cd\n-ef");
    t.press("end"); t.type_str(";");
    assert_eq!(t.text(), "-ab;\n-cd;\n-ef;");
    t.press("enter"); t.type_str("z");
    assert_eq!(t.text(), "-ab;\nz\n-cd;\nz\n-ef;\nz");
    t.press("esc");
    assert!(t.ed.bi().extra.is_empty());
    t.press("ctrl-a"); t.press("delete");
    t.type_str("a-a-a");
    t.press("ctrl-home"); t.press("ctrl-d"); t.press("esc");
    t.press("ctrl-home"); t.press("alt-l");
    assert_eq!(t.ed.all_sels().len(), 3);
    t.type_str("B");
    assert_eq!(t.text(), "B-B-B");
}

#[test]
fn multi_cursor_renders_and_copy_paste() {
    let mut t = T::new(70, 12);
    t.type_str("ab ab ab");
    t.press("ctrl-home"); t.press("alt-l");
    let s = t.screen();
    assert!(s[10].contains("cursors"), "status: {:?}", s[10]);
    t.press("ctrl-c");
    assert_eq!(t.ed.clip, "ab\nab\nab");
    t.press("esc"); t.press("end"); t.press("enter");
    t.press("ctrl-v");
    assert_eq!(t.text(), "ab ab ab\nab\nab\nab");
}
