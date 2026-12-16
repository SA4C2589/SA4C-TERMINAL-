use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Subsequence fuzzy match; higher is better.
pub fn fuzzy(query: &str, text: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    let q: Vec<char> = query.to_lowercase().chars().collect();
    let t: Vec<char> = text.chars().collect();
    let tl: Vec<char> = text.to_lowercase().chars().collect();
    if tl.len() != t.len() {
        return text.to_lowercase().find(&query.to_lowercase()).map(|i| -(i as i32));
    }
    let (mut qi, mut score, mut last) = (0usize, 0i32, None::<usize>);
    for (i, &c) in tl.iter().enumerate() {
        if qi < q.len() && c == q[qi] {
            score += 10;
            match last {
                Some(l) if l + 1 == i => score += 15,
                Some(l) => score -= (i - l - 1).min(10) as i32,
                None => score -= i.min(20) as i32,
            }
            if i == 0 || !t[i - 1].is_alphanumeric() || (t[i - 1].is_lowercase() && t[i].is_uppercase()) {
                score += 8;
            }
            last = Some(i);
            qi += 1;
        }
    }
    if qi == q.len() {
        Some(score - (t.len() as i32) / 8)
    } else {
        None
    }
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for ch in data.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if ch.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if ch.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

pub fn have(cmd: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join(cmd).is_file()))
        .unwrap_or(false)
}

/// Copy to the system clipboard: Termux:API if present, else OSC 52.
pub fn set_system_clipboard(text: &str) {
    if cfg!(test) { return; }
    if have("termux-clipboard-set") {
        if let Ok(mut c) = Command::new("termux-clipboard-set").stdin(Stdio::piped()).spawn() {
            if let Some(mut s) = c.stdin.take() {
                let _ = s.write_all(text.as_bytes());
            }
            let _ = c.wait();
            return;
        }
    }
    let mut out = std::io::stdout();
    let _ = write!(out, "\x1b]52;c;{}\x07", base64(text.as_bytes()));
    let _ = out.flush();
}

pub fn get_system_clipboard() -> Option<String> {
    if have("termux-clipboard-get") {
        let o = Command::new("termux-clipboard-get").output().ok()?;
        return Some(String::from_utf8_lossy(&o.stdout).into_owned());
    }
    None
}

pub fn git_branch(dir: &Path) -> Option<String> {
    let o = Command::new("git")
        .arg("-C").arg(dir)
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .stderr(Stdio::null())
        .output().ok()?;
    if !o.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

/// Per-line git marks: 0 none, 1 added, 2 modified, 3 deleted-after.
pub fn git_marks(path: &Path, nlines: usize) -> Vec<u8> {
    let mut marks = vec![0u8; nlines + 1];
    let dir = match path.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        _ => std::path::PathBuf::from("."),
    };
    let name = match path.file_name() { Some(n) => n.to_owned(), None => return marks };
    let o = match Command::new("git").arg("-C").arg(&dir)
        .args(["diff", "--no-color", "-U0", "--"]).arg(&name)
        .stderr(Stdio::null()).output() {
        Ok(o) if o.status.success() => o,
        _ => return marks,
    };
    for l in String::from_utf8_lossy(&o.stdout).lines() {
        if !l.starts_with("@@") { continue; }
        let parts: Vec<&str> = l.split_whitespace().collect();
        if parts.len() < 3 { continue; }
        let parse = |s: &str| -> (usize, usize) {
            let s = s.trim_start_matches(['+', '-']);
            let mut it = s.split(',');
            let a = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let b = it.next().and_then(|x| x.parse().ok()).unwrap_or(1);
            (a, b)
        };
        let (_oa, ob) = parse(parts[1]);
        let (na, nb) = parse(parts[2]);
        if nb == 0 {
            if nlines > 0 { marks[na.min(nlines - 1)] = 3; }
        } else {
            let kind = if ob == 0 { 1 } else { 2 };
            for ln in na..na + nb {
                if ln >= 1 && ln - 1 < nlines { marks[ln - 1] = kind; }
            }
        }
    }
    marks
}
