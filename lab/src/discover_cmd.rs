//! The discovery commands: `discover` (one world), `search` (many worlds) and `museum`.

use crate::record::{self, Spec};
use crate::util::arg;

pub fn sets(args: &[String]) -> Vec<(String, f32)> {
    let mut out: Vec<(String, f32)> = Vec::new();
    for i in 0..args.len() {
        if args[i] == "--set" {
            if let Some(kv) = args.get(i + 1) {
                let (k, v) = kv.split_once('=').unwrap_or_else(|| panic!("--set wants name=value, got {}", kv));
                out.retain(|p| p.0 != k);
                out.push((k.to_string(), v.parse().unwrap_or_else(|_| panic!("bad value {}", v))));
            }
        }
    }
    out
}

/// CPU seconds used by this process so far (Linux), so timings do not depend on other load.
pub fn cpu_secs() -> f64 {
    let t = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let rest = t.rsplit_once(')').map(|x| x.1).unwrap_or("");
    let f: Vec<&str> = rest.split_whitespace().collect();
    let tick = 100.0;
    if f.len() > 13 {
        (f[11].parse::<f64>().unwrap_or(0.0) + f[12].parse::<f64>().unwrap_or(0.0)) / tick
    } else {
        0.0
    }
}

pub fn spec_of(args: &[String]) -> Spec {
    Spec { code: arg(args, "--world", 21u64), set: sets(args), years: arg(args, "--years", 150usize), w: arg(args, "--w", 96usize) }
}

/// One world: print its findings, strongest first. With --compare, also run it with no recorder and
/// compare the fingerprint and the time.
pub fn discover(args: &[String]) {
    let spec = spec_of(args);
    let c0 = cpu_secs();
    let r = record::discover_world(&spec, true);
    let c1 = cpu_secs();
    let mut f = r.findings.clone();
    f.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    let top: usize = arg(args, "--top", 40);
    for x in f.iter().take(top) {
        println!("[{:.2}] {}", x.score, x.sentence);
    }
    println!("\n{} findings; by detector:", f.len());
    for d in crate::archive::DETECTORS {
        println!("  {:24} {}", d, f.iter().filter(|x| x.detector == d).count());
    }
    println!("run {:.1}s (with recorder), detection {:.2}s, fingerprint {:016x}", r.secs_run, r.secs_detect, r.fingerprint);
    if args.iter().any(|a| a == "--compare") {
        let c2 = cpu_secs();
        let (wd, t) = record::run_plain(&spec);
        let c3 = cpu_secs();
        let fp = fickle_core::observe::fingerprint(&wd);
        println!(
            "plain run {:.1}s, fingerprint {:016x} ({}); recorder overhead {:+.1}% by the clock; CPU: with recorder and detection {:.1}s, plain {:.1}s, overhead {:+.1}%",
            t,
            fp,
            if fp == r.fingerprint { "same" } else { "DIFFERENT" },
            100.0 * (r.secs_run + r.secs_detect - t) / t,
            c1 - c0,
            c3 - c2,
            100.0 * ((c1 - c0) - (c3 - c2)) / (c3 - c2)
        );
    }
}
