//! `handin-check --base REV` (the re-checks of review six, docs/CONTRACT.md section 4): what a hand-in changed since the
//! revision REV. It runs `git` itself (in the repository holding the working directory) and compares the working tree,
//! committed or not, with REV. It prints a FAIL line for each of these and then exits with a failure:
//! - a file that existed at REV and changed (modified, deleted or renamed), except `pen/src/brains.rs`, where only added
//!   lines are allowed (any removed or changed line fails);
//! - in a new `.rs` file under `pen/`: `super::`, `self::`, an `include` macro of any kind (`include!`, `include_str!`,
//!   `include_bytes!`, ...), `#[path`, `extern crate`, or the word `crate` followed (after any whitespace) by anything
//!   but `::boundary` (`pub(crate)` alone is let pass); quoted strings, characters and comments are skipped;
//! - a new file outside `pen/src` that is not a document (`.md`, `.txt`, `.pdf`).

use std::process::Command;

const BRAINS: &str = "pen/src/brains.rs";
const DOCUMENTS: [&str; 3] = [".md", ".txt", ".pdf"];

fn git(top: &str, args: &[&str]) -> Result<String, String> {
    let mut c = Command::new("git");
    if !top.is_empty() {
        c.arg("-C").arg(top);
    }
    let out = c.args(args).output().map_err(|e| format!("git could not be run: {}", e))?;
    if !out.status.success() {
        return Err(format!("git {} failed: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Whether a path names a document (allowed as a new file outside pen/src).
pub fn is_document(path: &str) -> bool {
    let p = path.to_ascii_lowercase();
    DOCUMENTS.iter().any(|e| p.ends_with(e))
}

/// The source text with every comment (line and block, nested), string literal (plain, byte, raw) and character
/// literal replaced by spaces, newlines kept, so that byte positions and line numbers stay; non-ASCII characters become
/// spaces.
pub fn blank_code(text: &str) -> Vec<u8> {
    let s: Vec<u8> = text.chars().map(|c| if c.is_ascii() { c as u8 } else { b' ' }).collect();
    let mut out = s.clone();
    let n = s.len();
    let blank = |out: &mut Vec<u8>, a: usize, b: usize| {
        for k in a..b.min(out.len()) {
            if out[k] != b'\n' {
                out[k] = b' ';
            }
        }
    };
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut i = 0;
    while i < n {
        let c = s[i];
        if c == b'/' && i + 1 < n && s[i + 1] == b'/' {
            let mut e = i;
            while e < n && s[e] != b'\n' {
                e += 1;
            }
            blank(&mut out, i, e);
            i = e;
        } else if c == b'/' && i + 1 < n && s[i + 1] == b'*' {
            let (mut depth, mut e) = (0, i);
            while e < n {
                if s[e] == b'/' && e + 1 < n && s[e + 1] == b'*' {
                    depth += 1;
                    e += 2;
                } else if s[e] == b'*' && e + 1 < n && s[e + 1] == b'/' {
                    depth -= 1;
                    e += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    e += 1;
                }
            }
            blank(&mut out, i, e);
            i = e;
        } else if (c == b'r' || (c == b'b' && i + 1 < n && s[i + 1] == b'r')) && (i == 0 || !ident(s[i - 1])) && {
            let mut k = i + if c == b'b' { 2 } else { 1 };
            while k < n && s[k] == b'#' {
                k += 1;
            }
            k < n && s[k] == b'"'
        } {
            // a raw string: r"..." or r#"..."# (b-prefixed too)
            let mut k = i + if c == b'b' { 2 } else { 1 };
            let mut hashes = 0;
            while s[k] == b'#' {
                hashes += 1;
                k += 1;
            }
            let start = k + 1;
            let mut e = start;
            'find: while e < n {
                if s[e] == b'"' {
                    let mut h = 0;
                    while h < hashes && e + 1 + h < n && s[e + 1 + h] == b'#' {
                        h += 1;
                    }
                    if h == hashes {
                        break 'find;
                    }
                }
                e += 1;
            }
            blank(&mut out, start, e);
            i = (e + 1 + hashes).min(n);
        } else if c == b'"' {
            let mut e = i + 1;
            while e < n && s[e] != b'"' {
                if s[e] == b'\\' {
                    e += 1;
                }
                e += 1;
            }
            blank(&mut out, i + 1, e);
            i = (e + 1).min(n);
        } else if c == b'\'' {
            // a character literal ('x', '\n', '\u{..}'), not a lifetime ('a)
            if i + 2 < n && s[i + 1] == b'\\' {
                let mut e = i + 2;
                while e < n && s[e] != b'\'' && s[e] != b'\n' {
                    e += 1;
                }
                blank(&mut out, i + 1, e);
                i = (e + 1).min(n);
            } else if i + 2 < n && s[i + 2] == b'\'' {
                blank(&mut out, i + 1, i + 2);
                i += 3;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

/// docs/LOG.md fourth re-check: the modules of std, core and alloc a new file may name.
pub const STD_ALLOWED: [&str; 7] = ["cmp", "mem", "fmt", "vec", "ops", "iter", "convert"];

/// The refused forms in a new source file: (line number, what was found).
pub fn refused_forms(text: &str) -> Vec<(usize, String)> {
    let b = blank_code(text);
    let n = b.len();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let line_of = |p: usize| b[..p].iter().filter(|&&c| c == b'\n').count() + 1;
    let skip_ws = |mut p: usize| {
        while p < n && (b[p] as char).is_ascii_whitespace() {
            p += 1;
        }
        p
    };
    let back_ws = |p: usize| {
        let mut q = p;
        while q > 0 && (b[q - 1] as char).is_ascii_whitespace() {
            q -= 1;
        }
        q
    };
    let word_at = |p: usize| {
        let mut e = p;
        while e < n && ident(b[e]) {
            e += 1;
        }
        (String::from_utf8_lossy(&b[p..e]).into_owned(), e)
    };
    let snippet = |a: usize, e: usize| String::from_utf8_lossy(&b[a..e.min(n)]).split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = vec![];
    let mut i = 0;
    while i < n {
        if b[i] == b'#' {
            let mut p = skip_ws(i + 1);
            if p < n && b[p] == b'!' {
                p = skip_ws(p + 1);
            }
            if p < n && b[p] == b'[' {
                // the third re-check: any attribute with path anywhere in it (strings and comments blanked)
                let (mut q, mut depth) = (p, 0i32);
                while q < n {
                    match b[q] {
                        b'[' => depth += 1,
                        b']' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    q += 1;
                }
                let inner = String::from_utf8_lossy(&b[p..q.min(n)]).into_owned();
                if inner.contains("path") {
                    out.push((line_of(i), format!("attribute containing path: {}", snippet(i, (q + 1).min(n)))));
                }
            }
            i += 1;
            continue;
        }
        if !ident(b[i]) || (i > 0 && ident(b[i - 1])) {
            i += 1;
            continue;
        }
        let (w, e) = word_at(i);
        let after = skip_ws(e);
        let colons = after + 1 < n && b[after] == b':' && b[after + 1] == b':';
        if (w == "super" || w == "self") && colons {
            out.push((line_of(i), format!("{}:: {}", w, snippet(i, (after + 40).min(n)).split(';').next().unwrap_or(""))));
        } else if w == "cfg_attr" {
            out.push((line_of(i), "cfg_attr".to_string()));
        } else if w == "mod" {
            let end = b[i..].iter().position(|&c| c == b'\n').map_or(n, |k| i + k);
            out.push((line_of(i), format!("mod line: {}", snippet(i, end))));
        } else if w.starts_with("include") && after < n && b[after] == b'!' {
            out.push((line_of(i), format!("{}!", w)));
        } else if w == "extern" {
            // the fourth re-check: any extern (extern crate, extern "C", extern blocks)
            let next = if after < n && ident(b[after]) { word_at(after).0 } else { String::new() };
            out.push((line_of(i), if next == "crate" { "extern crate".to_string() } else { "extern".to_string() }));
        } else if w == "unsafe" {
            out.push((line_of(i), "unsafe".to_string()));
        } else if (w == "env" || w == "option_env") && after < n && b[after] == b'!' {
            out.push((line_of(i), format!("{}!", w)));
        } else if (w == "std" || w == "core" || w == "alloc") && colons {
            // the fourth re-check: std::, core:: and alloc:: only into a short list of modules
            let q = skip_ws(after + 2);
            let next = if q < n && ident(b[q]) { word_at(q).0 } else { String::new() };
            if !STD_ALLOWED.contains(&next.as_str()) {
                let end = (q + 40).min(n);
                out.push((line_of(i), format!("{}:: not into {}: {}", w, STD_ALLOWED.join(", "), snippet(i, end).split(';').next().unwrap_or(""))));
            }
        } else if w == "crate" {
            let before = back_ws(i);
            let in_vis = before > 0 && b[before - 1] == b'(' && after < n && b[after] == b')';
            let ok = colons && {
                let q = skip_ws(after + 2);
                q < n && word_at(q).0 == "boundary"
            };
            if !ok && !in_vis {
                let end = (after + 40).min(n);
                out.push((line_of(i), format!("crate not followed by ::boundary: {}", snippet(i, end).split(';').next().unwrap_or(""))));
            }
        }
        i = e;
    }
    out
}

pub fn command(rest: &[String]) -> Result<(), String> {
    let usage = "handin-check --base REV";
    let mut base = None;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--base" => base = rest.get(i + 1).cloned(),
            f => return Err(format!("unknown flag {}; {}", f, usage)),
        }
        i += 2;
    }
    let base = base.ok_or(usage.to_string())?;
    let top = git("", &["rev-parse", "--show-toplevel"])?.trim().to_string();
    let head = git(&top, &["rev-parse", "--short", "HEAD"])?.trim().to_string();
    let base_id = git(&top, &["rev-parse", "--short", &base])?.trim().to_string();
    let mut changed: Vec<(String, String)> = vec![];
    let mut added: Vec<String> = vec![];
    for line in git(&top, &["diff", "--name-status", "--find-renames", &base])?.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 2 {
            continue;
        }
        if f[0] == "A" {
            added.push(f[1].to_string());
        } else {
            changed.push((f[0].to_string(), f[1..].join(" -> ")));
        }
    }
    for line in git(&top, &["ls-files", "--others", "--exclude-standard"])?.lines() {
        if !line.is_empty() {
            added.push(line.to_string());
        }
    }
    added.sort();
    added.dedup();
    let mut fails: Vec<String> = vec![];
    let mut r = format!("handin-check: the working tree (HEAD {}, with what is not committed) against {} ({})\n", head, base, base_id);
    r.push_str(&format!("files that existed at the base and changed: {}\n", changed.len()));
    for (s, p) in changed.iter() {
        r.push_str(&format!("  {}\t{}\n", s, p));
        if p != BRAINS {
            fails.push(format!("FAIL: {} changed ({}); only new files and added lines in {} are allowed", p, s, BRAINS));
        }
    }
    r.push_str(&format!("new files: {}\n", added.len()));
    for p in added.iter() {
        r.push_str(&format!("  {}\n", p));
        if !p.starts_with("pen/src/") && !is_document(p) {
            fails.push(format!("FAIL: new file {} is outside pen/src and not a document ({})", p, DOCUMENTS.join(", ")));
        }
    }
    // brains.rs: only additions allowed
    let d = git(&top, &["diff", "-U0", &base, "--", BRAINS])?;
    let removed: Vec<&str> = d.lines().filter(|l| l.starts_with('-') && !l.starts_with("---")).collect();
    let plus = d.lines().filter(|l| l.starts_with('+') && !l.starts_with("+++")).count();
    r.push_str(&format!("{}: {} line(s) added, {} removed or changed\n", BRAINS, plus, removed.len()));
    for l in removed.iter() {
        fails.push(format!("FAIL: {}: a line removed or changed: {}", BRAINS, &l[1..]));
    }
    // each new .rs file under pen/: the refused forms
    let new_rs: Vec<&String> = added.iter().filter(|p| p.starts_with("pen/") && p.ends_with(".rs")).collect();
    r.push_str(&format!("new .rs files under pen/: {}\n", new_rs.len()));
    for p in new_rs {
        let path = format!("{}/{}", top, p);
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let f = refused_forms(&text);
                r.push_str(&format!("  {}: {} refused form(s)\n", p, f.len()));
                for (ln, s) in f {
                    fails.push(format!("FAIL: {} line {}: {}", p, ln, s));
                }
            }
            Err(e) => fails.push(format!("FAIL: {} could not be read ({})", p, e)),
        }
    }
    for f in fails.iter() {
        r.push_str(f);
        r.push('\n');
    }
    r.push_str(&format!("{} FAIL line(s)\n", fails.len()));
    print!("{}", r);
    if fails.is_empty() {
        Ok(())
    } else {
        Err(format!("{} FAIL line(s)", fails.len()))
    }
}
