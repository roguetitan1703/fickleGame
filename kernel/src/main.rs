//! fickle-kernel: the dish (docs/KERNEL.md section 7, docs/KERNEL-SPEC.md, docs/DISH.md).

mod chem;
mod rng;
mod settings;

use chem::Chem;
use settings::Settings;

fn arg<T: std::str::FromStr>(args: &[String], name: &str, def: T) -> T {
    for i in 0..args.len() {
        if args[i] == name && i + 1 < args.len() {
            if let Ok(v) = args[i + 1].parse() {
                return v;
            }
        }
    }
    def
}

fn settings_from(args: &[String]) -> Settings {
    let mut s = Settings::default();
    for i in 0..args.len() {
        if args[i] == "--set" && i + 1 < args.len() {
            let kv = &args[i + 1];
            if let Some((k, v)) = kv.split_once('=') {
                let v: f64 = v.parse().expect("bad value");
                s.set(k, v).unwrap_or_else(|e| panic!("{}", e));
            }
        }
    }
    s
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let s = settings_from(&args);
    match cmd {
        "roll" => roll(arg(&args, "--world", 1u64), &s),
        "survey" => survey(arg(&args, "--worlds", 100u64), &s, args.iter().any(|a| a == "--sweep")),
        "settings" => {
            for (n, v, u, lo, hi, how, say) in s.rows() {
                println!("| {} | {} | {} | {}..{} | {} | {} |", n, v, u, lo, hi, how, say);
            }
        }
        _ => {
            println!("fickle-kernel roll|survey|seed-search|run|log|picture|proofs|settings  [--world N] [--set k=v]");
        }
    }
}

fn describe_colour(c: &[f64; 3]) -> &'static str {
    let (r, g, b) = (c[0], c[1], c[2]);
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    if mx - mn < 0.15 {
        if mx > 0.66 {
            "pale"
        } else if mx > 0.33 {
            "grey"
        } else {
            "dark"
        }
    } else if mx == r {
        if g > b + 0.15 { "orange" } else { "red" }
    } else if mx == g {
        if b > r { "teal" } else { "green" }
    } else if r > g { "violet" } else { "blue" }
}

pub fn roll(world: u64, s: &Settings) {
    let ch = Chem::roll(world, s);
    println!("World {}: {} elements, {} compounds, usual warmth {:.1}", world, ch.ne, ch.nc, ch.warmth);
    println!("\nElements (own energy h, pool's own energy ref, share of matter):");
    for (e, x) in ch.el.iter().enumerate() {
        println!(
            "  {}  h {:7.1}  ref {:7.1}  share {:4.1}%  density {:5.0}  hardness {:9.0}  harsh {:.2}",
            (b'A' + e as u8) as char, x.h, x.refe, 100.0 * x.share, x.density, x.hardness, x.harsh
        );
    }
    println!("\nCompounds (stored energy H, H-ref = what taking it up gives, bulk behaviour):");
    for c in 0..ch.nc {
        let x = &ch.comp[c];
        let b = &x.bulk;
        let state = if b.melt >= ch.warmth {
            "solid"
        } else if b.volatile >= s.volatile_air {
            "airy"
        } else {
            "liquid"
        };
        println!(
            "  {:12} H {:8.1}  H-ref {:7.1}  {:6} {:6} dens {:5.0} hard {:9.0} sticky {:.2} dissolves {:.2} airy {:.2} harsh {:.2} smell {}{}  start {:.0} mol",
            ch.comp_name(c), x.h, ch.uptake_gain(c), state, describe_colour(&b.colour), b.density, b.hardness, b.sticky,
            b.dissolve, b.volatile, b.harsh, x.smell, if x.flammable { "  FLAMMABLE" } else { "" }, x.start
        );
    }
    match ch.liquid {
        Some(l) => println!("\nThe world's liquid: {}", ch.comp_name(l)),
        None => println!("\nNo liquid: a dry world."),
    }
    println!("Common air compounds: {:?}", ch.air_common.iter().map(|&c| ch.comp_name(c)).collect::<Vec<_>>());
    println!("Living matter: {} (ref {:.1} per mol, density {:.0}, hardness {:.0})", ch.formula(&ch.living), ch.living_ref, ch.living_bulk.density, ch.living_bulk.hardness);
    let mut exo: Vec<&chem::Reaction> = ch.reac.iter().filter(|r| r.q > 0.0).collect();
    exo.sort_by(|a, b| b.q.partial_cmp(&a.q).unwrap());
    println!("\nReactions that give off energy: {} of {} listed", exo.len(), ch.reac.len());
    for r in exo.iter() {
        let l: Vec<String> = r.left.iter().map(|&c| ch.comp_name(c)).collect();
        let rt: Vec<String> = r.right.iter().map(|&c| ch.comp_name(c)).collect();
        let f = Chem::speed(ch.warmth, r.b);
        println!("  {} -> {}   gives {:.1}  barrier {:.1}  speed at usual warmth {:.3}", l.join(" + "), rt.join(" + "), r.q, r.b, f);
    }
    let fl: Vec<String> = (0..ch.nc).filter(|&c| ch.comp[c].flammable).map(|c| ch.comp_name(c)).collect();
    println!("\nFlammable: {}", if fl.is_empty() { "nothing".to_string() } else { fl.join(", ") });
    let (t, r) = ch.incomes();
    println!("Energy incomes on offer: {} by taking up, {} by running a reaction", t.len(), r.len());
}

pub struct RollStats {
    pub exo: usize,
    pub reac: usize,
    pub hspread: f64,
    pub fast: f64,
    pub liquid: bool,
    pub none: f64,
    pub biggest: f64,
    pub incomes: usize,
}

pub fn roll_stats(ch: &Chem, s: &Settings) -> RollStats {
    let exo = ch.reac.iter().filter(|r| r.q > 0.0).count();
    let n = ch.nc as f64;
    let mean: f64 = ch.comp.iter().map(|c| c.h).sum::<f64>() / n;
    let var: f64 = ch.comp.iter().map(|c| (c.h - mean) * (c.h - mean)).sum::<f64>() / n;
    let fast = if ch.reac.is_empty() {
        0.0
    } else {
        ch.reac.iter().filter(|r| Chem::speed(ch.warmth, r.b) > s.fast_share).count() as f64 / ch.reac.len() as f64
    };
    let (none, biggest) = ch.graph_stats();
    let (t, r) = ch.incomes();
    RollStats { exo, reac: ch.reac.len(), hspread: var.sqrt(), fast, liquid: ch.liquid.is_some(), none, biggest, incomes: t.len() + r.len() }
}

pub fn survey(n: u64, s: &Settings, sweep: bool) {
    println!("Roll survey, {} worlds at {} elements / {} compounds", n, s.elements, s.compounds);
    println!("world  reactions  energy-giving  H-spread  fast-share  liquid  incomes");
    let mut acc = (0.0, 0.0, 0.0, 0.0, 0usize, 0.0);
    let mut exos = vec![];
    for w in 1..=n {
        let ch = Chem::roll(w, s);
        let st = roll_stats(&ch, s);
        println!("{:5}  {:9}  {:13}  {:8.1}  {:10.2}  {:6}  {:7}", w, st.reac, st.exo, st.hspread, st.fast, if st.liquid { "yes" } else { "no" }, st.incomes);
        acc.0 += st.reac as f64;
        acc.1 += st.exo as f64;
        acc.2 += st.hspread;
        acc.3 += st.fast;
        acc.4 += st.liquid as usize;
        acc.5 += st.incomes as f64;
        exos.push(st.exo);
    }
    exos.sort();
    let nf = n as f64;
    println!(
        "\nSummary: mean reactions {:.1}, mean energy-giving {:.1} (median {}, none in {} worlds), mean H spread {:.1}, mean share fast at usual warmth {:.2}, worlds with a liquid {} of {}, mean energy incomes {:.1}",
        acc.0 / nf, acc.1 / nf, exos[exos.len() / 2], exos.iter().filter(|&&x| x == 0).count(), acc.2 / nf, acc.3 / nf, acc.4, n, acc.5 / nf
    );
    if sweep {
        sweep_table(s);
    }
}

pub fn sweep_table(s: &Settings) {
    println!("\nSweep (50 world codes each). Lead's expectation: with 2 to 3 elements almost every compound converts to every other (one connected group); with 16 elements and few compounds the graph breaks into islands.");
    println!("elements compounds | reactions  no-reaction-share  largest-group-share  incomes  liquid-share");
    for &ne in &[2usize, 3, 4, 6, 8, 12, 16] {
        for &m in &[1.5f64, 3.0, 6.0] {
            let nc = ((ne as f64) * m).round().max(4.0).min(96.0);
            let mut s2 = s.clone();
            s2.elements = ne as f64;
            s2.compounds = nc;
            let mut a = [0.0f64; 5];
            let mut real_nc = 0.0;
            for w in 1..=50u64 {
                let ch = Chem::roll(w, &s2);
                let st = roll_stats(&ch, &s2);
                a[0] += st.reac as f64;
                a[1] += st.none;
                a[2] += st.biggest;
                a[3] += st.incomes as f64;
                a[4] += st.liquid as u32 as f64;
                real_nc += ch.nc as f64;
            }
            println!(
                "{:8} {:9} | {:9.1}  {:17.2}  {:19.2}  {:7.1}  {:12.2}   (compounds actually found: {:.1})",
                ne, nc, a[0] / 50.0, a[1] / 50.0, a[2] / 50.0, a[3] / 50.0, a[4] / 50.0, real_nc / 50.0
            );
        }
    }
}
