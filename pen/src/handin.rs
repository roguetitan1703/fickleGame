//! `handin-check --base REV` (the re-check of review six, docs/CONTRACT.md section 4): what a hand-in changed since the
//! revision REV, for the lead to read. It refuses nothing. It runs `git` itself (in the repository holding the working
//! directory) and compares the working tree, committed or not, with REV:
//! - every file changed since REV that is not a new file (modified, deleted or renamed);
//! - the new files (added since REV, or not yet tracked and not ignored);
//! - for `pen/src/brains.rs`, every line removed or changed (only added lines are allowed);
//! - for each new `.rs` file under `pen/src`, every `crate::` path it names that is not under `crate::boundary` (the one
//!   brain-facing module the contract names: docs/CONTRACT.md, "The code is `pen/src/boundary.rs`").

use std::process::Command;

const BRAINS: &str = "pen/src/brains.rs";
const ALLOWED: [&str; 1] = ["boundary"];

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

/// The `crate::` paths in a source text that do not begin with an allowed module: (line number, path as written).
/// A brace group (`crate::{a, b::c}`) is written whole when any of its members is not allowed.
pub fn foreign_paths(text: &str) -> Vec<(usize, String)> {
    let mut out = vec![];
    for (ln, line) in text.lines().enumerate() {
        // the text of string literals is blanked (a quoted "crate::" is not a path); then a line comment is cut
        let mut blank = String::with_capacity(line.len());
        let (mut in_str, mut esc) = (false, false);
        for ch in line.chars() {
            if in_str {
                if esc {
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == '"' {
                    in_str = false;
                    blank.push('"');
                    continue;
                }
                blank.push(' ');
            } else {
                if ch == '"' {
                    in_str = true;
                }
                blank.push(if ch.is_ascii() { ch } else { ' ' });
            }
        }
        let code: &str = match blank.find("//") {
            Some(k) => &blank[..k],
            None => &blank,
        };
        let b = code.as_bytes();
        let mut i = 0;
        while let Some(k) = code[i..].find("crate::") {
            let start = i + k;
            // a word that only ends in "crate" (e.g. "my_crate::") is not the crate root
            if start > 0 && (b[start - 1].is_ascii_alphanumeric() || b[start - 1] == b'_') {
                i = start + 7;
                continue;
            }
            let mut j = start + 7;
            let path_end;
            let mut members: Vec<String> = vec![];
            if j < b.len() && b[j] == b'{' {
                let mut depth = 0;
                let mut e = j;
                while e < b.len() {
                    if b[e] == b'{' {
                        depth += 1;
                    } else if b[e] == b'}' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    e += 1;
                }
                path_end = (e + 1).min(b.len());
                for m in code[j + 1..e.min(b.len())].split(',') {
                    let m = m.trim();
                    if !m.is_empty() {
                        members.push(m.to_string());
                    }
                }
            } else {
                while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_' || b[j] == b':') {
                    j += 1;
                }
                path_end = j;
                members.push(code[start + 7..j].to_string());
            }
            let allowed = |m: &str| {
                let first = m.split("::").next().unwrap_or("").trim();
                ALLOWED.contains(&first)
            };
            if !members.iter().all(|m| allowed(m)) {
                out.push((ln + 1, code[start..path_end].to_string()));
            }
            i = path_end.max(start + 7);
        }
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
    let mut r = format!("handin-check: the working tree (HEAD {}, with what is not committed) against {} ({}); it refuses nothing\n", head, base, base_id);
    r.push_str(&format!("files changed that are not new: {}\n", changed.len()));
    for (s, p) in changed.iter() {
        r.push_str(&format!("  {}\t{}\n", s, p));
    }
    r.push_str(&format!("new files: {}\n", added.len()));
    for p in added.iter() {
        r.push_str(&format!("  {}\n", p));
    }
    // brains.rs: only additions allowed
    let d = git(&top, &["diff", "-U0", &base, "--", BRAINS])?;
    let removed: Vec<&str> = d.lines().filter(|l| l.starts_with('-') && !l.starts_with("---")).collect();
    let plus = d.lines().filter(|l| l.starts_with('+') && !l.starts_with("+++")).count();
    if removed.is_empty() {
        r.push_str(&format!("{}: no line removed or changed ({} line(s) added)\n", BRAINS, plus));
    } else {
        r.push_str(&format!("{}: {} line(s) removed or changed ({} line(s) added); the lines as they were:\n", BRAINS, removed.len(), plus));
        for l in removed.iter() {
            r.push_str(&format!("  {}\n", l));
        }
    }
    // each new .rs file under pen/src: crate:: paths outside the allowed modules
    let new_rs: Vec<&String> = added.iter().filter(|p| p.starts_with("pen/src/") && p.ends_with(".rs")).collect();
    r.push_str(&format!("new .rs files under pen/src: {}; crate:: paths in them not under crate::{}:\n", new_rs.len(), ALLOWED.join(", crate::")));
    for p in new_rs {
        let path = format!("{}/{}", top, p);
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let f = foreign_paths(&text);
                r.push_str(&format!("  {}: {}\n", p, f.len()));
                for (ln, s) in f {
                    r.push_str(&format!("    line {}: {}\n", ln, s));
                }
            }
            Err(e) => r.push_str(&format!("  {}: not read ({})\n", p, e)),
        }
    }
    print!("{}", r);
    Ok(())
}
