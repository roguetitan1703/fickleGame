//! The archive of findings across worlds: signatures, rarity, ranking, and the JSON files.
//!
//! A finding's signature is (detector, what changed inside it, which quantities without their
//! area, whole map or an area, direction, coarse size, coarse timescale). Rarity of a signature is
//! the share of worlds in the archive with no finding of that signature. The archive ranks by
//! rarity times strength and groups repeats of a signature.

use crate::json::{self, J};

pub const DETECTORS: [&str; 10] = [
    "out of range",
    "change of regime",
    "new rhythm",
    "new link",
    "broken forecast",
    "new kind",
    "new extreme body",
    "new shape on the map",
    "new kind of interaction",
    "new habit",
];

#[derive(Clone, Debug)]
pub struct Finding {
    pub world: u64,
    pub settings: Vec<(String, f32)>,
    pub years: usize,
    pub w: usize,
    pub detector: String,
    pub sub: String,
    /// 0-based year.
    pub year: usize,
    pub region: Option<usize>,
    pub place: Option<(f64, f64)>,
    pub quantities: Vec<String>,
    pub labels: Vec<String>,
    pub score: f64,
    pub dir: i8,
    pub size: f64,
    pub timescale: f64,
    pub nums: Vec<(String, f64)>,
    /// (label, first year, values) of the series involved.
    pub excerpt: Vec<(String, usize, Vec<f64>)>,
    /// (w, h, field at the year, field a year before) at half resolution, for shape findings.
    pub picture: Option<(usize, usize, Vec<f32>, Vec<f32>)>,
    pub sentence: String,
    pub signature: String,
    /// Other quantities that showed the same change at the same place and time (grouped into this one).
    pub also: Vec<String>,
}

impl Finding {
    pub fn reopen(&self) -> String {
        let mut s = format!("fickle-lab discover --world {} --years {} --w {}", self.world, self.years, self.w);
        for (k, v) in &self.settings {
            s.push_str(&format!(" --set {}={}", k, v));
        }
        s
    }
}

fn size_class(f: &Finding) -> &'static str {
    if f.score >= 2.0 {
        "large"
    } else {
        "small"
    }
}
fn time_class(t: f64) -> &'static str {
    if t <= 0.0 {
        "-"
    } else if t < 4.0 {
        "short"
    } else if t < 10.0 {
        "medium"
    } else {
        "long"
    }
}

pub fn signature(f: &Finding) -> String {
    let mut q = f.quantities.clone();
    q.sort();
    format!(
        "{} | {} | {} | {} | {} | {} | {}",
        f.detector,
        f.sub,
        q.join(" + "),
        if f.region.is_some() && !f.detector.starts_with("new shape") { "an area" } else { "whole map" },
        match f.dir {
            1 => "up",
            -1 => "down",
            _ => "-",
        },
        size_class(f),
        time_class(f.timescale)
    )
}

// ---------------------------------------------------------------- JSON

pub fn finding_json(f: &Finding) -> J {
    J::O(vec![
        ("world".into(), json::n(f.world as f64)),
        ("settings".into(), J::O(f.settings.iter().map(|(k, v)| (k.clone(), json::n(*v as f64))).collect())),
        ("years".into(), json::n(f.years as f64)),
        ("w".into(), json::n(f.w as f64)),
        ("detector".into(), json::s(&f.detector)),
        ("sub".into(), json::s(&f.sub)),
        ("year".into(), json::n(f.year as f64 + 1.0)),
        ("region".into(), f.region.map(|a| json::n(a as f64)).unwrap_or(J::Null)),
        ("place".into(), f.place.map(|p| json::arr(&[p.0, p.1])).unwrap_or(J::Null)),
        ("quantities".into(), J::A(f.quantities.iter().map(|q| json::s(q)).collect())),
        ("labels".into(), J::A(f.labels.iter().map(|q| json::s(q)).collect())),
        ("score".into(), json::n(f.score)),
        ("dir".into(), json::n(f.dir as f64)),
        ("size".into(), json::n(f.size)),
        ("timescale".into(), json::n(f.timescale)),
        ("nums".into(), J::O(f.nums.iter().map(|(k, v)| (k.clone(), json::n(*v))).collect())),
        (
            "excerpt".into(),
            J::A(f.excerpt.iter().map(|(l, a, v)| json::obj(vec![("label", json::s(l)), ("from_year", json::n(*a as f64 + 1.0)), ("values", json::arr(v))])).collect()),
        ),
        (
            "picture".into(),
            match &f.picture {
                Some((w, h, a, b)) => json::obj(vec![
                    ("w", json::n(*w as f64)),
                    ("h", json::n(*h as f64)),
                    ("now", J::A(a.iter().map(|x| json::n(((*x as f64) * 1e4).round() / 1e4)).collect())),
                    ("year_before", J::A(b.iter().map(|x| json::n(((*x as f64) * 1e4).round() / 1e4)).collect())),
                ]),
                None => J::Null,
            },
        ),
        ("sentence".into(), json::s(&f.sentence)),
        ("signature".into(), json::s(&f.signature)),
        ("also".into(), J::A(f.also.iter().map(|q| json::s(q)).collect())),
        ("reopen".into(), json::s(&f.reopen())),
    ])
}

pub fn finding_from(j: &J) -> Finding {
    let settings = match j.get("settings") {
        J::O(v) => v.iter().map(|(k, x)| (k.clone(), x.f() as f32)).collect(),
        _ => Vec::new(),
    };
    let nums = match j.get("nums") {
        J::O(v) => v.iter().map(|(k, x)| (k.clone(), x.f())).collect(),
        _ => Vec::new(),
    };
    let place = {
        let p = j.get("place").nums();
        if p.len() == 2 {
            Some((p[0], p[1]))
        } else {
            None
        }
    };
    let picture = match j.get("picture") {
        J::Null => None,
        p => Some((p.get("w").f() as usize, p.get("h").f() as usize, p.get("now").nums().iter().map(|x| *x as f32).collect(), p.get("year_before").nums().iter().map(|x| *x as f32).collect())),
    };
    Finding {
        world: j.get("world").f() as u64,
        settings,
        years: j.get("years").f() as usize,
        w: j.get("w").f() as usize,
        detector: j.get("detector").s(),
        sub: j.get("sub").s(),
        year: (j.get("year").f() as usize).saturating_sub(1),
        region: match j.get("region") {
            J::N(x) => Some(*x as usize),
            _ => None,
        },
        place,
        quantities: j.get("quantities").a().iter().map(|x| x.s()).collect(),
        labels: j.get("labels").a().iter().map(|x| x.s()).collect(),
        score: j.get("score").f(),
        dir: j.get("dir").f() as i8,
        size: j.get("size").f(),
        timescale: j.get("timescale").f(),
        nums,
        excerpt: j.get("excerpt").a().iter().map(|e| (e.get("label").s(), (e.get("from_year").f() as usize).saturating_sub(1), e.get("values").nums())).collect(),
        picture,
        sentence: j.get("sentence").s(),
        signature: j.get("signature").s(),
        also: j.get("also").a().iter().map(|x| x.s()).collect(),
    }
}

/// One world's entry in an archive file.
#[derive(Clone, Debug)]
pub struct WorldEntry {
    pub code: u64,
    pub settings: Vec<(String, f32)>,
    pub years: usize,
    pub w: usize,
    pub desc: Vec<f64>,
    pub signatures: Vec<String>,
    pub counts: Vec<(String, usize)>,
    pub secs_run: f64,
    pub secs_detect: f64,
    pub fingerprint: u64,
    pub order: usize,
    pub how: String,
}

pub struct Archive {
    pub name: String,
    pub desc_names: Vec<String>,
    pub worlds: Vec<WorldEntry>,
    pub findings: Vec<Finding>,
}

impl Archive {
    pub fn to_json(&self) -> J {
        J::O(vec![
            ("name".into(), json::s(&self.name)),
            ("descriptor_names".into(), J::A(self.desc_names.iter().map(|s| json::s(s)).collect())),
            (
                "worlds".into(),
                J::A(
                    self.worlds
                        .iter()
                        .map(|w| {
                            json::obj(vec![
                                ("code", json::n(w.code as f64)),
                                ("settings", J::O(w.settings.iter().map(|(k, v)| (k.clone(), json::n(*v as f64))).collect())),
                                ("years", json::n(w.years as f64)),
                                ("w", json::n(w.w as f64)),
                                ("descriptor", json::arr(&w.desc)),
                                ("signatures", J::A(w.signatures.iter().map(|s| json::s(s)).collect())),
                                ("counts", J::O(w.counts.iter().map(|(k, v)| (k.clone(), json::n(*v as f64))).collect())),
                                ("secs_run", json::n(w.secs_run)),
                                ("secs_detect", json::n(w.secs_detect)),
                                ("fingerprint", json::s(&format!("{:016x}", w.fingerprint))),
                                ("order", json::n(w.order as f64)),
                                ("how", json::s(&w.how)),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("findings".into(), J::A(self.findings.iter().map(finding_json).collect())),
        ])
    }
    pub fn load(path: &str) -> Archive {
        let t = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {}", path, e));
        let j = json::parse(&t).unwrap();
        Archive {
            name: j.get("name").s(),
            desc_names: j.get("descriptor_names").a().iter().map(|x| x.s()).collect(),
            worlds: j
                .get("worlds")
                .a()
                .iter()
                .map(|w| WorldEntry {
                    code: w.get("code").f() as u64,
                    settings: match w.get("settings") {
                        J::O(v) => v.iter().map(|(k, x)| (k.clone(), x.f() as f32)).collect(),
                        _ => Vec::new(),
                    },
                    years: w.get("years").f() as usize,
                    w: w.get("w").f() as usize,
                    desc: w.get("descriptor").nums(),
                    signatures: w.get("signatures").a().iter().map(|x| x.s()).collect(),
                    counts: match w.get("counts") {
                        J::O(v) => v.iter().map(|(k, x)| (k.clone(), x.f() as usize)).collect(),
                        _ => Vec::new(),
                    },
                    secs_run: w.get("secs_run").f(),
                    secs_detect: w.get("secs_detect").f(),
                    fingerprint: u64::from_str_radix(&w.get("fingerprint").s(), 16).unwrap_or(0),
                    order: w.get("order").f() as usize,
                    how: w.get("how").s(),
                })
                .collect(),
            findings: j.get("findings").a().iter().map(finding_from).collect(),
        }
    }
    pub fn save(&self, path: &str) {
        std::fs::write(path, self.to_json().text()).unwrap();
    }
}

pub fn world_key(code: u64, settings: &[(String, f32)]) -> String {
    format!("{}|{:?}", code, settings)
}

/// Merge findings of the same detector and kind of change, in the same area (or the whole map),
/// within `GROUP_YEARS` of each other: the strongest stays, the others are listed under `also`.
pub const GROUP_YEARS: usize = 3;
pub fn group(mut f: Vec<Finding>) -> Vec<Finding> {
    f.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap().then(a.year.cmp(&b.year)).then(a.sentence.cmp(&b.sentence)));
    let mut out: Vec<Finding> = Vec::new();
    for x in f {
        let hit = out.iter_mut().find(|g| g.detector == x.detector && g.sub == x.sub && g.region == x.region && (g.year as i64 - x.year as i64).unsigned_abs() as usize <= GROUP_YEARS);
        match hit {
            Some(g) => {
                for l in x.labels {
                    if !g.labels.contains(&l) && !g.also.contains(&l) {
                        g.also.push(l);
                    }
                }
            }
            None => out.push(x),
        }
    }
    for g in out.iter_mut() {
        if !g.also.is_empty() {
            let shown: Vec<String> = g.also.iter().take(4).cloned().collect();
            let more = g.also.len().saturating_sub(4);
            g.sentence.push_str(&format!(" At the same time and place the same kind of change showed in {}{}.", shown.join("; "), if more > 0 { format!(" and {} more", more) } else { String::new() }));
        }
    }
    out.sort_by(|a, b| a.year.cmp(&b.year).then(b.score.partial_cmp(&a.score).unwrap()));
    out
}

/// A signature, how many worlds show it, and its best example.
pub struct Ranked {
    pub signature: String,
    pub worlds_with: usize,
    pub worlds_total: usize,
    pub rarity: f64,
    pub best: usize,
    pub repeats: usize,
    pub rank: f64,
}

/// Group findings by signature, rank by rarity times strength (1 + log of the best example's
/// score, the score capped at 20).
pub fn rank(worlds: &[WorldEntry], findings: &[Finding]) -> Vec<Ranked> {
    let total = worlds.len().max(1);
    let mut by: std::collections::BTreeMap<String, Vec<usize>> = std::collections::BTreeMap::new();
    for (i, f) in findings.iter().enumerate() {
        by.entry(f.signature.clone()).or_default().push(i);
    }
    let mut out = Vec::new();
    for (sig, idx) in by {
        // Worlds are told apart by code and settings.
        let mut keys: Vec<String> = idx.iter().map(|&i| world_key(findings[i].world, &findings[i].settings)).collect();
        keys.sort();
        keys.dedup();
        let with = keys.len();
        let rarity = 1.0 - with as f64 / total as f64;
        let best = *idx.iter().max_by(|&&a, &&b| findings[a].score.partial_cmp(&findings[b].score).unwrap().then(b.cmp(&a))).unwrap();
        // Strength grows with the log of the score (1 at the threshold, 4 at the cap of 20).
        let strength = 1.0 + findings[best].score.clamp(1.0, 20.0).ln();
        out.push(Ranked { signature: sig, worlds_with: with, worlds_total: total, rarity, best, repeats: idx.len(), rank: rarity * strength });
    }
    // Ties: the change seen in more quantities at once first, then the earlier.
    out.sort_by(|a, b| {
        b.rank
            .partial_cmp(&a.rank)
            .unwrap()
            .then(findings[b.best].also.len().cmp(&findings[a.best].also.len()))
            .then(findings[a.best].year.cmp(&findings[b.best].year))
            .then(a.signature.cmp(&b.signature))
    });
    out
}
