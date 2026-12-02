use std::process::Command;

fn git(args: &[&str]) -> Result<(bool, String), String> {
    let o = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| format!("git: {}", e))?;
    Ok((o.status.success(), String::from_utf8_lossy(&o.stdout).to_string()))
}

pub fn check(path: &str) -> Result<String, String> {
    let (tracked, _) = git(&["ls-files", "--error-unmatch", path])?;
    if !tracked {
        return Err(format!("{} is not committed (not tracked)", path));
    }
    let (_, st) = git(&["status", "--porcelain", "--", path])?;
    if !st.trim().is_empty() {
        return Err(format!("{} has uncommitted changes", path));
    }
    let (ok, h) = git(&["hash-object", path])?;
    if !ok {
        return Err("hash-object failed".into());
    }
    Ok(h.trim().to_string())
}
