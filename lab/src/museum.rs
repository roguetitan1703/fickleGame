//! The museum: a static page (no scripts, inline styles, works offline) of the top findings across
//! archives, ranked by rarity times strength, with a chart or a picture for each and the world code
//! and settings to reopen it; plus `museum.json` with the same.

use crate::archive::{self, Archive, Finding, WorldEntry};
use crate::json::{self, J};
use crate::util::{arg, write_png};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn fmtn(x: f64) -> String {
    let a = x.abs();
    if a == 0.0 {
        "0".into()
    } else if a >= 1e5 || a < 1e-3 {
        format!("{:.2e}", x)
    } else if a >= 100.0 {
        format!("{:.0}", x)
    } else {
        format!("{:.3}", x)
    }
}

/// A line chart of up to two series (each on its own scale), a mark at the finding's year.
fn chart(f: &Finding) -> String {
    let (w, h, pad) = (560.0, 150.0, 34.0);
    let mut s = format!("<svg viewBox=\"0 0 {} {}\" class=\"chart\" role=\"img\" aria-label=\"chart\">", w, h);
    let colors = ["var(--s1)", "var(--s2)"];
    let (mut y0, mut y1) = (usize::MAX, 0usize);
    for (_, a, v) in &f.excerpt {
        y0 = y0.min(*a);
        y1 = y1.max(a + v.len());
    }
    if y1 <= y0 + 1 {
        return String::new();
    }
    let xs = |y: f64| pad + (y - y0 as f64) / (y1 - y0 - 1) as f64 * (w - 2.0 * pad);
    for (k, (_, a, v)) in f.excerpt.iter().enumerate().take(2) {
        let lo = v.iter().cloned().fold(f64::MAX, f64::min);
        let hi = v.iter().cloned().fold(f64::MIN, f64::max);
        let span = (hi - lo).max(1e-300);
        let pts: Vec<String> = v.iter().enumerate().map(|(i, x)| format!("{:.1},{:.1}", xs((a + i) as f64), h - 18.0 - (x - lo) / span * (h - 34.0))).collect();
        s.push_str(&format!("<polyline fill=\"none\" stroke=\"{}\" stroke-width=\"1.6\" points=\"{}\"/>", colors[k], pts.join(" ")));
        let side = if k == 0 { pad - 4.0 } else { w - pad + 4.0 };
        let anchor = if k == 0 { "end" } else { "start" };
        s.push_str(&format!("<text x=\"{}\" y=\"14\" text-anchor=\"{}\" class=\"ax\" fill=\"{}\">{}</text>", side, anchor, colors[k], fmtn(hi)));
        s.push_str(&format!("<text x=\"{}\" y=\"{}\" text-anchor=\"{}\" class=\"ax\" fill=\"{}\">{}</text>", side, h - 18.0, anchor, colors[k], fmtn(lo)));
    }
    let xm = xs(f.year as f64);
    s.push_str(&format!("<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"6\" y2=\"{}\" class=\"mark\"/>", xm, xm, h - 16.0));
    s.push_str(&format!("<text x=\"{}\" y=\"{}\" class=\"ax\" text-anchor=\"start\">year {}</text>", pad, h - 3.0, y0 + 1));
    s.push_str(&format!("<text x=\"{}\" y=\"{}\" class=\"ax\" text-anchor=\"end\">year {}</text>", w - pad, h - 3.0, y1));
    s.push_str(&format!("<text x=\"{:.1}\" y=\"{}\" class=\"ax\" text-anchor=\"middle\">{}</text>", xm, h - 3.0, f.year + 1));
    s.push_str("</svg>");
    s
}

/// Bars for a vector of numbers (a group of plant kinds), labelled by the finding's sentence order.
fn bars(f: &Finding) -> String {
    // The numbers are in the sentence ("name value, name value"); the excerpt is empty for kinds.
    let Some(pos) = f.sentence.find("numbers: ").or_else(|| f.sentence.find("new branch: ")) else { return String::new() };
    let tail = &f.sentence[pos..];
    let tail = &tail[tail.find(": ").unwrap() + 2..];
    let items: Vec<(String, f64)> = tail
        .trim_end_matches('.')
        .split(", ")
        .filter_map(|p| {
            let (n, v) = p.rsplit_once(' ')?;
            Some((n.to_string(), v.parse().ok()?))
        })
        .collect();
    if items.is_empty() {
        return String::new();
    }
    let mut s = format!("<svg viewBox=\"0 0 560 {}\" class=\"chart\" role=\"img\" aria-label=\"numbers\">", items.len() * 15 + 6);
    let mx = items.iter().map(|x| x.1.abs()).fold(1.0f64, f64::max);
    for (i, (n, v)) in items.iter().enumerate() {
        let y = 4 + i * 15;
        s.push_str(&format!("<text x=\"170\" y=\"{}\" class=\"ax\" text-anchor=\"end\">{}</text>", y + 10, esc(n)));
        s.push_str(&format!("<rect x=\"178\" y=\"{}\" width=\"{:.1}\" height=\"10\" rx=\"2\" fill=\"var(--s1)\"/>", y + 1, v.abs() / mx * 330.0));
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{}\" class=\"ax\">{:.2}</text>", 184.0 + v.abs() / mx * 330.0, y + 10, v));
    }
    s.push_str("</svg>");
    s
}

fn ramp(t: f64) -> [u8; 3] {
    let stops = [[33.0, 49.0, 92.0], [33.0, 113.0, 181.0], [66.0, 171.0, 141.0], [210.0, 200.0, 90.0], [245.0, 245.0, 220.0]];
    let t = t.clamp(0.0, 1.0) * 4.0;
    let i = (t as usize).min(3);
    let f = t - i as f64;
    let mut c = [0u8; 3];
    for k in 0..3 {
        c[k] = (stops[i][k] * (1.0 - f) + stops[i + 1][k] * f) as u8;
    }
    c
}

fn picture(dir: &str, name: &str, w: usize, h: usize, a: &[f32], b: &[f32]) -> (String, String) {
    let mut all: Vec<f64> = a.iter().chain(b.iter()).map(|x| *x as f64).filter(|x| x.is_finite()).collect();
    all.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let lo = all.get(all.len() / 50).copied().unwrap_or(0.0);
    let hi = all.get(all.len() - 1 - all.len() / 50).copied().unwrap_or(1.0);
    let sc = 4;
    let mut names = (String::new(), String::new());
    for (k, v) in [a, b].iter().enumerate() {
        let mut rgb = vec![0u8; w * sc * h * sc * 3];
        for y in 0..h * sc {
            for x in 0..w * sc {
                let c = ramp((v[(y / sc) * w + x / sc] as f64 - lo) / (hi - lo).max(1e-300));
                let o = (y * w * sc + x) * 3;
                rgb[o..o + 3].copy_from_slice(&c);
            }
        }
        let file = format!("img/{}-{}.png", name, if k == 0 { "now" } else { "before" });
        write_png(&format!("{}/{}", dir, file), w * sc, h * sc, &rgb);
        if k == 0 {
            names.0 = file;
        } else {
            names.1 = file;
        }
    }
    names
}

const CSS: &str = r#"
:root{--bg:#fbfaf7;--fg:#1d1d1b;--mut:#6b6a66;--card:#ffffff;--line:#e4e1da;--s1:#2f6db5;--s2:#c8562d;--mark:#999;}
@media (prefers-color-scheme: dark){:root{--bg:#161615;--fg:#ecebe7;--mut:#a3a29d;--card:#1f1f1d;--line:#34332f;--s1:#7fb0ee;--s2:#f08a5d;--mark:#777;}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.5 system-ui,-apple-system,Segoe UI,sans-serif}
main{max-width:980px;margin:0 auto;padding:24px 16px 64px}h1{font-size:26px;margin:8px 0 4px}h2{font-size:19px;margin:36px 0 8px}
p.lead{color:var(--mut);margin:0 0 18px}.card{background:var(--card);border:1px solid var(--line);border-radius:10px;padding:14px 16px;margin:14px 0}
.top{display:flex;gap:10px;align-items:baseline;flex-wrap:wrap}.rank{font-weight:700;font-size:18px}.tag{font-size:12px;color:var(--mut);border:1px solid var(--line);border-radius:99px;padding:1px 8px}
.sent{margin:6px 0 8px}.chart{width:100%;height:auto;display:block}.ax{font-size:10px;fill:var(--mut)}.mark{stroke:var(--mark);stroke-dasharray:3 3}
.pics{display:flex;gap:12px;flex-wrap:wrap}.pics figure{margin:0}.pics img{width:240px;max-width:100%;image-rendering:pixelated;border-radius:4px;display:block}figcaption{font-size:12px;color:var(--mut)}
code{font:12px ui-monospace,Menlo,monospace;background:var(--bg);border:1px solid var(--line);border-radius:4px;padding:2px 5px;word-break:break-all;display:inline-block}
details{margin-top:6px;font-size:13px;color:var(--mut)}table{border-collapse:collapse;font-size:13px;margin:8px 0;width:100%}th,td{border-bottom:1px solid var(--line);padding:4px 6px;text-align:left;vertical-align:top}
.scroll{overflow-x:auto}
"#;

pub struct Extra {
    pub html: String,
    pub json: Vec<(String, J)>,
}

/// Write the museum for the given archives into `dir`. `extra` holds report sections.
pub fn write(dir: &str, arcs: &[Archive], top: usize, extra: Extra) {
    std::fs::create_dir_all(format!("{}/img", dir)).unwrap();
    // Pool worlds (each world once) and findings.
    let mut worlds: Vec<WorldEntry> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    let mut findings: Vec<Finding> = Vec::new();
    for a in arcs {
        for w in &a.worlds {
            let k = archive::world_key(w.code, &w.settings);
            if !keys.contains(&k) {
                keys.push(k);
                worlds.push(w.clone());
            }
        }
    }
    for a in arcs {
        for f in &a.findings {
            findings.push(f.clone());
        }
    }
    // The same world in two archives gives the same findings; keep one copy.
    findings.sort_by(|a, b| archive::world_key(a.world, &a.settings).cmp(&archive::world_key(b.world, &b.settings)).then(a.year.cmp(&b.year)).then(a.sentence.cmp(&b.sentence)));
    findings.dedup_by(|a, b| a.world == b.world && a.settings == b.settings && a.sentence == b.sentence);
    let ranked = archive::rank(&worlds, &findings);
    let mut html = format!("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Fickle discoveries</title><style>{}</style></head><body><main>", CSS);
    html.push_str(&format!(
        "<h1>Fickle discoveries</h1><p class=\"lead\">The {} rarest and strongest findings from {} worlds ({} findings, {} kinds of finding). Ranked by rarity (share of worlds without a finding of that kind) times strength. Every world can be reopened with the command under it.</p>",
        top.min(ranked.len()),
        worlds.len(),
        findings.len(),
        ranked.len()
    ));
    let mut js = Vec::new();
    for (i, r) in ranked.iter().take(top).enumerate() {
        let f = &findings[r.best];
        html.push_str("<div class=\"card\">");
        html.push_str(&format!(
            "<div class=\"top\"><span class=\"rank\">{}</span><span class=\"tag\">{}{}</span><span class=\"tag\">seen in {} of {} worlds</span><span class=\"tag\">strength {:.1}</span><span class=\"tag\">{} findings of this kind</span></div>",
            i + 1,
            esc(&f.detector),
            if f.sub.is_empty() { String::new() } else { format!(": {}", esc(&f.sub)) },
            r.worlds_with,
            r.worlds_total,
            f.score,
            r.repeats
        ));
        html.push_str(&format!("<p class=\"sent\">{}</p>", esc(&f.sentence)));
        let mut pic = J::Null;
        if let Some((pw, ph, a, b)) = &f.picture {
            let (n, bfile) = picture(dir, &format!("f{}", i + 1), *pw, *ph, a, b);
            html.push_str(&format!(
                "<div class=\"pics\"><figure><img src=\"{}\" alt=\"field the year before\"><figcaption>year {}</figcaption></figure><figure><img src=\"{}\" alt=\"field at the finding\"><figcaption>year {}</figcaption></figure></div>",
                bfile,
                f.year,
                n,
                f.year + 1
            ));
            pic = json::obj(vec![("now", json::s(&n)), ("year_before", json::s(&bfile))]);
        }
        if !f.excerpt.is_empty() {
            html.push_str(&chart(f));
            if f.excerpt.len() == 2 {
                html.push_str(&format!("<figcaption><span style=\"color:var(--s1)\">{}</span> and <span style=\"color:var(--s2)\">{}</span>, each on its own scale</figcaption>", esc(&f.excerpt[0].0), esc(&f.excerpt[1].0)));
            } else {
                html.push_str(&format!("<figcaption>{}</figcaption>", esc(&f.excerpt[0].0)));
            }
        } else {
            html.push_str(&bars(f));
        }
        html.push_str(&format!("<p>Reopen: <code>{}</code></p>", esc(&f.reopen())));
        let nums: Vec<String> = f.nums.iter().map(|(k, v)| format!("{} {}", esc(k), fmtn(*v))).collect();
        html.push_str(&format!("<details><summary>Numbers and signature</summary><p>{}</p><p>Signature: {}</p></details>", nums.join(" · "), esc(&r.signature)));
        html.push_str("</div>");
        let mut fj = archive::finding_json(f);
        if let J::O(v) = &mut fj {
            v.retain(|p| p.0 != "picture");
            v.push(("rank".into(), json::n((i + 1) as f64)));
            v.push(("rarity".into(), json::n(r.rarity)));
            v.push(("worlds_with".into(), json::n(r.worlds_with as f64)));
            v.push(("worlds_total".into(), json::n(r.worlds_total as f64)));
            v.push(("repeats".into(), json::n(r.repeats as f64)));
            v.push(("pictures".into(), pic));
        }
        js.push(fj);
    }
    html.push_str(&extra.html);
    html.push_str("</main></body></html>");
    std::fs::write(format!("{}/index.html", dir), html).unwrap();
    let mut top_obj = vec![("worlds".to_string(), json::n(worlds.len() as f64)), ("findings".to_string(), json::n(findings.len() as f64)), ("top".to_string(), J::A(js))];
    top_obj.extend(extra.json);
    std::fs::write(format!("{}/museum.json", dir), J::O(top_obj).text()).unwrap();
}

/// Per-detector findings per world: (detector, median, min, max) over the worlds.
pub fn per_world(worlds: &[WorldEntry]) -> Vec<(String, f64, usize, usize)> {
    archive::DETECTORS
        .iter()
        .map(|d| {
            let mut v: Vec<usize> = worlds.iter().map(|w| w.counts.iter().find(|c| c.0 == *d).map(|c| c.1).unwrap_or(0)).collect();
            v.sort();
            let med = if v.is_empty() {
                0.0
            } else if v.len() % 2 == 1 {
                v[v.len() / 2] as f64
            } else {
                (v[v.len() / 2 - 1] + v[v.len() / 2]) as f64 / 2.0
            };
            (d.to_string(), med, *v.first().unwrap_or(&0), *v.last().unwrap_or(&0))
        })
        .collect()
}

fn md_table_html(t: &str) -> String {
    let mut s = String::from("<div class=\"scroll\"><table>");
    for (i, l) in t.lines().filter(|l| l.starts_with('|')).enumerate() {
        if l.contains("---") {
            continue;
        }
        let cells: Vec<&str> = l.trim_matches('|').split('|').map(|c| c.trim()).collect();
        let tag = if i == 0 { "th" } else { "td" };
        s.push_str("<tr>");
        for c in cells {
            s.push_str(&format!("<{}>{}</{}>", tag, esc(c), tag));
        }
        s.push_str("</tr>");
    }
    s.push_str("</table></div>");
    s
}

/// `fickle-lab museum --out DIR [--from a.json,b.json] [--top 40]`
pub fn museum_cmd(args: &[String], out: &str) {
    let src = format!("{}/discover", arg(args, "--lab", out.to_string()));
    let from: String = arg(args, "--from", format!("{}/random.json,{}/novelty.json", src, src));
    let dir: String = arg(args, "--museum", format!("{}/museum", out));
    let top: usize = arg(args, "--top", 40);
    let arcs: Vec<Archive> = from.split(',').filter(|p| std::path::Path::new(p).exists()).map(Archive::load).collect();
    let mut extra = String::new();
    let mut ej = Vec::new();
    // Findings per world, by detector.
    let all_worlds: Vec<WorldEntry> = arcs.iter().flat_map(|a| a.worlds.iter().cloned()).collect();
    for a in &arcs {
        let pw = per_world(&a.worlds);
        extra.push_str(&format!("<h2>Findings per world in \"{}\" ({} worlds)</h2><div class=\"scroll\"><table><tr><th>detector</th><th>median</th><th>range</th></tr>", esc(&a.name), a.worlds.len()));
        for (d, m, lo, hi) in &pw {
            extra.push_str(&format!("<tr><td>{}</td><td>{}</td><td>{}-{}</td></tr>", esc(d), m, lo, hi));
        }
        extra.push_str("</table></div>");
        let secs: Vec<f64> = a.worlds.iter().map(|w| w.secs_run).collect();
        let det: Vec<f64> = a.worlds.iter().map(|w| w.secs_detect).collect();
        extra.push_str(&format!(
            "<p>Time per world: running with the recorder {:.0} s on average (one thread per world), detection {:.1} s.</p>",
            secs.iter().sum::<f64>() / secs.len().max(1) as f64,
            det.iter().sum::<f64>() / det.len().max(1) as f64
        ));
        ej.push((format!("per_world_{}", a.name), J::A(pw.iter().map(|(d, m, lo, hi)| json::obj(vec![("detector", json::s(d)), ("median", json::n(*m)), ("min", json::n(*lo as f64)), ("max", json::n(*hi as f64))])).collect())));
    }
    if arcs.len() >= 2 {
        let (cov, txt) = crate::search::compare(&arcs);
        extra.push_str("<h2>Novelty search against random sampling</h2><div class=\"scroll\"><table><tr><th>archive</th><th>worlds</th><th>distinct signatures</th><th>occupied cells (of 216)</th><th>mean nearest-neighbour distance</th></tr>");
        for (a, c) in arcs.iter().zip(cov.iter()) {
            extra.push_str(&format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{:.3}</td></tr>", esc(&a.name), a.worlds.len(), c.signatures, c.cells, c.mean_nn));
        }
        extra.push_str("</table></div><p>Coverage: every world's descriptor turned into robust z-scores over all worlds pooled; the first three principal axes of the pooled set cut into 6 bins each.</p>");
        ej.push(("compare".to_string(), json::s(&txt)));
    }
    let long = format!("{}/long.json", src);
    if std::path::Path::new(&long).exists() {
        let la = Archive::load(&long);
        let t = crate::search::novelty_rate(&la);
        extra.push_str(&format!("<h2>New kinds of finding per century, {} long worlds (default settings)</h2>", la.worlds.len()));
        extra.push_str(&md_table_html(&t));
        ej.push(("novelty_rate".to_string(), json::s(&t)));
    }
    let dt = format!("{}/dtest.md", src);
    if let Ok(t) = std::fs::read_to_string(&dt) {
        extra.push_str("<h2>Synthetic tests of the detectors</h2>");
        extra.push_str(&md_table_html(&t));
        ej.push(("synthetic".to_string(), json::s(&t)));
    }
    let _ = all_worlds;
    write(&dir, &arcs, top, Extra { html: extra, json: ej });
    println!("wrote {}/index.html and museum.json from {} archives", dir, arcs.len());
}
