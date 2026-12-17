#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Normal, Keyword, Type, Str, Comment, Number, Func, Punct, Attr }

pub struct Lang {
    pub name: &'static str,
    pub exts: &'static [&'static str],
    pub files: &'static [&'static str],
    pub line_comment: Option<&'static str>,
    pub block: Option<(&'static str, &'static str)>,
    pub keywords: &'static [&'static str],
    pub types: &'static [&'static str],
    pub quotes: &'static [char],
    pub triple: bool,
    pub tabs: bool,
    pub camel_types: bool,
}

const PLAIN: Lang = Lang { name: "plain", exts: &[], files: &[], line_comment: None, block: None, keywords: &[], types: &[], quotes: &[], triple: false, tabs: false, camel_types: false };

const C_LIKE_KW: &[&str] = &["if","else","for","while","do","switch","case","default","break","continue","return","goto","typedef","struct","union","enum","sizeof","static","extern","const","volatile","inline","register","namespace","using","class","public","private","protected","virtual","override","template","typename","new","delete","try","catch","throw","this","operator","friend","constexpr","nullptr","true","false","auto","final","explicit","noexcept"];
const C_TYPES: &[&str] = &["int","char","float","double","void","long","short","unsigned","signed","bool","size_t","uint8_t","uint16_t","uint32_t","uint64_t","int8_t","int16_t","int32_t","int64_t","string","vector","map","set","wchar_t"];

pub static LANGS: &[Lang] = &[
    Lang { name: "rust", exts: &["rs"], files: &[], line_comment: Some("//"), block: Some(("/*","*/")),
        keywords: &["as","async","await","break","const","continue","crate","dyn","else","enum","extern","false","fn","for","if","impl","in","let","loop","match","mod","move","mut","pub","ref","return","self","Self","static","struct","super","trait","true","type","unsafe","use","where","while","yield"],
        types: &["i8","i16","i32","i64","i128","isize","u8","u16","u32","u64","u128","usize","f32","f64","bool","char","str","String","Vec","Option","Result","Box","Rc","Arc","HashMap","HashSet","Some","None","Ok","Err"],
        quotes: &['"'], triple: false, tabs: false, camel_types: true },
    Lang { name: "python", exts: &["py","pyw","pyi"], files: &[], line_comment: Some("#"), block: None,
        keywords: &["and","as","assert","async","await","break","class","continue","def","del","elif","else","except","finally","for","from","global","if","import","in","is","lambda","nonlocal","not","or","pass","raise","return","try","while","with","yield","None","True","False","self","cls","match","case"],
        types: &["int","str","float","bool","list","dict","set","tuple","bytes","object","type","Exception","print","len","range"],
        quotes: &['"','\''], triple: true, tabs: false, camel_types: true },
    Lang { name: "javascript", exts: &["js","jsx","mjs","cjs"], files: &[], line_comment: Some("//"), block: Some(("/*","*/")),
        keywords: &["async","await","break","case","catch","class","const","continue","debugger","default","delete","do","else","export","extends","finally","for","function","if","import","in","instanceof","let","new","of","return","static","super","switch","this","throw","try","typeof","var","void","while","with","yield","true","false","null","undefined","from","get","set"],
        types: &["Array","Object","String","Number","Boolean","Promise","Map","Set","Date","Error","JSON","Math","console","window","document"],
        quotes: &['"','\'','`'], triple: false, tabs: false, camel_types: true },
    Lang { name: "typescript", exts: &["ts","tsx"], files: &[], line_comment: Some("//"), block: Some(("/*","*/")),
        keywords: &["abstract","as","async","await","break","case","catch","class","const","continue","declare","default","delete","do","else","enum","export","extends","finally","for","function","if","implements","import","in","instanceof","interface","let","namespace","new","of","private","protected","public","readonly","return","static","super","switch","this","throw","try","type","typeof","var","void","while","yield","true","false","null","undefined","from","keyof","infer"],
        types: &["string","number","boolean","any","unknown","never","void","object","Array","Record","Partial","Promise","Map","Set","Date","Error"],
        quotes: &['"','\'','`'], triple: false, tabs: false, camel_types: true },
    Lang { name: "c", exts: &["c","h"], files: &[], line_comment: Some("//"), block: Some(("/*","*/")), keywords: C_LIKE_KW, types: C_TYPES, quotes: &['"','\''], triple: false, tabs: false, camel_types: false },
    Lang { name: "cpp", exts: &["cpp","cc","cxx","hpp","hh","hxx","ino"], files: &[], line_comment: Some("//"), block: Some(("/*","*/")), keywords: C_LIKE_KW, types: C_TYPES, quotes: &['"','\''], triple: false, tabs: false, camel_types: true },
    Lang { name: "java", exts: &["java"], files: &[], line_comment: Some("//"), block: Some(("/*","*/")),
        keywords: &["abstract","assert","break","case","catch","class","continue","default","do","else","enum","extends","final","finally","for","if","implements","import","instanceof","interface","native","new","package","private","protected","public","return","static","super","switch","synchronized","this","throw","throws","try","void","volatile","while","true","false","null","var","record"],
        types: &["int","long","short","byte","char","float","double","boolean","String","Object","List","Map","Set","Integer","Long"],
        quotes: &['"','\''], triple: false, tabs: false, camel_types: true },
    Lang { name: "kotlin", exts: &["kt","kts"], files: &[], line_comment: Some("//"), block: Some(("/*","*/")),
        keywords: &["as","break","class","continue","do","else","false","for","fun","if","in","interface","is","null","object","override","package","return","super","this","throw","true","try","typealias","val","var","when","while","import","private","public","protected","internal","data","sealed","open","abstract","suspend","companion","init","by","lateinit","const","inline","enum","annotation","where"],
        types: &["Int","Long","Short","Byte","Char","Float","Double","Boolean","String","Unit","Any","Nothing","List","Map","Set","Array"],
        quotes: &['"','\''], triple: true, tabs: false, camel_types: true },
    Lang { name: "go", exts: &["go"], files: &[], line_comment: Some("//"), block: Some(("/*","*/")),
        keywords: &["break","case","chan","const","continue","default","defer","else","fallthrough","for","func","go","goto","if","import","interface","map","package","range","return","select","struct","switch","type","var","true","false","nil","iota"],
        types: &["int","int8","int16","int32","int64","uint","uint8","uint16","uint32","uint64","float32","float64","string","bool","byte","rune","error","any"],
        quotes: &['"','\'','`'], triple: false, tabs: true, camel_types: false },
    Lang { name: "shell", exts: &["sh","bash","zsh","ksh"], files: &[".bashrc",".zshrc",".profile",".bash_profile"], line_comment: Some("#"), block: None,
        keywords: &["if","then","else","elif","fi","for","while","until","do","done","case","esac","in","function","return","exit","local","export","readonly","declare","set","unset","source","alias","echo","cd","shift","trap","eval","exec"],
        types: &[], quotes: &['"','\''], triple: false, tabs: false, camel_types: false },
    Lang { name: "make", exts: &["mk"], files: &["Makefile","makefile","GNUmakefile"], line_comment: Some("#"), block: None,
        keywords: &["ifeq","ifneq","ifdef","ifndef","else","endif","include","define","endef","export"], types: &[], quotes: &['"','\''], triple: false, tabs: true, camel_types: false },
    Lang { name: "json", exts: &["json","jsonc","json5"], files: &[], line_comment: None, block: None,
        keywords: &["true","false","null"], types: &[], quotes: &['"'], triple: false, tabs: false, camel_types: false },
    Lang { name: "toml", exts: &["toml"], files: &["Cargo.lock"], line_comment: Some("#"), block: None,
        keywords: &["true","false"], types: &[], quotes: &['"','\''], triple: true, tabs: false, camel_types: false },
    Lang { name: "yaml", exts: &["yml","yaml"], files: &[], line_comment: Some("#"), block: None,
        keywords: &["true","false","null","yes","no"], types: &[], quotes: &['"','\''], triple: false, tabs: false, camel_types: false },
    Lang { name: "markdown", exts: &["md","markdown"], files: &[], line_comment: None, block: None,
        keywords: &[], types: &[], quotes: &[], triple: false, tabs: false, camel_types: false },
    Lang { name: "html", exts: &["html","htm","xml","svg","xhtml","vue"], files: &[], line_comment: None, block: Some(("<!--","-->")),
        keywords: &[], types: &[], quotes: &['"','\''], triple: false, tabs: false, camel_types: false },
    Lang { name: "css", exts: &["css","scss","less"], files: &[], line_comment: None, block: Some(("/*","*/")),
        keywords: &["important","inherit","none","auto","block","flex","grid","absolute","relative","fixed"], types: &[], quotes: &['"','\''], triple: false, tabs: false, camel_types: false },
    Lang { name: "sql", exts: &["sql"], files: &[], line_comment: Some("--"), block: Some(("/*","*/")),
        keywords: &["select","from","where","insert","into","values","update","set","delete","create","table","drop","alter","join","left","right","inner","outer","on","group","by","order","having","limit","as","and","or","not","null","primary","key","foreign","references","index","union","distinct","SELECT","FROM","WHERE","INSERT","INTO","VALUES","UPDATE","SET","DELETE","CREATE","TABLE","DROP","ALTER","JOIN","LEFT","RIGHT","INNER","OUTER","ON","GROUP","BY","ORDER","HAVING","LIMIT","AS","AND","OR","NOT","NULL","PRIMARY","KEY","FOREIGN","REFERENCES","INDEX","UNION","DISTINCT"],
        types: &["int","integer","text","varchar","boolean","date","timestamp","real","blob"], quotes: &['"','\''], triple: false, tabs: false, camel_types: false },
];

pub fn plain() -> &'static Lang { &PLAIN_STATIC }
static PLAIN_STATIC: Lang = PLAIN;

pub fn detect(path: Option<&std::path::Path>) -> &'static Lang {
    let p = match path { Some(p) => p, None => return plain() };
    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    for l in LANGS {
        if l.files.contains(&name) || (!ext.is_empty() && l.exts.contains(&ext.as_str())) {
            return l;
        }
    }
    plain()
}

// Line-start states
pub const ST_NORMAL: u8 = 0;
pub const ST_BLOCK: u8 = 1;
pub const ST_TRIPLE_DQ: u8 = 2;
pub const ST_TRIPLE_SQ: u8 = 3;
pub const ST_BACKTICK: u8 = 4;
pub const ST_FENCE: u8 = 5;

fn starts(line: &[char], i: usize, pat: &str) -> bool {
    let mut k = i;
    for c in pat.chars() {
        if k >= line.len() || line[k] != c { return false; }
        k += 1;
    }
    true
}
fn find(line: &[char], from: usize, pat: &str) -> Option<usize> {
    let n = pat.chars().count();
    if n == 0 || line.len() < n { return None; }
    (from..=line.len() - n).find(|&i| starts(line, i, pat))
}
fn mark(out: &mut [Kind], a: usize, b: usize, k: Kind) {
    let end = b.min(out.len());
    for x in out.iter_mut().take(end).skip(a) { *x = k; }
}
fn is_ident_start(c: char) -> bool { c.is_alphabetic() || c == '_' || c == '$' }
fn is_ident(c: char) -> bool { c.is_alphanumeric() || c == '_' || c == '$' }

/// Highlight one line. Returns the state at the start of the next line.
pub fn highlight(lang: &Lang, line: &[char], mut state: u8, out: &mut Vec<Kind>) -> u8 {
    out.clear();
    out.resize(line.len(), Kind::Normal);
    let n = line.len();
    let mut i = 0usize;

    if lang.name == "markdown" { return highlight_md(line, state, out); }
    if lang.name == "plain" { return ST_NORMAL; }

    // continuing multi-line constructs
    match state {
        ST_BLOCK => {
            let end = lang.block.map(|b| b.1).unwrap_or("*/");
            match find(line, 0, end) {
                Some(p) => { let e = p + end.chars().count(); mark(out, 0, e, Kind::Comment); i = e; state = ST_NORMAL; }
                None => { mark(out, 0, n, Kind::Comment); return ST_BLOCK; }
            }
        }
        ST_TRIPLE_DQ | ST_TRIPLE_SQ => {
            let q = if state == ST_TRIPLE_DQ { "\"\"\"" } else { "'''" };
            match find(line, 0, q) {
                Some(p) => { mark(out, 0, p + 3, Kind::Str); i = p + 3; state = ST_NORMAL; }
                None => { mark(out, 0, n, Kind::Str); return state; }
            }
        }
        ST_BACKTICK => {
            let mut k = 0; let mut closed = None;
            while k < n { if line[k] == '\\' { k += 2; continue; } if line[k] == '`' { closed = Some(k); break; } k += 1; }
            match closed {
                Some(p) => { mark(out, 0, p + 1, Kind::Str); i = p + 1; state = ST_NORMAL; }
                None => { mark(out, 0, n, Kind::Str); return ST_BACKTICK; }
            }
        }
        _ => {}
    }
    let _ = state;

    // key detection for data languages
    if matches!(lang.name, "yaml" | "toml") {
        let mut k = 0; while k < n && line[k].is_whitespace() { k += 1; }
        if k < n && line[k] == '[' && lang.name == "toml" {
            if !line.iter().skip(k).collect::<String>().trim_end().is_empty() {
                mark(out, k, n, Kind::Keyword);
                return ST_NORMAL;
            }
        }
        let start = if k < n && line[k] == '-' && k + 1 < n && line[k + 1] == ' ' { k + 2 } else { k };
        let mut e = start;
        while e < n && (is_ident(line[e]) || line[e] == '.' || line[e] == '-' || line[e] == '"') { e += 1; }
        let mut t = e; while t < n && line[t] == ' ' { t += 1; }
        if e > start && t < n && (line[t] == ':' || (lang.name == "toml" && line[t] == '=')) {
            mark(out, start, e, Kind::Type);
        }
    }

    while i < n {
        let c = line[i];
        if let Some(lc) = lang.line_comment {
            if starts(line, i, lc) && !(lang.name == "shell" && i > 0 && (line[i - 1] == '$' || line[i - 1] == '\\')) {
                mark(out, i, n, Kind::Comment);
                return ST_NORMAL;
            }
        }
        if let Some((bs, be)) = lang.block {
            if starts(line, i, bs) {
                let from = i + bs.chars().count();
                match find(line, from, be) {
                    Some(p) => { let e = p + be.chars().count(); mark(out, i, e, Kind::Comment); i = e; continue; }
                    None => { mark(out, i, n, Kind::Comment); return ST_BLOCK; }
                }
            }
        }
        if lang.triple && (starts(line, i, "\"\"\"") || starts(line, i, "'''")) {
            let (q, st) = if c == '"' { ("\"\"\"", ST_TRIPLE_DQ) } else { ("'''", ST_TRIPLE_SQ) };
            match find(line, i + 3, q) {
                Some(p) => { mark(out, i, p + 3, Kind::Str); i = p + 3; continue; }
                None => { mark(out, i, n, Kind::Str); return st; }
            }
        }
        // Rust char literals / lifetimes
        if lang.name == "rust" && c == '\'' {
            if i + 2 < n && line[i + 1] != '\\' && line[i + 2] == '\'' { mark(out, i, i + 3, Kind::Str); i += 3; continue; }
            if i + 1 < n && line[i + 1] == '\\' {
                let mut k = i + 2; while k < n && line[k] != '\'' { k += 1; }
                let e = (k + 1).min(n); mark(out, i, e, Kind::Str); i = e; continue;
            }
            let mut k = i + 1; while k < n && is_ident(line[k]) { k += 1; }
            mark(out, i, k, Kind::Type); i = k.max(i + 1); continue;
        }
        if lang.quotes.contains(&c) {
            let mut k = i + 1; let mut closed = false;
            while k < n {
                if line[k] == '\\' && !(lang.name == "shell" && c == '\'') { k += 2; continue; }
                if line[k] == c { closed = true; break; }
                k += 1;
            }
            if c == '`' && !closed { mark(out, i, n, Kind::Str); return ST_BACKTICK; }
            let e = if closed { k + 1 } else { n };
            let e = e.min(n);
            mark(out, i, e, Kind::Str);
            if matches!(lang.name, "json") {
                let mut t = e; while t < n && line[t] == ' ' { t += 1; }
                if t < n && line[t] == ':' { mark(out, i, e, Kind::Type); }
            }
            i = e; continue;
        }
        if c.is_ascii_digit() && (i == 0 || !is_ident(line[i - 1])) {
            let mut k = i; while k < n && (line[k].is_alphanumeric() || line[k] == '.' || line[k] == '_') { k += 1; }
            mark(out, i, k, Kind::Number); i = k; continue;
        }
        if lang.name == "css" && c == '#' && i + 1 < n && line[i + 1].is_ascii_hexdigit() {
            let mut k = i + 1; while k < n && line[k].is_ascii_hexdigit() { k += 1; }
            mark(out, i, k, Kind::Number); i = k; continue;
        }
        if (lang.name == "rust" && c == '#' && i + 1 < n && (line[i + 1] == '[' || line[i + 1] == '!'))
            || (lang.name == "python" && c == '@' && i + 1 < n && is_ident_start(line[i + 1]))
            || (lang.name == "kotlin" && c == '@') || (lang.name == "java" && c == '@')
            || (lang.name == "shell" && c == '$' && i + 1 < n && (is_ident_start(line[i + 1]) || line[i + 1] == '{'))
            || (lang.name == "css" && c == '@') {
            let mut k = i + 1;
            if lang.name == "rust" { while k < n && line[k] != ']' { k += 1; } k = (k + 1).min(n); }
            else if line[k.min(n - 1)] == '{' { while k < n && line[k] != '}' { k += 1; } k = (k + 1).min(n); }
            else { while k < n && (is_ident(line[k]) || line[k] == '.') { k += 1; } }
            mark(out, i, k, if lang.name == "css" { Kind::Keyword } else { Kind::Attr }); i = k.max(i + 1); continue;
        }
        if lang.name == "html" && c == '<' {
            let mut k = i + 1; if k < n && (line[k] == '/' || line[k] == '!') { k += 1; }
            mark(out, i, k, Kind::Punct);
            let s = k; while k < n && (is_ident(line[k]) || line[k] == '-' || line[k] == ':') { k += 1; }
            mark(out, s, k, Kind::Keyword);
            // attributes until '>'
            while k < n && line[k] != '>' {
                if is_ident_start(line[k]) {
                    let s = k; while k < n && (is_ident(line[k]) || line[k] == '-' || line[k] == ':') { k += 1; }
                    mark(out, s, k, Kind::Type);
                } else if line[k] == '"' || line[k] == '\'' {
                    let q = line[k]; let s = k; k += 1; while k < n && line[k] != q { k += 1; }
                    k = (k + 1).min(n); mark(out, s, k, Kind::Str);
                } else { k += 1; }
            }
            if k < n { mark(out, k, k + 1, Kind::Punct); k += 1; }
            i = k; continue;
        }
        if is_ident_start(c) {
            let mut k = i; while k < n && is_ident(line[k]) { k += 1; }
            let word: String = line[i..k].iter().collect();
            let kind = if lang.keywords.contains(&word.as_str()) { Kind::Keyword }
                else if lang.types.contains(&word.as_str()) { Kind::Type }
                else if lang.name == "rust" && k < n && line[k] == '!' { Kind::Func }
                else {
                    let mut t = k; while t < n && line[t] == ' ' { t += 1; }
                    if t < n && line[t] == '(' && lang.name != "shell" { Kind::Func }
                    else if lang.camel_types && c.is_uppercase() && word.chars().any(|x| x.is_lowercase()) { Kind::Type }
                    else { Kind::Normal }
                };
            mark(out, i, k, kind); i = k; continue;
        }
        if "{}[]()<>=+-*/%&|^!~?:;,.".contains(c) { out[i] = Kind::Punct; }
        i += 1;
    }
    ST_NORMAL
}

fn highlight_md(line: &[char], state: u8, out: &mut Vec<Kind>) -> u8 {
    let n = line.len();
    let t: String = line.iter().collect();
    let tt = t.trim_start();
    if tt.starts_with("```") || tt.starts_with("~~~") {
        mark(out, 0, n, Kind::Comment);
        return if state == ST_FENCE { ST_NORMAL } else { ST_FENCE };
    }
    if state == ST_FENCE { mark(out, 0, n, Kind::Str); return ST_FENCE; }
    if tt.starts_with('#') { mark(out, 0, n, Kind::Keyword); return ST_NORMAL; }
    if tt.starts_with("> ") { mark(out, 0, n, Kind::Comment); return ST_NORMAL; }
    let lead = n - tt.chars().count();
    if tt.starts_with("- ") || tt.starts_with("* ") || tt.starts_with("+ ") { mark(out, lead, lead + 1, Kind::Punct); }
    let mut i = 0;
    while i < n {
        if line[i] == '`' {
            let mut k = i + 1; while k < n && line[k] != '`' { k += 1; }
            if k < n { mark(out, i, k + 1, Kind::Str); i = k + 1; continue; }
        }
        if line[i] == '[' || line[i] == ']' || line[i] == '(' && i > 0 && line[i - 1] == ']' { out[i] = Kind::Func; }
        i += 1;
    }
    ST_NORMAL
}
