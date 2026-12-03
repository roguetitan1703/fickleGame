// `fe observe DIR`: a report of at most 60 lines from the files of the recorder, and
// `fe observe DIR --expect FILE`: expectations written before the run, met or not.
use crate::record::{BANDS, BINS, QUANTITIES};

struct Table {
    names: Vec<String>,
    rows: Vec<Vec<i128>>,
}

fn read_table(dir: &str, file: &str) -> Result<Table, String> {
    let path = format!("{}/{}", dir, file);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("read {}: {}", path, e))?;
    let mut lines = text.lines();
    let names: Vec<String> = lines.next().ok_or(format!("{} is empty", path))?.split('\t').map(|s| s.to_string()).collect();
    let mut rows = Vec::new();
    for l in lines {
        let mut row = Vec::new();
        for f in l.split('\t') {
            // the second field of pieces.tsv is a name: it is read as 0
            row.push(f.parse::<i128>().unwrap_or(0));
        }
        rows.push(row);
    }
    Ok(Table { names, rows })
}

fn col(t: &Table, name: &str) -> Option<usize> {
    t.names.iter().position(|n| n == name)
}

fn median(bins: &[i128]) -> usize {
    let total: i128 = bins.iter().sum();
    let mut cum = 0;
    for (b, v) in bins.iter().enumerate() {
        cum += v;
        if cum * 2 >= total && total > 0 {
            return b;
        }
    }
    0
}

/// The report, at most 60 lines.
pub fn report(dir: &str) -> Result<String, String> {
    let t = read_table(dir, "totals.tsv")?;
    if t.rows.is_empty() {
        return Err("totals.tsv has no records".into());
    }
    let n = t.rows.len();
    let step = |i: usize| t.rows[i][0];
    let mut out: Vec<String> = Vec::new();
    out.push(format!("records {} from step {} to step {}", n, step(0), step(n - 1)));
    for c in 1..t.names.len() {
        let v: Vec<i128> = t.rows.iter().map(|r| r[c]).collect();
        let (mut lo, mut hi) = (0, 0);
        for i in 0..n {
            if v[i] < v[lo] {
                lo = i;
            }
            if v[i] > v[hi] {
                hi = i;
            }
        }
        out.push(format!(
            "{} first {}@{} least {}@{} greatest {}@{} last {}@{}",
            t.names[c], v[0], step(0), v[lo], step(lo), v[hi], step(hi), v[n - 1], step(n - 1)
        ));
    }
    // the accounts
    let mut changed = None;
    for c in 1..t.names.len() {
        if t.names[c].starts_with("acct_") {
            if let Some(i) = (1..n).find(|i| t.rows[*i][c] != t.rows[0][c]) {
                if changed.as_ref().map_or(true, |(s, _): &(i128, String)| step(i) < *s) {
                    changed = Some((step(i), t.names[c].clone()));
                }
            }
        }
    }
    match changed {
        None => out.push("accounts: the three accounts of law L5 never changed".into()),
        Some((s, name)) => out.push(format!("accounts: CHANGED, first at step {} in {}", s, name)),
    }
    // limit counters
    let mut rose = Vec::new();
    for name in ["refusals", "held_cell", "held_pool", "scaled", "cut_short"] {
        if let Some(c) = col(&t, name) {
            if t.rows[n - 1][c] > t.rows[0][c] {
                let i = (1..n).find(|i| t.rows[*i][c] > t.rows[0][c]).unwrap();
                rose.push(format!("{} {} to {} (first at step {})", name, t.rows[0][c], t.rows[n - 1][c], step(i)));
            }
        }
    }
    out.push(if rose.is_empty() { "limits: no counter rose".into() } else { format!("limits that rose: {}", rose.join("; ")) });
    // the pieces over time, as ten values
    let pc = col(&t, "pieces").ok_or("no pieces column")?;
    let ten: Vec<String> = (0..10).map(|k| t.rows[k * (n - 1) / 9][pc].to_string()).collect();
    out.push(format!("pieces at ten records from first to last: {}", ten.join(" ")));
    // doubling and halving
    let p: Vec<i128> = t.rows.iter().map(|r| r[pc]).collect();
    let mut dh = Vec::new();
    if p[0] > 0 {
        if let Some(i) = (1..n).find(|i| p[*i] >= 2 * p[0]) {
            dh.push(format!("doubled from {} at step {} to {} at step {}: {} steps", p[0], step(0), p[i], step(i), step(i) - step(0)));
        }
    }
    let top = (0..n).max_by_key(|i| (p[*i], std::cmp::Reverse(*i))).unwrap();
    if p[top] > 0 {
        if let Some(i) = (top + 1..n).find(|i| p[*i] * 2 <= p[top]) {
            dh.push(format!("halved from {} at step {} to {} at step {}: {} steps", p[top], step(top), p[i], step(i), step(i) - step(top)));
        }
    }
    out.push(if dh.is_empty() { "pieces neither doubled nor halved".into() } else { format!("pieces {}", dh.join("; ")) });
    // columns that rose and fell at least three times
    let mut cyc = Vec::new();
    for c in 1..t.names.len() {
        let v: Vec<i128> = t.rows.iter().map(|r| r[c]).collect();
        // the values with runs of equal values taken once, and where each run began
        let mut run: Vec<(i128, usize)> = Vec::new();
        for i in 0..n {
            if run.last().map_or(true, |(x, _)| *x != v[i]) {
                run.push((v[i], i));
            }
        }
        let peaks: Vec<usize> = (1..run.len().saturating_sub(1))
            .filter(|k| run[*k].0 > run[*k - 1].0 && run[*k].0 > run[*k + 1].0)
            .map(|k| run[k].1)
            .collect();
        if peaks.len() >= 3 {
            let span = step(*peaks.last().unwrap()) - step(peaks[0]);
            cyc.push(format!("{} {} peaks, {} steps apart", t.names[c], peaks.len(), span / (peaks.len() as i128 - 1)));
        }
    }
    out.push(if cyc.is_empty() { "cycles: no column rose and fell three times".into() } else { format!("cycles: {}", cyc.join("; ")) });
    // depth: the band with the most pieces at the first, middle and last record
    let d = read_table(dir, "depth.tsv")?;
    let (sc, bc, pcc) = (col(&d, "step").unwrap(), col(&d, "band").unwrap(), col(&d, "pieces").unwrap());
    let steps: Vec<i128> = {
        let mut s: Vec<i128> = d.rows.iter().map(|r| r[sc]).collect();
        s.dedup();
        s
    };
    let mut parts = Vec::new();
    for (label, k) in [("first", 0), ("middle", steps.len() / 2), ("last", steps.len() - 1)] {
        if steps.is_empty() {
            break;
        }
        let rows: Vec<&Vec<i128>> = d.rows.iter().filter(|r| r[sc] == steps[k]).collect();
        let best = rows.iter().max_by_key(|r| (r[pcc], std::cmp::Reverse(r[bc]))).unwrap();
        parts.push(format!("{} (step {}) band {} of {} with {}", label, steps[k], best[bc], BANDS, best[pcc]));
    }
    out.push(format!("most pieces in a band of depth: {}", parts.join("; ")));
    // the medians of the distributions
    let q = read_table(dir, "pieces.tsv")?;
    let qs: Vec<i128> = {
        let mut s: Vec<i128> = q.rows.iter().map(|r| r[0]).collect();
        s.dedup();
        s
    };
    out.push(format!("median bin (of {}) of {}", BINS, QUANTITIES.join(" ")));
    for (label, k) in [("first", 0), ("middle", qs.len() / 2), ("last", qs.len().saturating_sub(1))] {
        if qs.is_empty() {
            break;
        }
        let rows: Vec<&Vec<i128>> = q.rows.iter().filter(|r| r[0] == qs[k]).collect();
        let m: Vec<String> = rows.iter().map(|r| median(&r[2..]).to_string()).collect();
        out.push(format!("  {} (step {}): {}", label, qs[k], m.join(" ")));
    }
    if out.len() > 60 {
        out.truncate(60);
    }
    Ok(out.join("\n") + "\n")
}

/// Expectations: lines `column  at STEP  <  VALUE` (also `>` and `=`, and `at end`). Returns
/// the text to print and whether every one was met.
pub fn expect(dir: &str, file: &str) -> Result<(String, bool), String> {
    let t = read_table(dir, "totals.tsv")?;
    let text = std::fs::read_to_string(file).map_err(|e| format!("read {}: {}", file, e))?;
    let mut out = String::new();
    let mut all = true;
    for (ln, l) in text.lines().enumerate() {
        let l = l.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = l.split_whitespace().collect();
        if f.len() != 5 || f[1] != "at" {
            return Err(format!("{} line {}: expected `column at STEP <|>|= VALUE`", file, ln + 1));
        }
        let c = col(&t, f[0]).ok_or(format!("{} line {}: no column {}", file, ln + 1, f[0]))?;
        let row = if f[2] == "end" {
            t.rows.last()
        } else {
            let s: i128 = f[2].parse().map_err(|_| format!("{} line {}: bad step", file, ln + 1))?;
            t.rows.iter().find(|r| r[0] == s)
        };
        let want: i128 = f[4].parse().map_err(|_| format!("{} line {}: bad value", file, ln + 1))?;
        let (met, found) = match row {
            None => (false, "no record at that step".to_string()),
            Some(r) => {
                let v = r[c];
                let m = match f[3] {
                    "<" => v < want,
                    ">" => v > want,
                    "=" => v == want,
                    o => return Err(format!("{} line {}: unknown comparison {}", file, ln + 1, o)),
                };
                (m, v.to_string())
            }
        };
        all &= met;
        out.push_str(&format!("{} {}  found {}\n", if met { "MET    " } else { "NOT MET" }, l, found));
    }
    Ok((out, all))
}
