mod buffer;
mod config;
mod editor;
mod screen;
mod syntax;
mod theme;
mod ui;
mod util;
#[cfg(test)]
mod tests;

use crossterm::{
    event::{self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture, Event},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{stdout, Write};
use std::path::PathBuf;
use std::time::Duration;

const HELP: &str = "\
sae — SA Editor, a fast customizable terminal code editor

USAGE:  sae [OPTIONS] [FILE[:LINE]]...   (also: sae +LINE FILE)

OPTIONS:
  -h, --help          show this help
  -V, --version       show version
      --init-config   write a documented ~/.config/sae/sae.conf
      --keys          print all commands and key bindings
      --themes        list available color themes

Inside the editor press Ctrl+K for the command palette.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut files: Vec<(PathBuf, Option<usize>)> = Vec::new();
    let mut pending_line: Option<usize> = None;
    for a in &args {
        match a.as_str() {
            "-h" | "--help" => { println!("{HELP}"); return; }
            "-V" | "--version" => { println!("sae {}", env!("CARGO_PKG_VERSION")); return; }
            "--init-config" => {
                let dir = config::config_dir();
                let _ = std::fs::create_dir_all(dir.join("themes"));
                let p = dir.join("sae.conf");
                if p.exists() { eprintln!("{} already exists", p.display()); std::process::exit(1); }
                match std::fs::write(&p, config::DEFAULT_CONFIG) { Ok(_) => println!("wrote {}", p.display()), Err(e) => { eprintln!("{e}"); std::process::exit(1); } }
                return;
            }
            "--keys" => { let (cfg, _) = config::Config::load(); let ed = editor::Editor::new(cfg, 80, 24); println!("{}", ed.help_text()); return; }
            "--themes" => { for t in theme::Theme::builtin() { println!("{}", t.name); } return; }
            s if s.starts_with('+') && s[1..].parse::<usize>().is_ok() => { pending_line = s[1..].parse().ok(); }
            s => {
                let mut path = s.to_string();
                let mut line = pending_line.take();
                if !std::path::Path::new(&path).exists() {
                    if let Some((p, l)) = s.rsplit_once(':') { if let Ok(n) = l.parse::<usize>() { path = p.to_string(); line = Some(n); } }
                }
                files.push((PathBuf::from(path), line));
            }
        }
    }

    let (cfg, warns) = config::Config::load();
    let (w, h) = terminal::size().unwrap_or((80, 24));
    let mut ed = editor::Editor::new(cfg.clone(), w as usize, h as usize);
    for (p, l) in &files { ed.open_path(p, *l); }
    if let Some(w) = warns.first() { ed.err(format!("config: {w}")); }

    // restore the terminal even on panic
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| { restore(); default_hook(info); }));

    if terminal::enable_raw_mode().is_err() { eprintln!("sae: stdin/stdout must be a terminal"); std::process::exit(1); }
    let mut out = stdout();
    let _ = execute!(out, EnterAlternateScreen, EnableBracketedPaste);
    if cfg.mouse { let _ = execute!(out, EnableMouseCapture); }

    let mut sc = screen::Screen::new(w as usize, h as usize);
    let mut dirty = true;
    loop {
        if dirty {
            let cursor = ed.draw(&mut sc);
            if sc.flush(&mut out, cursor).is_err() { break; }
            dirty = false;
        }
        if ed.quit { break; }
        match event::poll(Duration::from_millis(250)) {
            Ok(true) => {
                loop {
                    match event::read() { Ok(Event::Mouse(m)) if matches!(m.kind, event::MouseEventKind::Moved) => {}, Ok(ev) => { ed.handle_event(ev); dirty = true; } Err(_) => break }
                    if ed.quit || !event::poll(Duration::from_millis(0)).unwrap_or(false) { break; }
                }
            }
            Ok(false) => { ed.tick(); if ed.expire_msg() { dirty = true; } if ed.msg.is_some() { dirty = true; } }
            Err(_) => break,
        }
    }
    restore();
}

fn restore() {
    let mut out = stdout();
    let _ = execute!(out, DisableMouseCapture, DisableBracketedPaste, LeaveAlternateScreen, crossterm::cursor::Show);
    let _ = terminal::disable_raw_mode();
    let _ = out.flush();
}
