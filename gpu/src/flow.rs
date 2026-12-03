// E014 stage E: law L11 (the circulation of the water) on the card, compared with the engine's saved
// bytes. `fg flow-check --device N [--short]`: the 8 cases of the law (E2), single pieces carried by the
// flow (E3), two touching pieces (E4) and a world with the flow at the law's limits (E5). Each is run
// twice on the card; a case passes when both runs and the engine give the same saved bytes (and the
// same counters). `--short` leaves out the three runs of more than 100,000 steps.
use crate::cl::{self, Multi};
use crate::water::{card_world_run, fp_of, NAMES, SOURCE};
use fickle_engine::cases::{l11_alone_world, l11_build, L11_NAMES, R0, W0};
use fickle_engine::circ::Flow;
use fickle_engine::pieces::{isqrt, Q};
use fickle_engine::save::to_bytes;
use fickle_engine::world::{Params, World, CIRCULATE, MOVE, SCATTER, SPREAD};

const X0: i64 = 3_932_160;
const Y0: i64 = 8_388_608;

fn counters(w: &World) -> (u64, u64, u64, i64, u64) {
    (w.held_cell, w.held_pool, w.scaled, w.light, w.cut_short)
}

/// The first place the card's world differs from the engine's, for a message.
fn where_differs(c: &World, e: &World) -> String {
    if let Some(i) = (0..c.pieces.len().min(e.pieces.len())).find(|&i| c.pieces[i] != e.pieces[i]) {
        return format!("piece {}: card {:?} engine {:?}", i, c.pieces[i], e.pieces[i]);
    }
    if c.pieces.len() != e.pieces.len() {
        return format!("pieces {} {}", c.pieces.len(), e.pieces.len());
    }
    if let Some(i) = (0..c.cells.len().min(e.cells.len())).find(|&i| c.cells[i] != e.cells[i]) {
        let n = (c.params.width * c.params.height) as usize;
        return format!("species {} cell x {} y {}: card {} engine {}", i / n, (i % n) % c.params.width as usize, (i % n) / c.params.width as usize, c.cells[i], e.cells[i]);
    }
    if counters(c) != counters(e) {
        return format!("counters card {:?} engine {:?}", counters(c), counters(e));
    }
    "bytes differ in a part not listed".into()
}

struct Res {
    ok: bool,
    detail: String,
    /// the card's world at the last checkpoint
    last: Option<World>,
}

/// Run the engine to each number of steps in `at` (ascending) and the card twice, each from the
/// start, reading the card's world at every number in `at`: every one must give the engine's bytes.
fn compare(m: &Multi, d: &cl::DeviceInfo, w0: &World, at: &[u64]) -> Result<(Res, String), String> {
    let mut e = w0.clone();
    let mut eng: Vec<(World, Vec<u8>)> = Vec::new();
    let mut done = 0u64;
    for &st in at {
        e.run(st - done, 3);
        done = st;
        eng.push((e.clone(), to_bytes(&e)));
    }
    let mut ok = true;
    let mut detail = String::new();
    let mut fps = String::new();
    let mut last = None;
    for rep in 0..2 {
        let mut r = card_world_run(m, d, w0)?;
        let mut done = 0u64;
        for (k, &st) in at.iter().enumerate() {
            r.steps(st - done)?;
            done = st;
            let c = r.read_world(w0)?;
            let bc = to_bytes(&c);
            let (ew, eb) = &eng[k];
            if bc != *eb || counters(&c) != counters(ew) {
                if ok {
                    detail = format!("steps {} (run {}): {}", st, rep + 1, where_differs(&c, ew));
                }
                ok = false;
            }
            if rep == 0 {
                fps.push_str(&format!("{}{:016x}", if k > 0 { "," } else { "" }, fp_of(&bc)));
            }
            if rep == 1 && k + 1 == at.len() {
                fps.push_str(&format!("/{:016x}", fp_of(&bc)));
                last = Some(c);
            }
        }
    }
    let end = eng.last().map(|(_, b)| fp_of(b)).unwrap_or(0);
    fps.push_str(&format!("/{:016x}", end));
    Ok((Res { ok, detail, last }, fps))
}

/// A world of the full flow with one piece (E019's `alone`) or more.
fn alone(pieces: &[(i64, i64, i64, i64)]) -> Result<World, String> {
    let mut w = l11_alone_world(true)?;
    for &(x, y, r, wgt) in pieces {
        w.add_piece(x, y, r, wgt, 1024)?;
    }
    Ok(w)
}

fn pair() -> Result<World, String> {
    let mut w = l11_alone_world(true)?;
    for x in [X0, X0 + 2 * R0] {
        w.add_piece_full(x, Y0, R0, 0, 1024, 0, 0, Q, 0)?;
    }
    Ok(w)
}

fn gap(w: &World, a: usize, b: usize) -> i64 {
    let (p, q) = (&w.pieces[a], &w.pieces[b]);
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    isqrt((dx * dx + dy * dy) as u64) as i64 - p.r - q.r
}

/// E5: the flow at the law's limits. 64 by 64 cells, 8 species, `cq` 18 and `nc` 5, so that the
/// greatest flow is 2^(cq + nc - 7) = 2^16 and half of what a cell holds is 2^17 of the 2^18. `psi`
/// is 2^16 at the corners where the corner's column and row are both even or both odd and 0
/// elsewhere (and 0 on the surface and the floor). Every flow across a side is then 0 or 2^16 either
/// way and every cell on an even place leaves 2^16 across each of its left and right sides, every
/// cell on an odd place across its upper and lower sides: the flows leaving a cell sum to 2^(cq - 1)
/// (2^17) in the rows between the first and the last. Every cell holds between 2^45 and 2^46 of
/// each species, so that an amount times a flow is about 2^62. Three pieces are carried.
fn at_limits() -> Result<World, String> {
    let (w, h) = (64usize, 64usize);
    let mut world = World::new(Params { width: w as u32, height: h as u32, species: 8, den: 8, num: vec![1; 8], seed: 1 })?;
    world.processes = SPREAD | MOVE | CIRCULATE;
    let (cq, nc) = (18u32, 5u32);
    let f: i64 = 1 << 16;
    let psi = |i: usize, j: usize| -> i64 {
        let i = i % w;
        if j == 0 || j >= h {
            0
        } else if j == 1 {
            // row 0 is a river to the right across the whole world: the water's move at a piece
            // there is the greatest, 2^16 on each of its two sides
            f
        } else if (i + j) % 2 == 0 {
            f
        } else {
            0
        }
    };
    let mut u = vec![0i64; w * h];
    let mut v = vec![0i64; w * (h + 1)];
    for j in 0..h {
        for i in 0..w {
            u[j * w + i] = psi(i, j + 1) - psi(i, j);
        }
    }
    for j in 0..=h {
        for i in 0..w {
            v[j * w + i] = psi(i, j) - psi(i + 1, j);
        }
    }
    let top = 1i64 << (cq + nc - 7);
    let half = 1i64 << (cq - 1);
    let (mut worst_out, mut most) = (0i64, 0i64);
    for j in 0..h {
        for i in 0..w {
            let a = j * w + i;
            let out = (-u[a]).max(0) + u[j * w + (i + 1) % w].max(0) + (-v[a]).max(0) + v[a + w].max(0);
            worst_out = worst_out.max(out);
        }
    }
    for x in u.iter().chain(v.iter()) {
        most = most.max(x.abs());
    }
    if most != top || worst_out != half {
        return Err(format!("the limit world has a greatest flow {} (want {}) and a greatest outflow {} (want {})", most, top, worst_out, half));
    }
    world.flow = Some(Flow { w, h, cq, nc, u, v });
    // the five numbers saved with the world (the engine saves these, not the flow; any that are
    // not 0 write the section, and these are not read back)
    world.cw = 32;
    world.cd = 64;
    world.cs = 0;
    world.cq = cq as i64;
    world.nc = nc as i64;
    let mut s = 0x9E3779B97F4A7C15u64;
    let n = w * h;
    for c in world.cells.iter_mut().take(8 * n) {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        *c = (1i64 << 45) + (s % (1u64 << 45)) as i64;
    }
    for (x, y) in [(10 * 65536, 30 * 65536), (40 * 65536, 5 * 65536), (63 * 65536 + 3000, 50 * 65536)] {
        world.add_piece(x, y, R0, W0 / 4, 1024)?;
    }
    // the least pieces, no weight: one in the river of row 0 (moves 512 a step, an eighth of its
    // radius, the most a move may be) and one in row 1 (moves 256 a step)
    world.add_piece(20 * 65536 + 100, 20_000, 4096, 0, 1024)?;
    world.add_piece(30 * 65536 + 100, 65536 + 30_000, 4096, 0, 1024)?;
    Ok(world)
}

pub fn check_device(d: &cl::DeviceInfo, short: bool) -> Result<bool, String> {
    println!("device {}: flow-check{}", d.index, if short { " (short: the runs of more than 100,000 steps left out)" } else { "" });
    let m = match Multi::new(d, SOURCE, &NAMES) {
        Ok(m) => m,
        Err(e) => {
            println!("flow-check FAIL program did not build: {}", e);
            return Ok(false);
        }
    };
    let (mut pass, mut fail) = (0u32, 0u32);
    let mut report = |name: &str, steps: &[u64], r: Result<(Res, String), String>, extra: &dyn Fn(&Res) -> (bool, String)| {
        let (ok, text) = match r {
            Ok((res, fps)) => {
                let (eok, et) = extra(&res);
                let ok = res.ok && eok;
                (ok, format!("steps {} (card, card again, engine fingerprints) {}{}{}", steps.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(","), fps, if et.is_empty() { String::new() } else { format!(" ; {}", et) }, if res.ok { String::new() } else { format!(" ; {}", res.detail) }))
            }
            Err(e) => (false, format!("error: {}", e)),
        };
        println!("flow-check {} {} {}", if ok { "PASS" } else { "FAIL" }, name, text);
        if ok {
            pass += 1;
        } else {
            fail += 1;
        }
    };
    let none = |_: &Res| (true, String::new());
    // E2: the eight cases of law L11, at 1, 30 and 700 steps
    for name in L11_NAMES {
        let mut w0 = l11_build(name)?;
        w0.processes &= !SCATTER;
        let at = [1u64, 30, 700];
        let r = compare(&m, d, &w0, &at);
        report(&format!("E2 {}", name), &at, r, &none);
    }
    // E3: single pieces carried by the flow (E019 checks 7 to 11 and the three single pieces of check 18)
    let singles: [(&str, (i64, i64, i64, i64), Vec<u64>); 8] = [
        ("E3 c7 no weight", (X0, Y0, R0, 0), vec![1000, 165_000]),
        ("E3 c8 typical piece", (X0, Y0, R0, W0), vec![1000, 158_000]),
        ("E3 c9 least radius", (X0, Y0, 4096, 0), vec![20_000]),
        ("E3 c10 near the sinking edge", (15_204_352, 15_728_640, R0, W0), vec![40_000]),
        ("E3 c11 rising", (983_040, 8_388_608, R0, -W0), vec![300_000]),
        ("E3 c18 a", (6_553_600, 3_276_800, 131_072, 1_048_576), vec![30_000]),
        ("E3 c18 b", (13_107_200, 1_310_720, 262_144, 4_194_304), vec![20_000]),
        ("E3 c18 c", (1_966_080, 13_107_200, 4096, -500_000), vec![25_000]),
    ];
    let only: Vec<String> = crate::water::ONLY.lock().unwrap().clone();
    for (name, p, at) in singles.iter() {
        if !only.is_empty() && !only.iter().any(|o| name.contains(o.as_str())) {
            continue;
        }
        if short && *at.last().unwrap() > 100_000 {
            println!("flow-check SKIP {} (short)", name);
            continue;
        }
        let w0 = alone(&[*p])?;
        let r = compare(&m, d, &w0, at);
        // E019's third single piece of check 18 ends at rest at the surface, all its 25,000 moves cut short
        let rest = name.ends_with("c18 c");
        let show = |res: &Res| match &res.last {
            Some(c) => (rest || c.cut_short == 0, format!("end ({}, {}) moves cut short {}", c.pieces[0].x, c.pieces[0].y, c.cut_short)),
            None => (false, String::new()),
        };
        report(name, at, r, &show);
    }
    // E4: two touching pieces carried, 2,000 steps: the gap -16 and no move cut short
    {
        let w0 = pair()?;
        let at = [2000u64];
        let r = compare(&m, d, &w0, &at);
        let show = |res: &Res| match &res.last {
            Some(c) => {
                let g = gap(c, 0, 1);
                (g == -16 && c.cut_short == 0, format!("gap {} moves cut short {} (want -16 and 0)", g, c.cut_short))
            }
            None => (false, String::new()),
        };
        report("E4 two touching pieces", &at, r, &show);
    }
    // E5: the flow at the law's limits
    {
        let w0 = at_limits()?;
        let at = [200u64];
        let r = compare(&m, d, &w0, &at);
        let show = |res: &Res| match &res.last {
            Some(c) => (c.cut_short == 0, format!("greatest flow 65536 greatest outflow 131072 moves cut short {}", c.cut_short)),
            None => (false, String::new()),
        };
        report("E5 flow at the limits (64 x 64, 8 species, cq 18, nc 5)", &at, r, &show);
    }
    println!("flow-check device {} PASS {} FAIL {}", d.index, pass, fail);
    Ok(fail == 0)
}
