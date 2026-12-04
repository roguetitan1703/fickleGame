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

/// The report, at most 60 lines before the lines of build B018.
pub fn report(dir: &str) -> Result<String, String> {
    report_with(dir, None)
}

/// The median of a list (the element at half the length of the sorted list), or None.
fn med(mut v: Vec<i128>) -> Option<i128> {
    v.sort();
    v.get(v.len() / 2).copied()
}

fn show(v: Option<i128>) -> String {
    v.map_or("-".to_string(), |x| x.to_string())
}

/// The lines of build B018: living pieces, the four quarters, the life line, the store line.
fn living_lines(dir: &str, t: &Table, life_from: Option<i128>) -> Result<Vec<String>, String> {
    let n = t.rows.len();
    let step = |i: usize| t.rows[i][0];
    let mut out = Vec::new();
    let lc = col(t, "living").ok_or("no living column in totals.tsv (a record made before build B018)")?;
    let bc = col(t, "built_living").ok_or("no built_living column")?;
    let pc = col(t, "pieces").ok_or("no pieces column")?;
    let ten: Vec<String> = (0..10).map(|k| t.rows[k * (n - 1) / 9][lc].to_string()).collect();
    out.push(format!("living at ten records from first to last: {}", ten.join(" ")));
    let text = std::fs::read_to_string(format!("{}/events.tsv", dir)).map_err(|e| format!("read events.tsv: {}", e))?;
    struct Ev {
        kind: u8,
        step: i128,
        age: i128,
    }
    let mut evs: Vec<Ev> = Vec::new();
    for l in text.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        let g = |k: usize| f.get(k).and_then(|v| v.parse::<i128>().ok()).unwrap_or(0);
        match f[0] {
            "divide" => evs.push(Ev { kind: 0, step: g(1), age: 0 }),
            "waste" => evs.push(Ev { kind: 1, step: g(1), age: g(5) }),
            "regain" => evs.push(Ev { kind: 2, step: g(1), age: g(5) }),
            "remove" => evs.push(Ev { kind: 3, step: g(1), age: 0 }),
            _ => {}
        }
    }
    // lineage: the age at division is the step of the line less the step its parent was made
    let lin = std::fs::read_to_string(format!("{}/lineage.tsv", dir)).map_err(|e| format!("read lineage.tsv: {}", e))?;
    let mut ages: Vec<(i128, i128)> = Vec::new();
    for l in lin.lines().skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() == 4 {
            if let (Ok(m), Ok(pm)) = (f[1].parse::<i128>(), f[3].parse::<i128>()) {
                ages.push((m, m - pm));
            }
        }
    }
    let (s0, s1) = (step(0), step(n - 1));
    let span = s1 - s0;
    for q in 0..4i128 {
        let (a, b) = (s0 + span * q / 4, s0 + span * (q + 1) / 4);
        let inq = |s: i128| (s > a || (q == 0 && s >= a)) && s <= b;
        let cnt = |k: u8| evs.iter().filter(|e| e.kind == k && inq(e.step)).count();
        let end = (0..n).rev().find(|i| step(*i) <= b).unwrap_or(0);
        let ad = med(ages.iter().filter(|(m, _)| inq(*m)).map(|(_, g)| *g).collect());
        let aw = med(evs.iter().filter(|e| e.kind == 1 && inq(e.step)).map(|e| e.age).collect());
        out.push(format!(
            "quarter {} steps {} to {}: divisions {} wastes {} regains {} removals {}; at its end pieces {} living {} built_living {}; median age at division {}; median age at waste {}",
            q + 1, a, b, cnt(0), cnt(1), cnt(2), cnt(3), t.rows[end][pc], t.rows[end][lc], t.rows[end][bc], show(ad), show(aw)
        ));
    }
    if let Some(from) = life_from {
        let first = (0..n).find(|i| step(*i) >= from).ok_or("--life-from is after the last record")?;
        let recs = (n - first) as i128;
        let sum: i128 = (first..n).map(|i| t.rows[i][lc]).sum();
        let mean = sum / recs;
        let s = s1 - step(first);
        let cnt = |k: u8| evs.iter().filter(|e| e.kind == k && e.step > step(first)).count() as i128;
        let (w, r, v) = (cnt(1), cnt(2), cnt(3));
        let life = if w == 0 { "no waste".to_string() } else { format!("{} steps", mean * s / w) };
        out.push(format!(
            "life from {}: steps {}, mean living {} (sum {} over {} records), wastes {}, regains {}, removals {}; mean life = mean living x S / W = {}",
            from, s, mean, sum, recs, w, r, v, life
        ));
    }
    let mut saves: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| format!("read {}: {}", dir, e))?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with("save-") && n.ends_with(".fkw"))
        .collect();
    saves.sort();
    if let Some(last) = saves.last() {
        let w = crate::save::load(&format!("{}/{}", dir, last))?;
        let mut parts = Vec::new();
        for (a, b) in [(0i64, 15i64), (16, 47)] {
            let mut r = Vec::new();
            for (i, p) in w.pieces.iter().enumerate() {
                let c = &w.chem[i];
                let built: i64 = c.built.iter().sum();
                let row = p.y / crate::pieces::CELL;
                if built > crate::record::LIVING && row >= a && row <= b {
                    r.push(c.e as i128 * 1024 / built as i128);
                }
            }
            parts.push(format!("rows {} to {}: {} living, median store x 1024 / built {}", a, b, r.len(), show(med(r.clone()))));
        }
        out.push(format!("store of the middle living piece, rows 0 to 15 and rows 16 to 47, at the last save ({}): {}", last, parts.join("; ")));
    }
    Ok(out)
}

/// The report of `report`, then the lines of build B018 (and the life line from step `life_from`).
pub fn report_with(dir: &str, life_from: Option<i128>) -> Result<String, String> {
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
    out.extend(living_lines(dir, &t, life_from)?);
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
