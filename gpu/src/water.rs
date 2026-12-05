// E014 stage A: laws L1 and L4 (factors, the eight places, exchange) on the card, with pieces that
// do not move, compared with the engine's saved bytes and counters.
use crate::cl::{self, Arg, Buf, Multi};
use fickle_engine::cases;
use fickle_engine::divide::Event;
use fickle_engine::pieces::CELL;
use fickle_engine::save::to_bytes;
use fickle_engine::world::{World, CHEMISTRY, CIRCULATE, DIGEST, DIVIDE, EXCHANGE, HEAT, LIGHT, MAKEUP, MOVE, OBSTRUCT, SCATTER, SPREAD};
use std::time::Instant;

pub const SOURCE: &str = concat!(include_str!("water.cl"), "\n", include_str!("exchange.cl"), "\n", include_str!("exchange3.cl"), "\n", include_str!("chem.cl"), "\n", include_str!("circ.cl"), "\n", include_str!("move.cl"), "\n", include_str!("life.cl"), "\n", include_str!("bond.cl"));
pub(crate) const NAMES: [&str; 39] = ["fill_int", "factors", "places", "spread_f", "copy_cells", "exchange", "chem_cells", "chem_pieces", "exchange_dl", "cell_copy", "apply_dl", "scan1", "scan2", "scan3", "sort_fill", "exch_a3", "exch_c3", "exch_b3", "digest", "heat_end", "cover_count", "cover_fill", "cover_tot", "light_lines", "light_pieces", "light_add", "mv_clear", "mv_fill", "mv_step", "makeup", "life_remove", "life_scan", "life_divide", "mv_rmax", "mv_geo", "circ_step", "mv_step_b", "bond_div_a", "bond_div_b"];
const K_CCELLS: usize = 6;
const K_CPIECES: usize = 7;
const K_XDL: usize = 8;
const K_CCOPY: usize = 9;
const K_APPLY: usize = 10;
const K_SCAN1: usize = 11;
const K_SCAN2: usize = 12;
const K_SCAN3: usize = 13;
const K_SORTF: usize = 14;
const K_A3: usize = 15;
const K_C3: usize = 16;
const K_B3: usize = 17;
const K_DIGEST: usize = 18;
const K_HEAT: usize = 19;
const K_LCOUNT: usize = 20;
const K_LFILL: usize = 21;
const K_LTOT: usize = 22;
const K_LLINES: usize = 23;
const K_LPIECES: usize = 24;
const K_LADD: usize = 25;
const K_MVCLEAR: usize = 26;
const K_MVFILL: usize = 27;
const K_MVSTEP: usize = 28;
const K_MAKEUP: usize = 29;
const K_LREMOVE: usize = 30;
const K_LSCAN: usize = 31;
const K_LDIVIDE: usize = 32;
const K_MVRMAX: usize = 33;
const K_MVGEO: usize = 34;
const K_CIRC: usize = 35;
const K_MVSTEPB: usize = 36;
const K_BDIVA: usize = 37;
const K_BDIVB: usize = 38;
/// Law L3 (stage F): the places each piece has for its own copies of its bonds (a marked constant:
/// a piece that would pass it stops the run with an error naming the piece and the step; no bond is
/// dropped). `fg bond-check` sets it to 2 for check F8.
pub static BOND_LIMIT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(16);
/// Numbers a bond copy holds on the card (see bond.cl).
const BF: usize = 9;
/// Pieces a bin of the movement holds; one more sets a flag and the run ends with an error.
const CAPB: usize = 64;
/// The same in a world with bonds (clumps held together are denser); the bins hold 4 bytes a place.
const CAPB_BONDED: usize = 256;

/// How exchange is done: 0 atomic adds into the cell arrays (the first form), 1 atomic adds into a
/// buffer by cell then species, added by a kernel over cells, 2 as 1 with the old amounts also
/// copied by cell then species, 3 places sorted by cell and summed by cell without atomic adds into cells. Set by `--xmode` (default 1).
/// Only these cases are checked when not empty (`--only a,b`).
/// life-check only: the constants (kt, kd, kl) given to every case world, in the engine and on the card
pub static KCONST: std::sync::Mutex<Option<(i64, i64, i64)>> = std::sync::Mutex::new(None);
pub static ONLY: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
pub static XMODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
const K_FILL: usize = 0;
const K_FACTORS: usize = 1;
const K_PLACES: usize = 2;
const K_SPREAD: usize = 3;
const K_COPY: usize = 4;
const K_EXCH: usize = 5;

/// The fixed limits (checked on the card; the first two also when a world is loaded).
pub const LIMIT_CELL: i64 = 1 << 46;
pub const LIMIT_POOL: i64 = 1 << 52;

mod bondchk;
pub use bondchk::bond_check_device;

fn col(p: &[fickle_engine::pieces::Piece], f: impl Fn(&fickle_engine::pieces::Piece) -> i64) -> Vec<i64> {
    p.iter().map(f).collect()
}

/// A world living on the card. Each property in its own array; the cells and the pools are in
/// the engine's block order (species `s`, then cell or piece).
pub struct WRun<'a> {
    m: &'a Multi,
    w: usize,
    h: usize,
    k: usize,
    n: usize,
    cn: usize,
    cells: [Buf; 2],
    cur: usize,
    num: Buf,
    eas: Buf,
    px: [Buf; 2],
    py: [Buf; 2],
    pr: Buf,
    pax: [Buf; 2],
    pay: [Buf; 2],
    pc: usize,
    pux: [Buf; 2],
    puy: [Buf; 2],
    pqx: [Buf; 2],
    pqy: [Buf; 2],
    pqt: [Buf; 2],
    pw: Buf,
    ps: Buf,
    mcounts: Buf,
    mitems: Buf,
    /// pieces a bin of the movement holds
    capb: usize,
    pub moving: bool,
    /// law L11 (stage E): the flow across the sides (made once, never changes), part (a) every
    /// `2^nc` steps and part (b) in the movement of pieces
    pub circ: bool,
    fu: Buf,
    fv: Buf,
    cq: i32,
    nc: u32,
    mnx: i32,
    mny: i32,
    mbw: i64,
    mbh: i64,
    mnbins: usize,
    yf: i64,
    kfac: i64,
    ppt: Buf,
    ppf: Buf,
    ppb: Buf,
    pools: [Buf; 2],
    pcur: usize,
    kself: Buf,
    pid: Buf,
    built: Buf,
    en: Buf,
    kd: Buf,
    kt: Buf,
    /// the world's constants of build B016 (capacity, rate of self-digestion, leak of the store)
    wkt: i64,
    wkd: i64,
    wkl: i64,
    drv: Buf,
    income: Buf,
    seed: u64,
    gx: Buf,
    gy: Buf,
    cellof: Buf,
    count: Buf,
    flags: Buf,
    cnt: Buf,
    pub light: bool,
    /// timing only: 1 the lines of light, 2 and the pieces, 3 and the heat added (default 3)
    pub lpart: u8,
    lcount: Buf,
    lstart: Buf,
    lcsum: Buf,
    lfill: Buf,
    litems: Buf,
    lroom: u32,
    lact: Buf,
    lopt: Buf,
    locap: Buf,
    ltot: Buf,
    lh: Buf,
    lacc: Buf,
    lfb: Buf,
    lbb: Buf,
    hours: Buf,
    nh: i32,
    per: i64,
    l0: [i64; 2],
    kw: [i64; 2],
    has_cover: bool,
    hb: [Buf; 2],
    hcur: usize,
    pub heat: bool,
    hs: i32,
    hks: i64,
    ht0: i64,
    htds: i64,
    pub spreading: bool,
    pub obstruct: bool,
    pub exchange: bool,
    pub chem: bool,
    pub kex: usize,
    pub xmode: u8,
    pub no_xdl: bool,
    pub no_apply: bool,
    pub no_ccopy: bool,
    dl: Buf,
    cc: Buf,
    act: Buf,
    na: usize,
    sact: Buf,
    nsa: usize,
    fbuf: Buf,
    start: Buf,
    csum: Buf,
    fillptr: Buf,
    sorted: Buf,
    rank: Buf,
    pub chem_cells_on: bool,
    pub chem_pieces_on: bool,
    pub digest: bool,
    pub digest_on: bool,
    shift: i32,
    mask: i64,
    wp: i64,
    step0: u64,
    pub steps_done: u64,
    // laws L9 and L10 (stage D): pieces live in slots (the slot of a piece is its number)
    pub makeup: bool,
    pub divide: bool,
    /// laws L9 or L10 on: the number of pieces and their radii change during a run
    pub dynamic: bool,
    alive: Buf,
    mk: Buf,
    paf: Buf,
    pab: Buf,
    geo: Buf,
    rmax: Buf,
    codes: Buf,
    chunk: Buf,
    lstat: Buf,
    rstamp: Buf,
    nbcap: usize,
    reach_floor: i64,
    csz: usize,
    max_pieces: i64,
    /// the engine's list of free numbers and the highest number in use, as the run began
    free0: Vec<u64>,
    hw0: u64,
    /// timing only: milliseconds of the make-up and of division, summed over steps by `time_life`
    pub life_ns: [u128; 2],
    /// timing only: nanoseconds of law L11 part (a) and the number of acts, summed by `step_timed`
    pub circ_ns: u128,
    pub circ_n: u64,
    /// timing only: nanoseconds of the movement of pieces (law L2, with law L11 part (b) if on)
    pub move_ns: u128,
    /// law L3 (stage F): bonds are computed (the pieces move and some can adhere), the places each
    /// piece has for its bonds, the two sets of lists (current and next, `bc` says which is current),
    /// and for law L10 what a division tells the bonds
    pub bonds: bool,
    bl: usize,
    bdat: [Buf; 2],
    bcnt: [Buf; 2],
    bc: std::cell::Cell<usize>,
    dvr: Buf,
    dpar: Buf,
    bstat: Buf,
    /// stage R: the record of events of law L10 kept on the device (`enable_events`); `ev_on` false
    /// leaves the kernels writing nothing
    ev: Buf,
    evc: Buf,
    ev_places: usize,
    ev_on: bool,
    /// stage R: the light entering each row (`light_rows` of the engine), added by the kernel of the lines
    /// of light in the one step `steps_rec` marks
    lrows: Buf,
    rec_rows: bool,
}

const NCH: usize = 256;

/// Stage R: the width of a place in the record of events (see `ev_slot` in life.cl) and the number of
/// places, the limit of the record: a chunk of steps that asks for more stops the run with an error
/// naming the step.
pub const EVW: usize = 9;
pub const EVENT_PLACES: usize = 1 << 18;

pub struct Out {
    pub cells: Vec<i64>,
    pub pools: Vec<i64>,
    pub held_cell: u64,
    pub held_pool: u64,
    pub scaled: u64,
    pub light: i64,
    pub built: Vec<i64>,
    pub en: Vec<i64>,
    pub kd: Vec<i64>,
    pub hb: Vec<i64>,
    pub gone: i64,
    pub entered: i64,
    pub left: i64,
    pub income: Vec<i64>,
    pub lf: Vec<i64>,
    pub lb: Vec<i64>,
    pub mv: Vec<Vec<i64>>,
    pub cut: u64,
    pub cnt: Vec<i64>,
}

impl<'a> WRun<'a> {
    pub fn new(m: &'a Multi, d: &cl::DeviceInfo, world: &World) -> Result<WRun<'a>, String> {
        let p = &world.params;
        let (w, h, k) = (p.width as usize, p.height as usize, p.species as usize);
        let n0 = world.pieces.len();
        let cn = w * h;
        let procs = world.processes;
        let allowed = SPREAD | OBSTRUCT | EXCHANGE | CHEMISTRY | DIGEST | HEAT | LIGHT | MOVE | MAKEUP | DIVIDE | CIRCULATE;
        if procs & !allowed != 0 {
            return Err(format!("stage A computes spreading, factors and exchange with pieces that do not move (processes {})", procs));
        }
        let makeup = procs & MAKEUP != 0;
        let divide = procs & DIVIDE != 0;
        let dynamic = makeup || divide;
        if makeup && procs & CHEMISTRY == 0 {
            return Err("the make-up of a piece needs the chemistry".into());
        }
        if divide && !makeup {
            return Err("division needs the make-up of a piece".into());
        }
        if dynamic && XMODE.load(std::sync::atomic::Ordering::Relaxed) != 1 {
            return Err("laws L9 and L10 are on the card with exchange mode 1 only".into());
        }
        if dynamic && world.mk.len() != n0 {
            return Err("mk of the wrong length".into());
        }
        // the slots: the pieces on the card number as many as the world's limit of pieces when
        // pieces can divide; a piece lives in the slot of its number
        let n = if divide { n0.max(world.max_pieces) } else { n0 };
        let sl: Vec<usize> = if divide { world.pieces.iter().map(|q| q.n as usize).collect() } else { (0..n0).collect() };
        let mut hw0: u64 = 0;
        if divide {
            if sl.windows(2).any(|v| v[0] >= v[1]) {
                return Err("division: the pieces must be in the order of their numbers, each number once".into());
            }
            if sl.last().map_or(false, |l| *l >= n) {
                return Err("limit: a piece has a number at or above the limit of pieces".into());
            }
            let mut fs = world.free.clone();
            fs.sort();
            if fs.windows(2).any(|v| v[0] == v[1]) || fs.last().map_or(false, |l| *l as usize >= n) {
                return Err("division: the free numbers are not each once below the limit of pieces".into());
            }
            hw0 = sl.last().map_or(0, |l| *l as u64 + 1).max(fs.last().map_or(0, |l| *l + 1));
            // every number below the highest in use is a piece or is free
            let mut held = vec![false; hw0 as usize];
            for s in &sl {
                held[*s] = true;
            }
            for f in &fs {
                if held[*f as usize] {
                    return Err("division: a free number is also a piece".into());
                }
                held[*f as usize] = true;
            }
            if held.iter().any(|h| !*h) {
                return Err("division: a number below the highest in use is neither a piece nor free".into());
            }
        }
        let moving = procs & MOVE != 0 && n0 > 0;
        let mut adhering = false;
        if !world.bonds.is_empty() && !moving {
            return Err("a world with bonds needs movement on and pieces".into());
        }
        if moving {
            adhering = if dynamic {
                world.pieces.iter().enumerate().any(|(i, q)| if world.mk[i].on { world.mk[i].adh[0] > 0 || world.mk[i].adh[1] > 0 } else { q.af > 0 || q.ab > 0 })
            } else {
                world.pieces.iter().any(|q| q.af > 0 || q.ab > 0)
            };
            if world.pieces.iter().any(|q| q.r < 4096 || q.r > (1 << 20)) {
                return Err("limit: radius outside 4096 to 2^20".into());
            }
            if world.pieces.iter().any(|q| q.w.unsigned_abs() > (1u64 << 40) || q.s < 1 || q.s > 1024) {
                return Err("limit: a weight above 2^40 or a stiffness outside 1 to 1024".into());
            }
        }
        let capb = if moving && (adhering || !world.bonds.is_empty()) { CAPB_BONDED } else { CAPB };
        let exchange = procs & EXCHANGE != 0 && n0 > 0;
        let chem = procs & CHEMISTRY != 0;
        let digest = procs & DIGEST != 0;
        if digest && !chem {
            return Err("self-digestion needs the chemistry".into());
        }
        if chem && k < 8 {
            return Err("the chemistry needs at least 8 species".into());
        }
        let light = procs & LIGHT != 0;
        if light && !chem {
            return Err("light needs the chemistry".into());
        }
        if light {
            if world.hours.is_empty() || world.per < 1 || world.hours.iter().any(|(_, k)| k.unsigned_abs() > 2) {
                return Err("limit: the hours of light must be listed, each with a slant of -2 to 2, and per at least 1".into());
            }
            if world.lit.len() != n0 && !world.lit.is_empty() {
                return Err("lit of the wrong length".into());
            }
            if world.lit.iter().any(|l| l.opt.iter().flatten().any(|v| *v < 0)) {
                return Err("limit: an optical number below 0".into());
            }
        }
        let heat = procs & HEAT != 0;
        if heat && !chem {
            return Err("heat needs the chemistry".into());
        }
        if heat {
            fickle_engine::heat::check(world)?;
            if world.hb.iter().any(|v| *v < 0 || *v >= (1i64 << 60)) {
                return Err("limit: the heat of a block outside 0 to 2^60".into());
            }
        }
        if chem && n0 > 0 && !exchange {
            return Err("stage B: the chemistry of pieces needs exchange on".into());
        }
        if chem {
            if world.chem.len() != n0 {
                return Err("chem of the wrong length".into());
            }
            if world.kself.iter().any(|v| *v < 0 || *v > 1024) {
                return Err("limit: a rate of oxidation by itself outside 0 to 1024".into());
            }
            for c in &world.chem {
                if c.built.iter().chain([&c.e, &c.kd, &c.kt, &c.income]).chain(&c.red).chain(&c.oxi).chain(&c.syn).chain(&c.brk).any(|v| *v < 0 || *v > (1 << 50)) {
                    return Err("limit: a piece holds a chemistry number outside 0 to 2^50".into());
                }
            }
        }
        let spreading = procs & SPREAD != 0;
        let obstruct = procs & OBSTRUCT != 0;
        if cn >= (1usize << 31) || n >= (1usize << 28) {
            return Err("limit: a world of 2^31 cells or 2^28 pieces is not supported".into());
        }
        let cell_bytes = (k * cn * 8) as u64;
        if cell_bytes > d.max_alloc || cell_bytes * 2 + (1 << 24) > d.global_mem {
            return Err(format!("the cells need {} bytes, device max alloc {} global {}", cell_bytes, d.max_alloc, d.global_mem));
        }
        if let Some(c) = world.cells.iter().find(|c| **c < 0 || **c > LIMIT_CELL) {
            return Err(format!("limit: a cell holds {} (limit 0 to 2^46)", c));
        }
        if exchange {
            if world.pools.len() != n0 * k {
                return Err("pools of the wrong length".into());
            }
            if let Some(c) = world.pools.iter().find(|c| **c < 0 || **c > LIMIT_POOL) {
                return Err(format!("limit: a pool holds {} (limit 0 to 2^52)", c));
            }
            if world.pieces.iter().any(|q| q.r < 4096 || q.r > (1 << 20)) {
                return Err("limit: radius outside 4096 to 2^20".into());
            }
        }
        if dynamic {
            for mk in &world.mk {
                let lv = mk.perm.iter().chain(&mk.adh).chain(std::iter::once(&mk.seal));
                if mk.on && (mk.sw < 1 || mk.sw > 4096 || lv.into_iter().any(|v| *v < 0 || *v > 1024) || mk.divide_at < 0 || mk.share < 0 || mk.share > 1024) {
                    return Err("limit: a water outside 1 to 4096, a level outside 0 to 1024, a share outside 0 to 1024 or an amount of division below 0".into());
                }
            }
            if world.pieces.iter().any(|q| q.n > u32::MAX as u64) {
                return Err("limit: a piece number above 2^32".into());
            }
        }
        let ib = |bytes: usize| m.buffer(bytes);
        let one = |data: &[i64]| -> Result<Buf, String> {
            let b = m.buffer(data.len() * 8)?;
            if !data.is_empty() {
                m.write_i64(&b, data)?;
            }
            Ok(b)
        };
        let two = |data: &[i64]| -> Result<[Buf; 2], String> { Ok([one(data)?, one(data)?]) };
        // the bins of the movement are those of the engine (Grid::build with single = false)
        // With laws L9 or L10 the radii change, so the bins are made again each step from the
        // greatest radius (by `mv_rmax` and `mv_geo`), with room for as many bins as `nbcap`.
        let (mut mnx, mut mny, mut mbw, mut mbh, mut mnbins) = (1i64, 1i64, 1i64, 1i64, 0usize);
        let mut reach_floor = 0i64;
        if moving {
            let rmax = world.pieces.iter().map(|q| q.r).max().unwrap();
            let mut reach = (9 * rmax + 3) / 4;
            let wpv = world.wp();
            if !dynamic {
                // stage E: pieces of the least radius in a wide world would need more than 256 MB of
                // bins; the bins are then made wider than the reach (as with laws L9 and L10), which
                // changes no result (a bin only says which pieces are looked at)
                while ((wpv / reach).max(1) * (world.yf() / reach + 1).max(1)) as u64 * (capb as u64) * 4 > (1u64 << 28) {
                    reach = reach * 5 / 4 + 1;
                }
            }
            mnx = (wpv / reach).max(1);
            mny = ((world.yf() / reach) + 1).max(1);
            mbw = wpv / mnx;
            mbh = reach;
            mnbins = (mnx * mny) as usize;
            if dynamic {
                let cap = mnbins.max(1 << 18);
                let (yfv, mut rf) = (world.yf(), 1i64);
                while ((wpv / rf).max(1) * (yfv / rf + 1).max(1)) as usize > cap {
                    rf = rf * 5 / 4 + 1;
                }
                reach_floor = rf;
                mnbins = cap;
            }
            if mnbins * capb * 4 > (1usize << 31) {
                return Err(format!("the bins of the movement need {} bytes", mnbins * capb * 4));
            }
        }
        // law L11: the flow across the sides, held as 32-bit numbers (no flow is above 2^16)
        let (circ, fu_v, fv_v, cq, nc) = match &world.flow {
            Some(f) if procs & CIRCULATE != 0 => {
                if f.w != w || f.h != h || f.u.len() != w * h || f.v.len() != w * (h + 1) {
                    return Err("the flow does not fit the world".into());
                }
                if f.u.iter().chain(f.v.iter()).any(|x| x.abs() > (1 << 16)) {
                    return Err("limit: a flow across a side is above 2^16".into());
                }
                let a: Vec<u32> = f.u.iter().map(|x| *x as i32 as u32).collect();
                let b: Vec<u32> = f.v.iter().map(|x| *x as i32 as u32).collect();
                (true, a, b, f.cq as i32, f.nc)
            }
            _ => (false, vec![0u32; 1], vec![0u32; 1], 0, 0),
        };
        let xm = XMODE.load(std::sync::atomic::Ordering::Relaxed);
        // species that do something: exchange does nothing for a species whose ease is 0 (unless the
        // chemistry changes its pools: species 0 to 6), spreading nothing for a species whose rate is 0
        // that nothing else changes. The others are not launched and keep their amounts.
        let xact: Vec<u32> = (0..k as u32)
            .filter(|&s| exchange && (world.ease[s as usize] != 0 || (chem && s < 7) || xm == 3))
            .collect();
        let sact: Vec<u32> = (0..k as u32)
            .filter(|&s| {
                let touched = (exchange && world.ease[s as usize] != 0) || (chem && s < 8) || xm == 3;
                p.num[s as usize] != 0 || touched
            })
            .collect();
        let (na, nsa) = (xact.len(), sact.len());
        // light: the pieces that capture anything (the others are not in the cover), and room for
        // the cover list (at most (2r / cell + 2)^2 cells for a piece)
        let lit_of = |i: usize| world.lit.get(i).copied().unwrap_or_default();
        let active: Vec<i64> = (0..n0).map(|i| lit_of(i).opt.iter().flatten().any(|v| *v > 0) as i64).collect();
        let mut room: u64 = 0;
        for i in 0..n0 {
            if active[i] != 0 {
                let side = ((2 * world.pieces[i].r) / CELL + 2) as u64;
                room += side * side;
            }
        }
        if dynamic && light {
            // the radii change: room for 48 cells to a piece at least (an error is raised if passed)
            room = room.max(n as u64 * 48);
        }
        if light && room >= (1u64 << 31) {
            return Err("limit: the cover of light would need 2^31 places".into());
        }
        let has_cover = light && room > 0;
        // every per-piece array is indexed by slot (the piece's number when pieces can divide)
        let nn = n.max(1);
        let mut optv = vec![0i64; 6 * nn];
        let mut ocapv = vec![0i64; 2 * nn];
        for i in 0..n0 {
            for s in 0..2 {
                for a in 0..3 {
                    optv[(s * 3 + a) * n + sl[i]] = lit_of(i).opt[s][a];
                }
                ocapv[s * n + sl[i]] = lit_of(i).opt[s][0];
            }
        }
        let hoursv: Vec<i64> = if light { world.hours.iter().flat_map(|(a, k)| [*a, *k]).collect() } else { vec![0i64; 2] };
        let mut act32 = vec![0u32; nn];
        let mut alive32 = vec![0u32; nn];
        for i in 0..n0 {
            act32[sl[i]] = active[i] as u32;
            alive32[sl[i]] = 1;
        }
        let c0 = ib(k * cn * 8)?;
        let c1 = ib(k * cn * 8)?;
        m.write_i64(&c0, &world.cells)?;
        m.write_i64(&c1, &world.cells)?;
        let numv: Vec<i64> = p.num.iter().map(|v| *v as i64).collect();
        let pools_card: Vec<i64> = if exchange {
            let mut v = vec![0i64; nn * k];
            for i in 0..n0 {
                for s in 0..k {
                    v[sl[i] * k + s] = world.pools[i * k + s];
                }
            }
            v
        } else {
            vec![0i64; 1]
        };
        let pc = &world.pieces;
        let chem_of = |i: usize| world.chem.get(i).copied().unwrap_or_default();
        // a column of one number for each piece, put in the piece's slot
        let pv = |f: &dyn Fn(usize) -> i64| -> Vec<i64> {
            let mut v = vec![0i64; nn];
            for i in 0..n0 {
                v[sl[i]] = f(i);
            }
            v
        };
        // columns of `cols` numbers, stride n
        let pv_n = |cols: usize, f: &dyn Fn(usize, usize) -> i64| -> Vec<i64> {
            let mut v = vec![0i64; cols * nn];
            for c in 0..cols {
                for i in 0..n0 {
                    v[c * n + sl[i]] = f(c, i);
                }
            }
            v
        };
        let mkv: Vec<i64> = if dynamic {
            pv_n(10, &|f, i| {
                let q = &world.mk[i];
                match f {
                    0 => q.on as i64,
                    1 => q.sw,
                    2 => q.perm[0],
                    3 => q.perm[1],
                    4 => q.adh[0],
                    5 => q.adh[1],
                    6 => q.seal,
                    7 => q.divide_at,
                    8 => q.share,
                    _ => q.born as i64,
                }
            })
        } else {
            vec![0i64; 1]
        };
        // law L3 (stage F): each piece's own copies of its bonds, from the engine's list (places in the
        // world's order, which are the slots in the same order)
        let bonds_on = moving && (adhering || !world.bonds.is_empty());
        let bl = BOND_LIMIT.load(std::sync::atomic::Ordering::Relaxed).max(1);
        let (bd_len, bc_len) = if bonds_on { (nn * bl * BF, nn) } else { (1, 1) };
        if bonds_on && (bd_len * 8) as u64 > d.max_alloc.min(d.global_mem / 8) {
            return Err(format!("the bond lists need {} bytes, device max alloc {} global {}", bd_len * 8, d.max_alloc, d.global_mem));
        }
        // the places are written only when the world has bonds: a place beyond a piece's count is never read
        let mut bdv = vec![0i64; if bonds_on && !world.bonds.is_empty() { bd_len } else { 0 }];
        let mut bcv = vec![0u32; bc_len];
        if bonds_on {
            for bd in &world.bonds {
                if bd.i >= bd.j || bd.j >= n0 {
                    return Err(format!("bond ({}, {}) is not in order of (lower, higher) among {} pieces", bd.i, bd.j, n0));
                }
                let (si, sj) = (sl[bd.i], sl[bd.j]);
                let mut e = [0i64; BF];
                for k in 0..2 {
                    for f in 0..4 {
                        e[4 * k + f] = bd.pl[k][f];
                    }
                }
                e[8] = si as i64 | ((sj as i64) << 28) | ((bd.fi as i64) << 56) | ((bd.fj as i64) << 57);
                for s in [si, sj] {
                    let c = bcv[s] as usize;
                    if c >= bl {
                        return Err(format!("limit: piece {} holds more than {} bonds at the start", s, bl));
                    }
                    bdv[(s * bl + c) * BF..(s * bl + c + 1) * BF].copy_from_slice(&e);
                    bcv[s] += 1;
                }
            }
        }
        let bdat_buf = |len: usize, data: &[i64]| -> Result<Buf, String> {
            let b = m.buffer(len * 8)?;
            if !data.is_empty() {
                m.write_i64(&b, data)?;
            }
            Ok(b)
        };
        let bcnt_bufs = [ib(bc_len * 4)?, ib(bc_len * 4)?];
        m.write_u32(&bcnt_bufs[0], &bcv)?;
        m.write_u32(&bcnt_bufs[1], &bcv)?;
        let nch_chunks = NCH;
        let csz = ((n + nch_chunks - 1) / nch_chunks + 3) / 4 * 4;
        let csz = csz.max(4);
        let fu_b = ib(fu_v.len() * 4)?;
        let fv_b = ib(fv_v.len() * 4)?;
        m.write_u32(&fu_b, &fu_v)?;
        m.write_u32(&fv_b, &fv_v)?;
        let run = WRun {
            m,
            w,
            h,
            k,
            n,
            cn,
            cells: [c0, c1],
            cur: 0,
            num: one(&numv)?,
            eas: one(&world.ease)?,
            px: two(&pv(&|i| pc[i].x))?,
            py: two(&pv(&|i| pc[i].y))?,
            pr: one(&pv(&|i| pc[i].r))?,
            pax: two(&pv(&|i| pc[i].ax))?,
            pay: two(&pv(&|i| pc[i].ay))?,
            pc: 0,
            pux: two(&pv(&|i| pc[i].ux))?,
            puy: two(&pv(&|i| pc[i].uy))?,
            pqx: two(&pv(&|i| pc[i].qx))?,
            pqy: two(&pv(&|i| pc[i].qy))?,
            pqt: two(&pv(&|i| pc[i].qt))?,
            pw: one(&pv(&|i| pc[i].w))?,
            ps: one(&pv(&|i| pc[i].s))?,
            mcounts: ib(if moving { mnbins * 4 } else { 8 })?,
            mitems: ib(if moving { mnbins * capb * 4 } else { 8 })?,
            capb,
            moving,
            circ,
            fu: fu_b,
            fv: fv_b,
            cq,
            nc,
            mnx: mnx as i32,
            mny: mny as i32,
            mbw,
            mbh,
            mnbins,
            yf: world.yf(),
            kfac: world.contact,
            ppt: one(&pv(&|i| pc[i].pt as i64))?,
            ppf: one(&pv(&|i| pc[i].pf as i64))?,
            ppb: one(&pv(&|i| pc[i].pb as i64))?,
            pools: [one(&pools_card)?, one(&pools_card)?],
            pcur: 0,
            kself: one(&world.kself)?,
            pid: one(&pv(&|i| pc[i].n as i64))?,
            built: one(&pv_n(3, &|k, i| chem_of(i).built[k]))?,
            en: one(&pv(&|i| chem_of(i).e))?,
            kd: one(&pv(&|i| chem_of(i).kd))?,
            kt: one(&pv(&|i| chem_of(i).kt))?,
            wkt: world.kt,
            wkd: world.kd,
            wkl: world.kl,
            drv: one(&pv_n(12, &|d, i| {
                let (g, k) = (d / 3, d % 3);
                let c = chem_of(i);
                match g { 0 => c.red[k], 1 => c.oxi[k], 2 => c.syn[k], _ => c.brk[k] }
            }))?,
            income: one(&pv(&|i| chem_of(i).income))?,
            seed: p.seed,
            gx: ib(cn * 4)?,
            gy: ib(cn * 4)?,
            cellof: ib((n * 8).max(1) * 4)?,
            count: ib(cn * 4)?,
            flags: ib(16)?,
            cnt: ib(256)?,
            light,
            lpart: 3,
            lcount: ib(if has_cover { cn * 4 } else { 8 })?,
            lstart: ib(if has_cover { (cn + 1) * 4 } else { 8 })?,
            lcsum: ib(if has_cover { (cn / 1024 + 3) * 4 } else { 8 })?,
            lfill: ib(if has_cover { cn * 4 } else { 8 })?,
            litems: ib(if has_cover { room as usize * 4 } else { 8 })?,
            lroom: room as u32,
            lact: ib((n * 4).max(8))?,
            lopt: one(&if (light || dynamic) && n > 0 { optv } else { vec![0i64; 1] })?,
            locap: one(&if (light || dynamic) && n > 0 { ocapv } else { vec![0i64; 1] })?,
            ltot: ib(if has_cover { cn * 2 * 8 } else { 8 })?,
            lh: ib(if light { cn * 8 } else { 8 })?,
            lacc: ib(if light { (n * 16).max(8) } else { 8 })?,
            lfb: ib(if light || dynamic { (n * 8).max(8) } else { 8 })?,
            lbb: ib(if light || dynamic { (n * 8).max(8) } else { 8 })?,
            hours: one(&hoursv)?,
            nh: (hoursv.len() / 2) as i32,
            per: world.per.max(1),
            l0: world.l0,
            kw: world.kw,
            has_cover,
            hb: [one(&if heat { world.hb.clone() } else { vec![0i64; 1] })?, one(&if heat { world.hb.clone() } else { vec![0i64; 1] })?],
            hcur: 0,
            heat,
            hs: world.hs as i32,
            hks: world.ks,
            ht0: world.t0,
            htds: world.tds,
            spreading,
            obstruct,
            exchange,
            chem,
            kex: K_EXCH,
            xmode: XMODE.load(std::sync::atomic::Ordering::Relaxed),
            no_xdl: false,
            no_apply: false,
            no_ccopy: false,
            dl: ib(if xm == 1 || xm == 2 { na * cn * 8 } else { 8 })?,
            cc: ib(if xm == 2 { na * cn * 8 } else { 8 })?,
            act: ib(na.max(1) * 4)?,
            na,
            sact: ib(nsa.max(1) * 4)?,
            nsa,
            fbuf: ib(if xm == 3 { n * 8 * k * 8 } else { 8 })?,
            start: ib(if xm == 3 { (cn + 1) * 4 } else { 8 })?,
            csum: ib(if xm == 3 { (cn / 1024 + 3) * 4 } else { 8 })?,
            fillptr: ib(if xm == 3 { cn * 4 } else { 8 })?,
            sorted: ib(if xm == 3 { n * 8 * 4 } else { 8 })?,
            rank: ib(if xm == 3 { n * 8 * 4 } else { 8 })?,
            chem_cells_on: chem,
            chem_pieces_on: chem && n0 > 0,
            digest,
            digest_on: digest && n0 > 0,
            shift: p.den.trailing_zeros() as i32,
            mask: (p.den - 1) as i64,
            wp: world.wp(),
            step0: world.step,
            steps_done: 0,
            makeup,
            divide,
            dynamic,
            alive: ib(nn * 4)?,
            mk: one(&mkv)?,
            paf: one(&pv(&|i| pc[i].af))?,
            pab: one(&pv(&|i| pc[i].ab))?,
            geo: ib(4 * 8)?,
            rmax: ib(8)?,
            codes: ib(NCH * csz * 4)?,
            chunk: ib((2 * NCH + 2) * 4)?,
            lstat: ib(4 * 8)?,
            rstamp: ib(nn * 8)?,
            nbcap: mnbins,
            reach_floor,
            csz,
            max_pieces: world.max_pieces as i64,
            free0: world.free.clone(),
            hw0,
            life_ns: [0; 2],
            circ_ns: 0,
            circ_n: 0,
            move_ns: 0,
            bonds: bonds_on,
            bl,
            bdat: [bdat_buf(bd_len, &bdv)?, bdat_buf(bd_len, &bdv)?],
            bcnt: bcnt_bufs,
            bc: std::cell::Cell::new(0),
            dvr: one(&vec![0i64; if bonds_on && divide { 8 * nn } else { 1 }])?,
            dpar: one(&vec![0i64; if bonds_on && divide { 2 * nn } else { 1 }])?,
            bstat: one(&[0i64])?,
            ev: ib(8)?,
            evc: ib(16)?,
            ev_places: 0,
            ev_on: false,
            lrows: ib(16)?,
            rec_rows: false,
        };
        m.write_u32(&run.alive, &alive32)?;
        m.write_i64(&run.geo, &[mnx, mny, mbw, mbh])?;
        m.write_u32(&run.codes, &vec![0u32; NCH * csz])?;
        m.write_i64(&run.rstamp, &vec![0i64; nn])?;
        m.write_i64(&run.lstat, &[0i64; 4])?;
        m.write_u32(&run.flags, &[0; 4])?;
        if na > 0 {
            m.write_u32(&run.act, &xact)?;
        }
        if nsa > 0 {
            m.write_u32(&run.sact, &sact)?;
        }
        if (light || dynamic) && n > 0 {
            m.write_i64(&run.lfb, &pv(&|i| lit_of(i).lf))?;
            m.write_i64(&run.lbb, &pv(&|i| lit_of(i).lb))?;
            m.write_u32(&run.lact, &act32)?;
        }
        if light && n > 0 {
            m.write_i64(&run.lacc, &vec![0i64; n * 2])?;
        }
        let mut cnt0 = [0i64; 32];
        cnt0[13] = hw0 as i64;
        m.write_i64(&run.cnt, &cnt0)?;
        if bonds_on {
            m.write_i64(&run.bstat, &[0i64])?;
        }
        Ok(run)
    }

    fn fill(&self, b: &Buf, len: usize, v: i32) -> Result<(), String> {
        self.m.launch(K_FILL, &[Arg::B(b), Arg::I32(len as i32), Arg::I32(v)], len)
    }

    /// The factors of the paths (to 1,024 where nothing touches).
    pub fn enqueue_factors(&self) -> Result<(), String> {
        self.fill(&self.gx, self.cn, 1024)?;
        self.fill(&self.gy, self.cn, 1024)?;
        if self.obstruct && self.n > 0 {
            self.m.launch(
                K_FACTORS,
                &[
                    Arg::B(&self.px[self.pc]),
                    Arg::B(&self.py[self.pc]),
                    Arg::B(&self.pr),
                    Arg::B(&self.ppt),
                    Arg::B(&self.gx),
                    Arg::B(&self.gy),
                    Arg::I32(self.w as i32),
                    Arg::I32(self.h as i32),
                    Arg::I64(self.wp),
                    Arg::I32(self.n as i32),
                    Arg::B(&self.alive),
                ],
                self.n,
            )?;
        }
        Ok(())
    }

    /// The cell of each place and the count of places in each cell.
    pub fn enqueue_places(&self) -> Result<(), String> {
        self.fill(&self.count, self.cn, 0)?;
        if self.exchange {
            self.m.launch(
                K_PLACES,
                &[
                    Arg::B(&self.px[self.pc]),
                    Arg::B(&self.py[self.pc]),
                    Arg::B(&self.pr),
                    Arg::B(&self.pax[self.pc]),
                    Arg::B(&self.pay[self.pc]),
                    Arg::B(&self.cellof),
                    Arg::B(&self.count),
                    Arg::I32(self.w as i32),
                    Arg::I32(self.h as i32),
                    Arg::I32(self.n as i32),
                    Arg::B(&self.alive),
                ],
                self.n,
            )?;
        }
        Ok(())
    }

    /// As the engine does at the start of a run: the factors and the places, once (the pieces
    /// do not move). With laws L9 or L10 the radii and the pieces change, so nothing is made here:
    /// the geometry is made in each step after them.
    pub fn prepare(&self) -> Result<(), String> {
        if (self.xmode == 1 || self.xmode == 2) && self.exchange {
            self.fill(&self.dl, self.cn * self.na * 2, 0)?;
        }
        if !self.moving && !self.dynamic {
            self.enqueue_geometry()?;
        }
        self.m.finish()
    }

    /// Everything worked from the positions: the factors of the paths, the eight places and their
    /// counts, the cover of cells for light (and the places sorted by cell in exchange mode 3).
    /// Once for pieces that do not move; at the start of every step for pieces that do.
    pub fn enqueue_geometry(&self) -> Result<(), String> {
        self.enqueue_factors()?;
        self.enqueue_places()?;
        self.enqueue_cover()?;
        if self.xmode == 3 && self.exchange {
            self.enqueue_sort()?;
        }
        Ok(())
    }

    /// Law L2 at the end of the step: the new position of every piece, from the old ones.
    pub fn enqueue_move(&self) -> Result<(), String> {
        if !self.moving {
            return Ok(());
        }
        let (c, o) = (self.pc, 1 - self.pc);
        if self.dynamic {
            // the radii changed at the start of the step: the bins are made from the greatest now
            self.fill(&self.rmax, 1, 0)?;
            self.m.launch(K_MVRMAX, &[Arg::B(&self.alive), Arg::B(&self.pr), Arg::B(&self.rmax), Arg::I32(self.n as i32)], self.n)?;
            self.m.launch(K_MVGEO, &[Arg::B(&self.rmax), Arg::B(&self.geo), Arg::I64(self.wp), Arg::I64(self.yf), Arg::I64(self.reach_floor)], 1)?;
        }
        self.m.launch(K_MVCLEAR, &[Arg::B(&self.mcounts), Arg::B(&self.geo)], self.mnbins)?;
        self.m.launch(
            K_MVFILL,
            &[
                Arg::B(&self.px[c]),
                Arg::B(&self.py[c]),
                Arg::B(&self.mcounts),
                Arg::B(&self.mitems),
                Arg::B(&self.flags),
                Arg::B(&self.geo),
                Arg::I32(self.capb as i32),
                Arg::I32(self.n as i32),
                Arg::B(&self.alive),
            ],
            self.n,
        )?;
        let mut args = vec![
                Arg::B(&self.px[c]),
                Arg::B(&self.py[c]),
                Arg::B(&self.pux[c]),
                Arg::B(&self.puy[c]),
                Arg::B(&self.pqx[c]),
                Arg::B(&self.pqy[c]),
                Arg::B(&self.pqt[c]),
                Arg::B(&self.pax[c]),
                Arg::B(&self.pay[c]),
                Arg::B(&self.pr),
                Arg::B(&self.pw),
                Arg::B(&self.ps),
                Arg::B(&self.pid),
                Arg::B(&self.px[o]),
                Arg::B(&self.py[o]),
                Arg::B(&self.pux[o]),
                Arg::B(&self.puy[o]),
                Arg::B(&self.pqx[o]),
                Arg::B(&self.pqy[o]),
                Arg::B(&self.pqt[o]),
                Arg::B(&self.pax[o]),
                Arg::B(&self.pay[o]),
                Arg::B(&self.mcounts),
                Arg::B(&self.mitems),
                Arg::B(&self.flags),
                Arg::B(&self.cnt),
                Arg::I64(self.wp),
                Arg::I64(self.yf),
                Arg::U64(self.seed),
                Arg::U64(self.step0 + self.steps_done),
                Arg::I64(self.kfac),
                Arg::B(&self.geo),
                Arg::I32(self.capb as i32),
                Arg::I32(self.n as i32),
                Arg::B(&self.alive),
                Arg::B(&self.fu),
                Arg::B(&self.fv),
                Arg::I32(self.w as i32),
                Arg::I32(self.h as i32),
                Arg::I32((self.cq as u32 + self.nc) as i32),
                Arg::I32(self.circ as i32),
        ];
        if !self.bonds {
            return self.m.launch(K_MVSTEP, &args, self.n);
        }
        // law L3: the adhesion of the halves, the lists of bonds as they are and as they will be
        let (bc, bo) = (self.bc.get(), 1 - self.bc.get());
        args.extend([
            Arg::B(&self.paf),
            Arg::B(&self.pab),
            Arg::B(&self.bdat[bc]),
            Arg::B(&self.bcnt[bc]),
            Arg::B(&self.bdat[bo]),
            Arg::B(&self.bcnt[bo]),
            Arg::I32(self.bl as i32),
        ]);
        self.m.launch(K_MVSTEPB, &args, self.n)
    }

    /// Law L11 part (a), before every other law of a step whose number is a multiple of `2^nc`:
    /// every species carried across every side with a flow, from the cells at the start of the
    /// step into the other cell buffer, which then becomes the current one.
    pub fn enqueue_circ(&mut self) -> Result<(), String> {
        if !self.circ || (self.step0 + self.steps_done) & ((1u64 << self.nc) - 1) != 0 {
            return Ok(());
        }
        let (i, o) = (self.cur, 1 - self.cur);
        self.m.launch_nd(
            K_CIRC,
            &[
                Arg::B(&self.cells[i]),
                Arg::B(&self.cells[o]),
                Arg::B(&self.fu),
                Arg::B(&self.fv),
                Arg::B(&self.flags),
                Arg::I32(self.w as i32),
                Arg::I32(self.h as i32),
                Arg::I32(self.cq),
            ],
            &[self.w, self.h, self.k],
        )?;
        self.cur = o;
        Ok(())
    }

    pub fn enqueue_spread(&self) -> Result<(), String> {
        let (i, o) = (self.cur, 1 - self.cur);
        if self.spreading {
            if self.nsa == 0 {
                return Ok(());
            }
            self.m.launch_nd(
                K_SPREAD,
                &[
                    Arg::B(&self.cells[i]),
                    Arg::B(&self.cells[o]),
                    Arg::B(&self.num),
                    Arg::B(&self.sact),
                    Arg::B(&self.gx),
                    Arg::B(&self.gy),
                    Arg::B(&self.flags),
                    Arg::I32(self.w as i32),
                    Arg::I32(self.h as i32),
                    Arg::I32(self.shift),
                    Arg::I64(self.mask),
                    Arg::I32(self.obstruct as i32),
                ],
                &[self.w, self.h, self.nsa],
            )
        } else {
            self.m.launch_nd(
                K_COPY,
                &[Arg::B(&self.cells[i]), Arg::B(&self.cells[o]), Arg::I32(self.w as i32), Arg::I32(self.h as i32)],
                &[self.w, self.h, self.k],
            )
        }
    }

    pub fn enqueue_exchange(&self) -> Result<(), String> {
        if !self.exchange {
            return Ok(());
        }
        let (i, o) = (self.cur, 1 - self.cur);
        if self.no_xdl || (self.na == 0 && self.xmode != 3) {
            return Ok(());
        }
        if self.xmode == 0 {
            return self.m.launch_nd(
                self.kex,
                &[
                    Arg::B(&self.cells[i]),
                    Arg::B(&self.cells[o]),
                    Arg::B(&self.pools[self.pcur]),
                    Arg::B(&self.pools[if self.chem { 1 - self.pcur } else { self.pcur }]),
                    Arg::B(&self.cellof),
                    Arg::B(&self.count),
                    Arg::B(&self.pr),
                    Arg::B(&self.ppf),
                    Arg::B(&self.ppb),
                    Arg::B(&self.eas),
                    Arg::B(&self.flags),
                    Arg::B(&self.cnt),
                    Arg::B(&self.act),
                    Arg::I32(self.n as i32),
                    Arg::I32(self.k as i32),
                    Arg::I64(self.cn as i64),
                ],
                &[self.n, self.na],
            );
        }
        if self.xmode == 3 {
            return self.enqueue_exchange3();
        }
        if self.xmode == 2 && !self.no_ccopy {
            self.enqueue_ccopy()?;
        }
        self.enqueue_xdl(self.xmode == 2)?;
        if self.no_apply {
            return Ok(());
        }
        self.enqueue_apply()
    }

    /// Mode 3: the places sorted by cell (a counting sort: the count is made by `enqueue_places`).
    pub fn enqueue_sort(&self) -> Result<(), String> {
        self.enqueue_places()?;
        let nch = (self.cn + 1023) / 1024;
        self.m.launch(K_SCAN1, &[Arg::B(&self.count), Arg::B(&self.csum), Arg::I64(self.cn as i64)], nch)?;
        self.m.launch(K_SCAN2, &[Arg::B(&self.csum), Arg::I32(nch as i32)], 1)?;
        self.m.launch(
            K_SCAN3,
            &[Arg::B(&self.count), Arg::B(&self.csum), Arg::B(&self.start), Arg::I64(self.cn as i64), Arg::I32(nch as i32)],
            nch,
        )?;
        self.fill(&self.fillptr, self.cn, 0)?;
        self.m.launch_nd(
            K_SORTF,
            &[Arg::B(&self.cellof), Arg::B(&self.start), Arg::B(&self.fillptr), Arg::B(&self.sorted), Arg::B(&self.rank), Arg::I32(self.n as i32)],
            &[self.n, 8],
        )
    }

    /// Mode 3: exchange without atomic adds into cells (see exchange3.cl).
    fn enqueue_exchange3(&self) -> Result<(), String> {
        let (i, o) = (self.cur, 1 - self.cur);
        let pout = &self.pools[if self.chem { 1 - self.pcur } else { self.pcur }];
        self.m.launch_nd(
            K_A3,
            &[
                Arg::B(&self.cells[i]),
                Arg::B(&self.pools[self.pcur]),
                Arg::B(&self.fbuf),
                Arg::B(&self.start),
                Arg::B(&self.sorted),
                Arg::B(&self.cellof),
                Arg::B(&self.count),
                Arg::B(&self.pr),
                Arg::B(&self.ppf),
                Arg::B(&self.ppb),
                Arg::B(&self.eas),
                Arg::B(&self.flags),
                Arg::B(&self.cnt),
                Arg::I32(self.n as i32),
                Arg::I32(self.k as i32),
                Arg::I64(self.cn as i64),
            ],
            &[self.k, self.n * 8],
        )?;
        if !self.no_ccopy {
            self.m.launch_nd(
                K_C3,
                &[
                    Arg::B(&self.fbuf),
                    Arg::B(&self.pools[self.pcur]),
                    Arg::B(pout),
                    Arg::B(&self.rank),
                    Arg::B(&self.flags),
                    Arg::I32(self.n as i32),
                    Arg::I32(self.k as i32),
                ],
                &[self.k, self.n],
            )?;
        }
        if !self.no_apply {
            self.m.launch(
                K_B3,
                &[Arg::B(&self.cells[o]), Arg::B(&self.fbuf), Arg::B(&self.start), Arg::B(&self.flags), Arg::I32(self.k as i32), Arg::I64(self.cn as i64)],
                self.cn,
            )?;
        }
        Ok(())
    }

    /// Mode 2: the copy of the old amounts by cell then species.
    pub fn enqueue_ccopy(&self) -> Result<(), String> {
        self.m.launch_local(
            K_CCOPY,
            &[Arg::B(&self.cells[self.cur]), Arg::B(&self.cc), Arg::Local(self.na * 64 * 8), Arg::B(&self.act), Arg::I32(self.na as i32), Arg::I64(self.cn as i64)],
            &[(self.cn + 63) / 64 * 64],
            &[64],
        )
    }

    /// Modes 1 and 2: the places, atomic adds into the buffer by cell then species.
    pub fn enqueue_xdl(&self, use_cc: bool) -> Result<(), String> {
        let i = self.cur;
        self.m.launch_nd(
            K_XDL,
            &[
                Arg::B(&self.cells[i]),
                Arg::B(&self.cc),
                Arg::I32(use_cc as i32),
                Arg::B(&self.dl),
                Arg::B(&self.pools[self.pcur]),
                Arg::B(&self.pools[if self.chem { 1 - self.pcur } else { self.pcur }]),
                Arg::B(&self.cellof),
                Arg::B(&self.count),
                Arg::B(&self.pr),
                Arg::B(&self.ppf),
                Arg::B(&self.ppb),
                Arg::B(&self.eas),
                Arg::B(&self.flags),
                Arg::B(&self.cnt),
                Arg::B(&self.act),
                Arg::I32(self.na as i32),
                Arg::I32(self.n as i32),
                Arg::I32(self.k as i32),
                Arg::I64(self.cn as i64),
                Arg::B(&self.alive),
            ],
            &[self.na, self.n],
        )
    }

    /// Modes 1 and 2: add the buffer to the cells of the new amounts, and clear it.
    pub fn enqueue_apply(&self) -> Result<(), String> {
        self.m.launch_local(
            K_APPLY,
            &[Arg::B(&self.cells[1 - self.cur]), Arg::B(&self.dl), Arg::Local(self.na * 64 * 8), Arg::B(&self.act), Arg::B(&self.flags), Arg::I32(self.na as i32), Arg::I64(self.cn as i64)],
            &[(self.cn + 63) / 64 * 64],
            &[64],
        )
    }

    /// Part (a) of law L5, in every cell.
    pub fn enqueue_chem_cells(&self) -> Result<(), String> {
        if !self.chem_cells_on {
            return Ok(());
        }
        let (i, o) = (self.cur, 1 - self.cur);
        self.m.launch(
            K_CCELLS,
            &[
                Arg::B(&self.cells[i]),
                Arg::B(&self.cells[o]),
                Arg::B(&self.kself),
                Arg::B(&self.flags),
                Arg::I64(self.cn as i64),
                Arg::B(&self.hb[self.hcur]),
                Arg::I32(self.w as i32),
                Arg::I32(self.hs),
                Arg::I64(self.ht0),
                Arg::I64(self.htds),
                Arg::I32(self.heat as i32),
            ],
            self.cn,
        )
    }

    /// Law L7 at the start of the step: the rate and the loss from the store, every piece.
    pub fn enqueue_digest(&self) -> Result<(), String> {
        if !self.digest_on {
            return Ok(());
        }
        let o = 1 - self.cur;
        self.m.launch(
            K_DIGEST,
            &[
                Arg::B(&self.px[self.pc]),
                Arg::B(&self.py[self.pc]),
                Arg::B(&self.built),
                Arg::B(&self.en),
                Arg::B(&self.kd),
                Arg::B(&self.cells[o]),
                Arg::B(&self.flags),
                Arg::I32(self.w as i32),
                Arg::I32(self.h as i32),
                Arg::I32(self.n as i32),
                Arg::I64(self.cn as i64),
                Arg::B(&self.hb[self.hcur]),
                Arg::I32(self.hs),
                Arg::I64(self.ht0),
                Arg::I64(self.htds),
                Arg::I32(self.heat as i32),
                Arg::B(&self.alive),
                Arg::I64(self.wkd),
                Arg::I64(self.wkl),
            ],
            self.n,
        )
    }

    /// Parts (b) and (c) of law L5, every piece.
    pub fn enqueue_chem_pieces(&self) -> Result<(), String> {
        if !self.chem_pieces_on {
            return Ok(());
        }
        let o = 1 - self.cur;
        self.m.launch(
            K_CPIECES,
            &[
                Arg::B(&self.pools[self.pcur]),
                Arg::B(&self.pools[1 - self.pcur]),
                Arg::B(&self.cells[o]),
                Arg::B(&self.px[self.pc]),
                Arg::B(&self.py[self.pc]),
                Arg::B(&self.pid),
                Arg::B(&self.built),
                Arg::B(&self.en),
                Arg::B(&self.kd),
                Arg::B(&self.kt),
                Arg::B(&self.drv),
                Arg::B(&self.income),
                Arg::B(&self.flags),
                Arg::B(&self.cnt),
                Arg::I32(self.w as i32),
                Arg::I32(self.h as i32),
                Arg::I32(self.n as i32),
                Arg::I32(self.k as i32),
                Arg::I64(self.cn as i64),
                Arg::U64(self.seed),
                Arg::U64(self.step0 + self.steps_done),
                Arg::B(&self.hb[self.hcur]),
                Arg::I32(self.hs),
                Arg::I64(self.ht0),
                Arg::I64(self.htds),
                Arg::I32(self.heat as i32),
                Arg::B(&self.alive),
            ],
            self.n,
        )
    }

    /// Law L6: the cover of cells by pieces, a counting sort by cell, made once (the pieces do not
    /// move): the count, the starts, the list and, for each cell, what the pieces covering it take.
    pub fn enqueue_cover(&self) -> Result<(), String> {
        if !self.light || !self.has_cover {
            return Ok(());
        }
        self.fill(&self.lcount, self.cn, 0)?;
        let mut a1 = vec![Arg::B(&self.px[self.pc]), Arg::B(&self.py[self.pc]), Arg::B(&self.pr), Arg::B(&self.pax[self.pc]), Arg::B(&self.pay[self.pc]), Arg::B(&self.lact)];
        a1.extend(vec![Arg::B(&self.lcount), Arg::B(&self.flags), Arg::I32(self.w as i32), Arg::I32(self.h as i32), Arg::I32(self.n as i32)]);
        self.m.launch(K_LCOUNT, &a1, self.n)?;
        let nch = (self.cn + 1023) / 1024;
        self.m.launch(K_SCAN1, &[Arg::B(&self.lcount), Arg::B(&self.lcsum), Arg::I64(self.cn as i64)], nch)?;
        self.m.launch(K_SCAN2, &[Arg::B(&self.lcsum), Arg::I32(nch as i32)], 1)?;
        self.m.launch(
            K_SCAN3,
            &[Arg::B(&self.lcount), Arg::B(&self.lcsum), Arg::B(&self.lstart), Arg::I64(self.cn as i64), Arg::I32(nch as i32)],
            nch,
        )?;
        self.fill(&self.lfill, self.cn, 0)?;
        let mut a2 = vec![Arg::B(&self.px[self.pc]), Arg::B(&self.py[self.pc]), Arg::B(&self.pr), Arg::B(&self.pax[self.pc]), Arg::B(&self.pay[self.pc]), Arg::B(&self.lact)];
        a2.extend(vec![
            Arg::B(&self.lstart),
            Arg::B(&self.lfill),
            Arg::B(&self.litems),
            Arg::I32(self.lroom as i32),
            Arg::B(&self.flags),
            Arg::I32(self.w as i32),
            Arg::I32(self.h as i32),
            Arg::I32(self.n as i32),
        ]);
        self.m.launch(K_LFILL, &a2, self.n)?;
        self.m.launch(
            K_LTOT,
            &[Arg::B(&self.lstart), Arg::B(&self.litems), Arg::B(&self.lopt), Arg::B(&self.ltot), Arg::I32(self.n as i32), Arg::I64(self.cn as i64)],
            self.cn,
        )
    }

    /// Law L6 at the start of the step (direct light only): the lines, then what each piece
    /// captured and the heat, added to the new amounts.
    pub fn enqueue_light(&self) -> Result<(), String> {
        if !self.light {
            return Ok(());
        }
        let o = 1 - self.cur;
        self.m.launch(
            K_LLINES,
            &[
                Arg::B(&self.ltot),
                Arg::B(&self.lstart),
                Arg::B(&self.litems),
                Arg::B(&self.locap),
                Arg::B(&self.lh),
                Arg::B(&self.lacc),
                Arg::B(&self.flags),
                Arg::B(&self.cnt),
                Arg::I32(self.w as i32),
                Arg::I32(self.h as i32),
                Arg::I64(self.cn as i64),
                Arg::I32(self.n as i32),
                Arg::I64(self.l0[0]),
                Arg::I64(self.l0[1]),
                Arg::I64(self.kw[0]),
                Arg::I64(self.kw[1]),
                Arg::B(&self.hours),
                Arg::I32(self.nh),
                Arg::I64(self.per),
                Arg::U64(self.step0 + self.steps_done),
                Arg::I32(self.has_cover as i32),
                Arg::B(&self.lrows),
                Arg::I32(self.rec_rows as i32),
            ],
            self.w,
        )?;
        if self.n > 0 && self.lpart >= 2 {
            self.m.launch(
                K_LPIECES,
                &[
                    Arg::B(&self.lacc),
                    Arg::B(&self.lfb),
                    Arg::B(&self.lbb),
                    Arg::B(&self.income),
                    Arg::B(&self.px[self.pc]),
                    Arg::B(&self.py[self.pc]),
                    Arg::B(&self.lh),
                    Arg::B(&self.cnt),
                    Arg::I32(self.w as i32),
                    Arg::I32(self.h as i32),
                    Arg::I32(self.n as i32),
                    Arg::B(&self.alive),
                ],
                self.n,
            )?;
        }
        if self.lpart < 3 {
            return Ok(());
        }
        self.m.launch(K_LADD, &[Arg::B(&self.cells[o]), Arg::B(&self.lh), Arg::B(&self.flags), Arg::I64(self.cn as i64)], self.cn)
    }

    /// Law L8 at the end of the step: heat of cells into the blocks, spreading and loss.
    pub fn enqueue_heat_end(&self) -> Result<(), String> {
        if !self.heat {
            return Ok(());
        }
        let o = 1 - self.cur;
        let (bw, bh) = (self.w >> self.hs, self.h >> self.hs);
        self.m.launch(
            K_HEAT,
            &[
                Arg::B(&self.hb[self.hcur]),
                Arg::B(&self.hb[1 - self.hcur]),
                Arg::B(&self.cells[o]),
                Arg::B(&self.flags),
                Arg::B(&self.cnt),
                Arg::I32(self.w as i32),
                Arg::I32(bw as i32),
                Arg::I32(bh as i32),
                Arg::I32(self.hs),
                Arg::I64(self.hks),
                Arg::I64(self.cn as i64),
            ],
            bw * bh,
        )
    }

    /// Law L9 at the start of the step: the properties of every piece made by the law.
    pub fn enqueue_makeup(&self) -> Result<(), String> {
        if !self.makeup {
            return Ok(());
        }
        self.m.launch(
            K_MAKEUP,
            &[
                Arg::B(&self.alive),
                Arg::B(&self.mk),
                Arg::B(&self.built),
                Arg::B(&self.pr),
                Arg::B(&self.pw),
                Arg::B(&self.ps),
                Arg::B(&self.ppt),
                Arg::B(&self.ppf),
                Arg::B(&self.ppb),
                Arg::B(&self.paf),
                Arg::B(&self.pab),
                Arg::B(&self.kt),
                Arg::B(&self.lopt),
                Arg::B(&self.locap),
                Arg::B(&self.lact),
                Arg::B(&self.flags),
                Arg::I32(self.n as i32),
                Arg::I64(self.wkt),
            ],
            self.n,
        )
    }

    /// Law L10 at the very start of the step: the end of pieces that hold nothing, then division.
    pub fn enqueue_life(&self) -> Result<(), String> {
        if !self.divide {
            return Ok(());
        }
        let c = self.pc;
        let step = self.step0 + self.steps_done;
        self.m.launch(
            K_LREMOVE,
            &[
                Arg::B(&self.alive),
                Arg::B(&self.lact),
                Arg::B(&self.mk),
                Arg::B(&self.built),
                Arg::B(&self.en),
                Arg::B(&self.pools[self.pcur]),
                Arg::B(&self.px[c]),
                Arg::B(&self.py[c]),
                Arg::B(&self.cells[self.cur]),
                Arg::B(&self.codes),
                Arg::B(&self.rstamp),
                Arg::B(&self.flags),
                Arg::B(&self.cnt),
                Arg::I32(self.w as i32),
                Arg::I32(self.h as i32),
                Arg::I32(self.n as i32),
                Arg::I32(self.k as i32),
                Arg::I64(self.cn as i64),
                Arg::U64(step),
                Arg::B(&self.bstat),
                Arg::I32(self.bonds as i32),
                Arg::B(&self.ev),
                Arg::B(&self.evc),
                Arg::I32(self.ev_on as i32),
                Arg::I64(self.ev_places as i64),
            ],
            self.n,
        )?;
        self.m.launch_local(
            K_LSCAN,
            &[
                Arg::B(&self.codes),
                Arg::B(&self.chunk),
                Arg::B(&self.lstat),
                Arg::B(&self.cnt),
                Arg::I32(self.n as i32),
                Arg::I32(self.csz as i32),
                Arg::I32(NCH as i32),
                Arg::I64(self.max_pieces),
                Arg::U64(step),
                Arg::Local(NCH * 4),
                Arg::Local(NCH * 4),
                Arg::Local(NCH * 4),
            ],
            &[NCH],
            &[NCH],
        )?;
        self.m.launch(
            K_LDIVIDE,
            &[
                Arg::B(&self.alive),
                Arg::B(&self.lact),
                Arg::B(&self.codes),
                Arg::B(&self.chunk),
                Arg::B(&self.lstat),
                Arg::B(&self.mk),
                Arg::B(&self.built),
                Arg::B(&self.en),
                Arg::B(&self.kd),
                Arg::B(&self.kt),
                Arg::B(&self.drv),
                Arg::B(&self.income),
                Arg::B(&self.pools[0]),
                Arg::B(&self.pools[1]),
                Arg::I32(self.pcur as i32),
                Arg::B(&self.px[c]),
                Arg::B(&self.py[c]),
                Arg::B(&self.pux[c]),
                Arg::B(&self.puy[c]),
                Arg::B(&self.pqx[c]),
                Arg::B(&self.pqy[c]),
                Arg::B(&self.pqt[c]),
                Arg::B(&self.pax[c]),
                Arg::B(&self.pay[c]),
                Arg::B(&self.pr),
                Arg::B(&self.pw),
                Arg::B(&self.ps),
                Arg::B(&self.ppt),
                Arg::B(&self.ppf),
                Arg::B(&self.ppb),
                Arg::B(&self.paf),
                Arg::B(&self.pab),
                Arg::B(&self.pid),
                Arg::B(&self.lfb),
                Arg::B(&self.lbb),
                Arg::I32(1),
                Arg::B(&self.flags),
                Arg::B(&self.cnt),
                Arg::I32(self.n as i32),
                Arg::I32(self.k as i32),
                Arg::I32(self.csz as i32),
                Arg::I32(NCH as i32),
                Arg::I64(self.wp),
                Arg::U64(step),
                Arg::B(&self.dvr),
                Arg::B(&self.dpar),
                Arg::B(&self.bstat),
                Arg::I32(self.bonds as i32),
                Arg::B(&self.ev),
                Arg::B(&self.evc),
                Arg::I32(self.ev_on as i32),
                Arg::I64(self.ev_places as i64),
            ],
            self.n,
        )?;
        if !self.bonds {
            return Ok(());
        }
        // law L3 with law L10: the bonds of pieces removed or divided in this step (nothing is done in a
        // step in which none was)
        let (bc, bo) = (self.bc.get(), 1 - self.bc.get());
        self.m.launch(
            K_BDIVA,
            &[
                Arg::B(&self.bdat[bc]),
                Arg::B(&self.bcnt[bc]),
                Arg::B(&self.bdat[bo]),
                Arg::B(&self.bcnt[bo]),
                Arg::B(&self.alive),
                Arg::B(&self.rstamp),
                Arg::B(&self.dvr),
                Arg::B(&self.dpar),
                Arg::B(&self.pr),
                Arg::B(&self.pax[c]),
                Arg::B(&self.pay[c]),
                Arg::B(&self.bstat),
                Arg::B(&self.flags),
                Arg::B(&self.cnt),
                Arg::I32(self.bl as i32),
                Arg::I32(self.n as i32),
                Arg::U64(step),
            ],
            self.n,
        )?;
        self.m.launch(
            K_BDIVB,
            &[
                Arg::B(&self.bdat[bc]),
                Arg::B(&self.bcnt[bc]),
                Arg::B(&self.bdat[bo]),
                Arg::B(&self.bcnt[bo]),
                Arg::B(&self.bstat),
                Arg::I32(self.bl as i32),
                Arg::I32(self.n as i32),
                Arg::U64(step),
            ],
            self.n,
        )
    }

    /// Stage R: keep the events of law L10 (each removal, division and refusal) on the device, in
    /// `places` places (the limit, stated: a chunk that would pass it stops the run with an error naming
    /// the step). Nothing is read until `take_events`.
    pub fn enable_events(&mut self, places: usize) -> Result<(), String> {
        if !self.divide {
            return Err("the record of events needs law L10 (division) in the world".into());
        }
        self.ev = self.m.buffer(places.max(1) * EVW * 8)?;
        self.evc = self.m.buffer(16)?;
        self.m.write_i64(&self.evc, &[0, 0])?;
        self.ev_places = places;
        self.ev_on = true;
        self.lrows = self.m.buffer(2 * self.h * 8)?;
        Ok(())
    }

    /// Stage R: `k` steps as `steps`, the last of them also adding up the light that enters each row
    /// (what the engine keeps of its last light pass for depth.tsv).
    pub fn steps_rec(&mut self, k: u64) -> Result<(), String> {
        if k > 1 {
            self.steps(k - 1)?;
        }
        self.rec_rows = self.light;
        if self.light {
            self.m.write_i64(&self.lrows, &vec![0i64; 2 * self.h])?;
        }
        let r = self.step_enqueue();
        self.rec_rows = false;
        r?;
        self.m.finish()
    }

    /// Stage R: the light that entered each row in the last step of `steps_rec`, as the engine's
    /// `light_rows` (two empty lists if the world has no light).
    pub fn take_light_rows(&self) -> Result<[Vec<i64>; 2], String> {
        if !self.light {
            return Ok([Vec::new(), Vec::new()]);
        }
        let mut v = vec![0i64; 2 * self.h];
        self.m.read_i64(&self.lrows, &mut v)?;
        Ok([v[..self.h].to_vec(), v[self.h..].to_vec()])
    }

    /// Stage R: the events since the last call, in the engine's order (by step; in a step the removals
    /// first, then divisions and refusals, each in the order of the piece's number), and the places
    /// emptied. Err, naming the step, if the places were passed.
    pub fn take_events(&self) -> Result<Vec<Event>, String> {
        self.m.finish()?;
        let mut c = [0i64; 2];
        self.m.read_i64(&self.evc, &mut c)?;
        if c[1] != 0 {
            return Err(format!(
                "limit passed: the record of events holds {} places and an event at step {} found none (the places for a chunk's events; nothing was dropped silently, the run is stopped)",
                self.ev_places, c[1] - 1
            ));
        }
        let cnt = c[0] as usize;
        let mut raw = vec![0i64; cnt * EVW];
        if cnt > 0 {
            self.m.read_i64(&self.ev, &mut raw)?;
        }
        self.m.write_i64(&self.evc, &[0, 0])?;
        let mut rows: Vec<&[i64]> = raw.chunks(EVW).collect();
        rows.sort_by_key(|r| (r[1], (r[0] != 0) as i64, r[2]));
        Ok(rows
            .iter()
            .map(|r| match r[0] {
                0 => Event::Remove { step: r[1] as u64, n: r[2] as u64, x: r[5], y: r[6], age: r[3] as u64 },
                1 => Event::Divide { step: r[1] as u64, parent: r[2] as u64, back: r[3] as u64, parent_born: r[4] as u64, x: r[5], y: r[6], bf: r[7], bb: r[8] },
                _ => Event::Refuse { step: r[1] as u64, n: r[2] as u64 },
            })
            .collect())
    }

    /// One step, enqueued, not waited for.
    pub fn step_enqueue(&mut self) -> Result<(), String> {
        self.step_inner(false)
    }

    /// The step with the card waited for after law L10 and after law L9 (timing only: the times
    /// are added to `life_ns`, [make-up, division]).
    pub fn step_timed(&mut self) -> Result<(), String> {
        self.step_inner(true)
    }

    fn step_inner(&mut self, timed: bool) -> Result<(), String> {
        // law L11 part (a) before every other law (the engine's step)
        if timed {
            self.m.finish()?;
            let t = Instant::now();
            let ran = self.circ && (self.step0 + self.steps_done) & ((1u64 << self.nc) - 1) == 0;
            self.enqueue_circ()?;
            self.m.finish()?;
            if ran {
                self.circ_ns += t.elapsed().as_nanos();
                self.circ_n += 1;
            }
        } else {
            self.enqueue_circ()?;
        }
        // laws L10 then L9, before every other law (as the engine's step)
        if timed {
            self.m.finish()?;
            let t = Instant::now();
            self.enqueue_life()?;
            self.m.finish()?;
            self.life_ns[1] += t.elapsed().as_nanos();
            let t = Instant::now();
            self.enqueue_makeup()?;
            self.m.finish()?;
            self.life_ns[0] += t.elapsed().as_nanos();
        } else {
            self.enqueue_life()?;
            self.enqueue_makeup()?;
        }
        if self.moving || self.dynamic {
            self.enqueue_geometry()?;
        }
        self.enqueue_spread()?;
        self.enqueue_digest()?;
        self.enqueue_light()?;
        self.enqueue_exchange()?;
        self.enqueue_chem_cells()?;
        self.enqueue_chem_pieces()?;
        self.enqueue_heat_end()?;
        if timed {
            self.m.finish()?;
            let t = Instant::now();
            self.enqueue_move()?;
            self.m.finish()?;
            self.move_ns += t.elapsed().as_nanos();
        } else {
            self.enqueue_move()?;
        }
        if self.moving {
            self.pc = 1 - self.pc;
        }
        if self.bonds {
            self.bc.set(1 - self.bc.get());
        }
        if self.heat {
            self.hcur = 1 - self.hcur;
        }
        self.cur = 1 - self.cur;
        if self.chem {
            self.pcur = 1 - self.pcur;
        }
        self.steps_done += 1;
        Ok(())
    }

    /// `k` steps; the card is waited for now and then, nothing is moved to the processor.
    pub fn steps(&mut self, k: u64) -> Result<(), String> {
        for i in 0..k {
            self.step_enqueue()?;
            if i % 32 == 31 {
                self.m.finish()?;
            }
        }
        self.m.finish()
    }

    /// The cells, pools (engine order, piece by species) and counters, read once. Err if a fixed
    /// limit was passed.
    pub fn read(&self) -> Result<Out, String> {
        let mut f = [0u32; 4];
        self.m.read_u32(&self.flags, &mut f)?;
        if f[0] & 1 != 0 {
            return Err("limit passed: a cell amount left the range 0 to 2^46".into());
        }
        if f[0] & 2 != 0 {
            return Err("limit passed: a pool left the range 0 to 2^52".into());
        }
        if f[0] & 8 != 0 {
            return Err("limit passed: a product or an amount in the chemistry left its range".into());
        }
        if f[0] & 4 != 0 {
            return Err("limit passed: a product in exchange would not fit in 63 bits".into());
        }
        if f[0] & 256 != 0 {
            return Err(format!("limit passed: a bin of the movement held more than {} pieces", self.capb));
        }
        if f[0] & 512 != 0 {
            return Err(format!("limit passed: a piece had more than {} neighbours in reach", if self.bonds { 128 } else { 64 }));
        }
        if f[0] & 1024 != 0 {
            return Err("limit passed: a contact force product would not fit in 63 bits".into());
        }
        if f[0] & 2048 != 0 {
            return Err("limit passed: the axis of a piece was the zero vector".into());
        }
        if f[0] & 32 != 0 {
            return Err("limit passed: light on a line left the range 0 to 2^46".into());
        }
        if f[0] & 64 != 0 {
            return Err("limit passed: the numbers of the pieces covering one cell reached 65,536".into());
        }
        if f[0] & 128 != 0 {
            return Err("limit passed: the cover of light is longer than its room".into());
        }
        if f[0] & 16 != 0 {
            return Err("limit passed: the heat of a block left the range 0 to 2^60".into());
        }
        if f[0] & 4096 != 0 {
            return Err("limit passed: the built matter times the water of a piece would not fit in 63 bits".into());
        }
        if f[0] & 8192 != 0 {
            return Err("limit passed: a piece divided and no number was free (the limit of pieces)".into());
        }
        let mut cells = vec![0i64; self.k * self.cn];
        self.m.read_i64(&self.cells[self.cur], &mut cells)?;
        if f[0] & 16384 != 0 {
            let mut c = [0i64; 32];
            self.m.read_i64(&self.cnt, &mut c)?;
            return Err(format!(
                "limit passed: piece {} would hold more than {} bonds at step {} (the places for a piece's bonds); nothing was dropped, the run is stopped",
                c[18] & 0xFFFFFFF, self.bl, (c[18] >> 28) - 1
            ));
        }
        let mut c = [0i64; 32];
        self.m.read_i64(&self.cnt, &mut c)?;
        let mut hbv = Vec::new();
        if self.heat {
            hbv = vec![0i64; ((self.w >> self.hs) * (self.h >> self.hs)) as usize];
            self.m.read_i64(&self.hb[self.hcur], &mut hbv)?;
        }
        let mut pools = Vec::new();
        if self.exchange {
            pools = vec![0i64; self.n * self.k];
            self.m.read_i64(&self.pools[self.pcur], &mut pools)?;
        }
        let (mut built, mut en, mut kd) = (Vec::new(), Vec::new(), Vec::new());
        if self.chem && self.n > 0 {
            built = vec![0i64; 3 * self.n];
            self.m.read_i64(&self.built, &mut built)?;
            en = vec![0i64; self.n];
            self.m.read_i64(&self.en, &mut en)?;
            kd = vec![0i64; self.n];
            self.m.read_i64(&self.kd, &mut kd)?;
        }
        let mut mv: Vec<Vec<i64>> = Vec::new();
        if self.moving || self.dynamic {
            let c = self.pc;
            for b in [&self.px[c], &self.py[c], &self.pux[c], &self.puy[c], &self.pqx[c], &self.pqy[c], &self.pqt[c], &self.pax[c], &self.pay[c]] {
                let mut v = vec![0i64; self.n];
                self.m.read_i64(b, &mut v)?;
                mv.push(v);
            }
        }
        let (mut inc, mut lfv, mut lbv) = (Vec::new(), Vec::new(), Vec::new());
        if (self.light || self.dynamic) && self.n > 0 {
            inc = vec![0i64; self.n];
            self.m.read_i64(&self.income, &mut inc)?;
            lfv = vec![0i64; self.n];
            self.m.read_i64(&self.lfb, &mut lfv)?;
            lbv = vec![0i64; self.n];
            self.m.read_i64(&self.lbb, &mut lbv)?;
        }
        Ok(Out { cells, pools, held_cell: c[0] as u64, held_pool: c[1] as u64, scaled: c[2] as u64, light: c[3] + c[7], built, en, kd, hb: hbv, gone: c[4], entered: c[5], left: c[6], income: inc, lf: lfv, lb: lbv, mv, cut: c[8] as u64, cnt: c.to_vec() })
    }

    /// The bonds as the engine holds them: each bond once, from the copy held by its lower piece, the
    /// ends as places among the pieces alive, in the order (lower, higher).
    fn read_bonds(&self, alive: &[u32]) -> Result<Vec<fickle_engine::pieces::Bond>, String> {
        use fickle_engine::pieces::Bond;
        let (n, bl) = (self.n, self.bl);
        let c = self.bc.get();
        let mut cnt = vec![0u32; n.max(1)];
        self.m.read_u32(&self.bcnt[c], &mut cnt)?;
        let mut data = vec![0i64; n * bl * BF];
        self.m.read_i64(&self.bdat[c], &mut data)?;
        let mut place = vec![usize::MAX; n];
        let mut at = 0;
        for s in 0..n {
            if alive[s] != 0 {
                place[s] = at;
                at += 1;
            }
        }
        let mut out = Vec::new();
        for s in 0..n {
            if alive[s] == 0 {
                continue;
            }
            for m in 0..(cnt[s] as usize).min(bl) {
                let e = &data[(s * bl + m) * BF..(s * bl + m + 1) * BF];
                let pk = e[8];
                let (bi, bj) = ((pk & 0xFFF_FFFF) as usize, ((pk >> 28) & 0xFFF_FFFF) as usize);
                if bi != s {
                    continue;
                }
                if bj >= n || alive[bj] == 0 || bi >= bj {
                    return Err(format!("bond of slot {} names slot {} which is not a later piece", bi, bj));
                }
                out.push(Bond {
                    i: place[bi],
                    j: place[bj],
                    pl: [[e[0], e[1], e[2], e[3]], [e[4], e[5], e[6], e[7]]],
                    fi: (pk >> 56) & 1 == 1,
                    fj: (pk >> 57) & 1 == 1,
                });
            }
        }
        out.sort_by_key(|b| (b.i, b.j));
        Ok(out)
    }

    /// The greatest number of bonds any piece held in the run so far (read from the card).
    pub fn max_bonds(&self) -> Result<u32, String> {
        let mut f = [0u32; 4];
        self.m.read_u32(&self.flags, &mut f)?;
        Ok(f[1])
    }

    /// Put new weights on the card (one for each slot), as the engine's schedules of E007 set them.
    pub fn set_weights(&self, w: &[i64]) -> Result<(), String> {
        let mut v = vec![0i64; self.n];
        v[..w.len()].copy_from_slice(w);
        self.m.write_i64(&self.pw, &v)
    }

    /// The world as the engine would hold it after the steps run here.
    pub fn read_world(&self, from: &World) -> Result<World, String> {
        let o = self.read()?;
        if self.dynamic {
            return self.read_world_dyn(from, o);
        }
        let mut out = from.clone();
        out.cells = o.cells;
        if self.exchange {
            out.pools = o.pools;
        }
        if self.chem && self.n > 0 {
            for i in 0..self.n {
                for k in 0..3 {
                    out.chem[i].built[k] = o.built[k * self.n + i];
                }
                out.chem[i].e = o.en[i];
                out.chem[i].kd = o.kd[i];
            }
        }
        if self.chem {
            out.scaled = from.scaled + o.scaled;
            out.light = from.light + o.light;
        }
        if self.light {
            out.entered = from.entered + o.entered;
            out.left = from.left + o.left;
            if self.n > 0 {
                out.lit.resize(self.n, Default::default());
                for i in 0..self.n {
                    out.chem[i].income = o.income[i];
                    out.lit[i].lf = o.lf[i];
                    out.lit[i].lb = o.lb[i];
                }
            }
        }
        if self.heat {
            out.hb = o.hb;
            out.gone = from.gone + o.gone;
        }
        if self.moving {
            for i in 0..self.n {
                let q = &mut out.pieces[i];
                q.x = o.mv[0][i];
                q.y = o.mv[1][i];
                q.ux = o.mv[2][i];
                q.uy = o.mv[3][i];
                q.qx = o.mv[4][i];
                q.qy = o.mv[5][i];
                q.qt = o.mv[6][i];
                q.ax = o.mv[7][i];
                q.ay = o.mv[8][i];
            }
            out.cut_short = from.cut_short + o.cut;
            if self.bonds {
                out.bonds = self.read_bonds(&vec![1u32; self.n])?;
                out.formed = from.formed + o.cnt[15] as u64;
                out.broken = from.broken + o.cnt[16] as u64;
            }
        }
        out.held_cell = from.held_cell + o.held_cell;
        out.held_pool = from.held_pool + o.held_pool;
        out.step = self.step0 + self.steps_done;
        Ok(out)
    }

    /// The world as the engine would hold it, with laws L9 or L10 on: the pieces that are alive,
    /// in the order of their slots (their numbers), everything of a piece read from its slot.
    fn read_world_dyn(&self, from: &World, o: Out) -> Result<World, String> {
        use fickle_engine::chem::Chem;
        use fickle_engine::light::Lit;
        use fickle_engine::makeup::Make;
        use fickle_engine::pieces::Piece;
        let (n, k) = (self.n, self.k);
        let rd = |b: &Buf, len: usize| -> Result<Vec<i64>, String> {
            let mut v = vec![0i64; len];
            self.m.read_i64(b, &mut v)?;
            Ok(v)
        };
        let mut alive = vec![0u32; n.max(1)];
        self.m.read_u32(&self.alive, &mut alive)?;
        let (pr, pw, ps) = (rd(&self.pr, n)?, rd(&self.pw, n)?, rd(&self.ps, n)?);
        let (ppt, ppf, ppb, paf, pab) = (rd(&self.ppt, n)?, rd(&self.ppf, n)?, rd(&self.ppb, n)?, rd(&self.paf, n)?, rd(&self.pab, n)?);
        let kt = rd(&self.kt, n)?;
        let lopt = rd(&self.lopt, 6 * n)?;
        let drv = rd(&self.drv, 12 * n)?;
        let mkv = rd(&self.mk, 10 * n)?;
        let rstamp = rd(&self.rstamp, n)?;
        let mut out = from.clone();
        out.cells = o.cells;
        out.pieces.clear();
        out.chem.clear();
        out.lit.clear();
        out.mk.clear();
        out.pools.clear();
        for s in 0..n {
            if alive[s] == 0 {
                continue;
            }
            out.pieces.push(Piece {
                n: s as u64,
                x: o.mv[0][s],
                y: o.mv[1][s],
                r: pr[s],
                w: pw[s],
                s: ps[s],
                ux: o.mv[2][s],
                uy: o.mv[3][s],
                qx: o.mv[4][s],
                qy: o.mv[5][s],
                ax: o.mv[7][s],
                ay: o.mv[8][s],
                qt: o.mv[6][s],
                af: paf[s],
                ab: pab[s],
                pt: ppt[s] as u16,
                pf: ppf[s] as u16,
                pb: ppb[s] as u16,
            });
            let d = |g: usize| [drv[(g * 3) * n + s], drv[(g * 3 + 1) * n + s], drv[(g * 3 + 2) * n + s]];
            out.chem.push(Chem {
                built: [o.built[s], o.built[n + s], o.built[2 * n + s]],
                e: o.en[s],
                kd: o.kd[s],
                kt: kt[s],
                red: d(0),
                oxi: d(1),
                syn: d(2),
                brk: d(3),
                income: o.income[s],
            });
            let op = |a: usize, b: usize| lopt[(a * 3 + b) * n + s];
            out.lit.push(Lit { opt: [[op(0, 0), op(0, 1), op(0, 2)], [op(1, 0), op(1, 1), op(1, 2)]], lf: o.lf[s], lb: o.lb[s] });
            let f = |i: usize| mkv[i * n + s];
            out.mk.push(Make {
                on: f(0) != 0,
                sw: f(1),
                perm: [f(2), f(3)],
                adh: [f(4), f(5)],
                seal: f(6),
                divide_at: f(7),
                share: f(8),
                born: f(9) as u64,
            });
            out.pools.extend_from_slice(&o.pools[s * k..(s + 1) * k]);
        }
        // the engine's list of free numbers and how it was kept (unsorted between divisions)
        let hw = o.cnt[13] as usize;
        let t = o.cnt[14];
        let mut a: Vec<usize> = Vec::new();
        let mut b: Vec<usize> = Vec::new();
        for s in 0..hw.min(n) {
            if alive[s] == 0 {
                if rstamp[s] <= t { a.push(s) } else { b.push(s) }
            }
        }
        if t > 0 {
            a.sort();
        } else {
            let pos = |s: usize| from.free.iter().position(|f| *f as usize == s).unwrap_or(usize::MAX);
            a.sort_by_key(|s| pos(*s));
        }
        b.sort_by_key(|s| (rstamp[*s], *s));
        out.free = a.iter().chain(b.iter()).map(|s| *s as u64).collect();
        out.divided = from.divided + o.cnt[10] as u64;
        out.refused = from.refused + o.cnt[11] as u64;
        out.removed = from.removed + o.cnt[12] as u64;
        out.scaled = from.scaled + o.scaled;
        out.light = from.light + o.light;
        if self.light {
            out.entered = from.entered + o.entered;
            out.left = from.left + o.left;
        }
        if self.heat {
            out.hb = o.hb;
            out.gone = from.gone + o.gone;
        }
        if self.moving {
            out.cut_short = from.cut_short + o.cut;
        }
        if self.bonds {
            out.bonds = self.read_bonds(&alive)?;
            out.formed = from.formed + o.cnt[15] as u64;
            out.broken = from.broken + o.cnt[16] as u64;
        }
        out.held_cell = from.held_cell + o.held_cell;
        out.held_pool = from.held_pool + o.held_pool;
        out.step = self.step0 + self.steps_done;
        let _ = (self.free0.len(), self.hw0);
        Ok(out)
    }
}

pub(crate) fn fp_of(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &x in b {
        h ^= x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// A run of the card from `w` with its first step ready (for the flow check).
pub(crate) fn card_world_run<'a>(m: &'a Multi, d: &cl::DeviceInfo, w: &World) -> Result<WRun<'a>, String> {
    let r = WRun::new(m, d, w)?;
    r.prepare()?;
    Ok(r)
}

/// The card's world after `steps` steps from `w0`.
pub(crate) fn card_world(m: &Multi, d: &cl::DeviceInfo, wc: &World, w0: &World, steps: u64) -> Result<World, String> {
    let mut r = WRun::new(m, d, wc)?;
    r.prepare()?;
    r.steps(steps)?;
    r.read_world(w0)
}

/// Step by step on both (the card is read back at every step, for diagnosis only): the first
/// step, and the first cell, pool or counter, that differs.
fn diagnose(m: &Multi, d: &cl::DeviceInfo, wc: &World, w0: &World, steps: u64) -> Result<String, String> {
    let mut e = w0.clone();
    let mut r = WRun::new(m, d, wc)?;
    r.prepare()?;
    let (w, n, k) = (w0.params.width as usize, w0.params.width as usize * w0.params.height as usize, w0.params.species as usize);
    for s in 1..=steps {
        e.run(1, 3);
        r.step_enqueue()?;
        r.m.finish()?;
        let c = r.read_world(w0)?;
        if let Some(i) = (0..c.pieces.len().min(e.pieces.len())).find(|&i| c.pieces[i] != e.pieces[i]) {
            return Ok(format!("first difference at step {} piece {}: card {:?} engine {:?}", s, i, c.pieces[i], e.pieces[i]));
        }
        if c.cut_short != e.cut_short {
            return Ok(format!("first difference at step {}: moves cut short card {} engine {}", s, c.cut_short, e.cut_short));
        }
        if let Some(i) = (0..c.lit.len().min(e.lit.len())).find(|&i| c.lit[i] != e.lit[i]) {
            return Ok(format!("first difference at step {} piece {} light: card {:?} engine {:?}", s, i, c.lit[i], e.lit[i]));
        }
        if let Some(i) = (0..c.cells.len()).find(|&i| c.cells[i] != e.cells[i]) {
            return Ok(format!(
                "first difference at step {} species {} cell x {} y {}: card {} engine {}",
                s, i / n, (i % n) % w, (i % n) / w, c.cells[i], e.cells[i]
            ));
        }
        if let Some(i) = (0..c.pools.len().min(e.pools.len())).find(|&i| c.pools[i] != e.pools[i]) {
            return Ok(format!("first difference at step {} pool of piece {} species {}: card {} engine {}", s, i / k, i % k, c.pools[i], e.pools[i]));
        }
        if let Some(i) = (0..c.chem.len().min(e.chem.len())).find(|&i| c.chem[i] != e.chem[i]) {
            return Ok(format!("first difference at step {} piece {} chemistry: card {:?} engine {:?}", s, i, c.chem[i], e.chem[i]));
        }
        if c.held_cell != e.held_cell || c.held_pool != e.held_pool || c.scaled != e.scaled || c.light != e.light {
            return Ok(format!(
                "first difference at step {} in the counters: card {}/{}/{}/{} engine {}/{}/{}/{} (held_cell, held_pool, cut, light)",
                s, c.held_cell, c.held_pool, c.scaled, c.light, e.held_cell, e.held_pool, e.scaled, e.light
            ));
        }
    }
    Ok("no difference found stepwise (the saved bytes differ elsewhere)".into())
}

/// Every case of E009 with no moving piece, and the numbers of steps its test uses. 60 steps
/// (the number of E009 check 15) is added for every case.
fn cases_list() -> Vec<(&'static str, Vec<u64>)> {
    let mut v: Vec<(&'static str, Vec<u64>)> = Vec::new();
    for n in cases::L4_NAMES {
        let mut st: Vec<u64> = match n {
            "sink" | "sink_closed" => continue,
            "wall0" | "wall64" | "wall410" | "wall512" | "wall1024" | "wall_none" => vec![2000],
            "ring0" => vec![500, 2000],
            "ring_gap" | "ring_flat" | "ring64" | "ring410" | "ring_polar" => vec![2000],
            "fill" | "fill_front" | "fill_tight" => vec![4000],
            "fill_two" | "fill_ease" => vec![64],
            "empty" | "empty_small" => vec![1, 8, 64],
            "clump" | "clump_open" => vec![200],
            "clump_loose" | "clump_sealed" => vec![3000],
            "crowd" => vec![10],
            _ => vec![],
        };
        st.push(60);
        st.sort();
        st.dedup();
        v.push((n, st));
    }
    v.push(("fill_ease0", vec![60, 500]));
    v.push(("fill_rate0", vec![60, 500]));
    v
}

/// The cases of E011 and, with law L7 on, of E013 (those whose light is nothing: the light of
/// `lit` and `dim` is law L6, not on the card yet).
fn chem_build(name: &str) -> Result<World, String> {
    if cases::L8_NAMES.contains(&name) {
        cases::l8_build(name)
    } else if cases::NAMES.contains(&name) {
        cases::build(name)
    } else if name == "sink" || name == "sink_closed" {
        cases::l4_build(name)
    } else if cases::L6_NAMES.contains(&name) {
        cases::l6_build(name)
    } else if cases::L7_NAMES.contains(&name) {
        cases::l7_build(name)
    } else {
        cases::l5_build(name)
    }
}

/// Every case of E011 but `sinking` (which moves), the numbers of steps its test uses, and 60.
fn chem_cases_list() -> Vec<(&'static str, Vec<u64>)> {
    let mut v: Vec<(&'static str, Vec<u64>)> = Vec::new();
    for n in cases::L5_NAMES {
        let mut st: Vec<u64> = match n {
            "sinking" => vec![100, 1000],
            "rust" => vec![1, 100, 1000, 10000],
            "persist" => vec![10000],
            "front" => vec![2000],
            "decay" | "decay_small" => vec![10000],
            "light_fed" | "light_starved" | "dark_fed" | "dark_no_oxidant" => vec![5000],
            "flooded" => vec![1000],
            "cycle" => vec![100, 3000],
            _ => vec![],
        };
        st.push(60);
        st.sort();
        st.dedup();
        v.push((n, st));
    }
    // E013 (the longest, 30,000 steps of `full`, is cut to 10,000)
    for n in cases::L7_NAMES {
        let mut st: Vec<u64> = match n {
            "dead" => vec![1, 1000, 3000, 10000],
            "dead_wall" | "dead_rich" => vec![1, 1000, 10000],
            "dead_small" => vec![10000],
            "full" => vec![1, 1000, 3000, 10000],
            "half" => vec![3000],
            "dark" => vec![1000],
            "lit" => vec![1000, 2000, 4000],
            "dim" => vec![1000, 2000],
            _ => vec![],
        };
        st.push(60);
        st.sort();
        st.dedup();
        v.push((n, st));
    }
    // E004 (every case: none has a bond; steps of each test, 32,768 of `slow`, up to 100,000 of
    // `tower8`, 6,000 of `relax` and 20,000 of `wide_heap` are cut to 3,000), E009 `sink` and
    // `sink_closed`, E011 `sinking`
    for n in cases::NAMES {
        let mut st: Vec<u64> = match n {
            "case1" | "case3" | "case5" | "case6" => vec![1],
            "case2" => vec![2000],
            "case4_side" | "case4_vertical" => vec![100, 1124],
            "slow" | "relax" | "wide_heap" | "tower8" => vec![3000],
            _ => vec![],
        };
        st.push(60);
        st.sort();
        st.dedup();
        v.push((n, st));
    }
    v.push(("sink", vec![60, 1500]));
    v.push(("sink_closed", vec![60, 1500]));
    // E012 (direct light only: scatter is off in card and engine)
    for n in cases::L6_NAMES {
        let mut st: Vec<u64> = match n {
            "day" => vec![1, 12, 48, 200],
            "grow" => vec![30, 1000],
            _ => vec![1, 30],
        };
        st.push(60);
        st.sort();
        st.dedup();
        v.push((n, st));
    }
    // E015 (the steps of each test; 4,000 steps of `sun` are cut to 3,000)
    for n in cases::L8_NAMES {
        let mut st: Vec<u64> = match n {
            "still" | "still_one" => vec![10, 100, 1000],
            "still_two" => vec![10, 1000],
            "column" | "column_open" => vec![1, 10, 100, 1000, 3000],
            "sun" | "sun_closed" => vec![100, 1000, 3000],
            "walled" => vec![2000],
            "dead_warm" | "dead_cold" => vec![1, 1000, 2000],
            "rust_warm" | "rust_cold" => vec![1, 100],
            "alive" | "alive_warm" | "alive_cold" | "alive_plain" => vec![1000, 2000],
            _ => vec![],
        };
        st.push(60);
        st.sort();
        st.dedup();
        v.push((n, st));
    }
    v
}

/// The cases of E009, and two more with a species that cannot move: one of ease 0 (exchange does
/// nothing for it) and one of rate 0 (spreading does nothing for it).
fn water_build(name: &str) -> Result<World, String> {
    match name {
        "fill_ease0" => {
            let mut w = cases::l4_build("fill_ease")?;
            w.set_ease(1, 0)?;
            Ok(w)
        }
        "fill_rate0" => {
            let mut w = cases::l4_build("fill_two")?;
            w.params.num[1] = 0;
            Ok(w)
        }
        _ => cases::l4_build(name),
    }
}

pub fn check_device(d: &cl::DeviceInfo) -> Result<bool, String> {
    check_cases(d, "water-check", cases_list(), water_build)
}

pub fn chem_check_device(d: &cl::DeviceInfo) -> Result<bool, String> {
    check_cases(d, "chem-check", chem_cases_list(), chem_build)
}

fn check_cases(d: &cl::DeviceInfo, tag: &str, list_of_cases: Vec<(&'static str, Vec<u64>)>,
               build: fn(&str) -> Result<World, String>) -> Result<bool, String> {
    println!("device {}: {}", d.index, d.name);
    let m = match Multi::new(d, SOURCE, &NAMES) {
        Ok(m) => m,
        Err(e) => {
            println!("{} FAIL program did not build: {}", tag, e);
            return Ok(false);
        }
    };
    let (mut pass, mut fail) = (0u32, 0u32);
    let only: Vec<String> = ONLY.lock().unwrap().clone();
    for (name, steps) in list_of_cases {
        if !only.is_empty() && !only.iter().any(|o| o == name) {
            continue;
        }
        let mut w0 = build(name)?;
        // scattered light is not on the card: engine and card both run with it off
        w0.processes &= !SCATTER;
        let wc = w0.clone();
        let mut ok = true;
        let mut detail = String::new();
        let mut last = String::new();
        for &st in &steps {
            let mut e = w0.clone();
            e.run(st, 3);
            let c = match card_world(&m, d, &wc, &w0, st) {
                Ok(c) => c,
                Err(msg) => {
                    ok = false;
                    detail = format!("steps {}: {}", st, msg);
                    break;
                }
            };
            let (bc, be) = (to_bytes(&c), to_bytes(&e));
            let same = bc == be && c.held_cell == e.held_cell && c.held_pool == e.held_pool && c.scaled == e.scaled && c.light == e.light && c.cut_short == e.cut_short;
            last = format!(
                "held_cell {}/{} held_pool {}/{} cut {}/{} moves_cut_short {}/{} fingerprint {:016x}/{:016x}",
                c.held_cell, e.held_cell, c.held_pool, e.held_pool, c.scaled, e.scaled, c.cut_short, e.cut_short, fp_of(&bc), fp_of(&be)
            );
            if !same {
                ok = false;
                detail = format!("steps {}: {}", st, diagnose(&m, d, &wc, &w0, st)?);
                break;
            }
        }
        let list: Vec<String> = steps.iter().map(|s| s.to_string()).collect();
        println!("{} {} {} steps {} (card/engine) {}{}", tag, if ok { "PASS" } else { "FAIL" }, name, list.join(","), last,
                 if ok { String::new() } else { format!(" ; {}", detail) });
        if ok {
            pass += 1;
        } else {
            fail += 1;
        }
    }
    println!("{} device {} PASS {} FAIL {}", tag, d.index, pass, fail);
    Ok(fail == 0)
}

// ---- stage D: make-up (law L9) and division (law L10) --------------------------------------

type Phase = (u64, fn(&mut World));

struct LifeCase {
    name: String,
    w: World,
    steps: Vec<u64>,
    /// at these numbers of steps (counted from the start) the function changes the world, in the
    /// engine and on the card (the card's world is read back, changed and put on the card again)
    phases: Vec<Phase>,
}

fn stop_dividing(w: &mut World) {
    for m in w.mk.iter_mut() {
        m.divide_at = 0;
    }
}

fn with_move(mut w: World, adh: i64) -> World {
    for m in w.mk.iter_mut() {
        m.adh = [adh, adh];
    }
    w.processes |= MOVE;
    w
}

/// A piece like piece 0 of `w` (its chemistry, pools and drives), with `built` matter, the amount
/// at which it divides and the share of the front daughter.
fn add_like(w: &mut World, x: i64, y: i64, built: [i64; 3], divide_at: i64, share: i64) -> usize {
    use fickle_engine::makeup::ONE as MONE;
    let n = w.add_made(x, y, built, MONE, [MONE; 2], [MONE; 2], 0, 0, -fickle_engine::pieces::Q).unwrap();
    let k = w.params.species as usize;
    w.chem[n] = w.chem[0];
    w.chem[n].built = built;
    w.mk[n] = w.mk[0];
    w.mk[n].divide_at = divide_at;
    w.mk[n].share = share;
    for s in 0..k {
        w.pools[n * k + s] = w.pools[s];
    }
    n
}

/// Twelve pieces of `again`'s make (the even ones empty, so removed in the first step, the odd ones
/// dividing with shares of a quarter, a half and three quarters), 5 cells apart across a world of
/// 24 by 24 cells, with the limit of pieces `limit`.
fn mixed(limit: usize, divide_at: i64) -> World {
    let g = 100_000_000_000i64;
    let mut w = cases::l10_build("again").unwrap();
    w.mk[0].divide_at = divide_at;
    w.pieces[0].x = 2 * CELL;
    w.pieces[0].y = 2 * CELL;
    for i in 1..12usize {
        let (x, y) = ((2 + 4 * (i % 5) as i64) * CELL, (2 + 4 * (i / 5) as i64) * CELL);
        let empty = i % 2 == 0;
        let built = if empty { [0; 3] } else { [g, g / 2 + i as i64 * 1_000_000_000, g / 4] };
        add_like(&mut w, x, y, built, if empty { 0 } else { divide_at }, [256, 512, 768][i % 3]);
    }
    w.max_pieces = limit;
    w
}

fn kill_a(w: &mut World) {
    for i in [2usize, 7] {
        if i < w.chem.len() {
            w.chem[i].built = [0; 3];
        }
    }
}

fn kill_b(w: &mut World) {
    for i in [0usize, 5, 9] {
        if i < w.chem.len() {
            w.chem[i].built = [0; 3];
        }
    }
}

fn life_cases() -> Vec<LifeCase> {
    use fickle_engine::makeup::ONE as MONE;
    let mut v: Vec<LifeCase> = Vec::new();
    let mut push = |name: &str, w: World, steps: &[u64], phases: Vec<Phase>| {
        let mut st = steps.to_vec();
        st.sort();
        st.dedup();
        v.push(LifeCase { name: name.to_string(), w, steps: st, phases });
    };
    // E016: the eight cases, at the steps of its tests and at 60
    for name in cases::L9_NAMES {
        let steps: &[u64] = match name {
            "husk" | "speck" => &[1, 60, 300],
            _ => &[1, 60, 80, 300, 1000, 2000],
        };
        push(name, cases::l9_build(name).unwrap(), steps, vec![]);
    }
    // E017: the seven cases
    for name in cases::L10_NAMES {
        let steps: &[u64] = match name {
            "tiny" => &[1, 5, 60, 300],
            "again" => &[1, 2, 6, 60, 300],
            "growing" => &[60, 1000, 1500, 1600, 2000],
            _ => &[1, 2, 60, 300],
        };
        push(name, cases::l10_build(name).unwrap(), steps, vec![]);
    }
    // E018: halves and quarter with movement on, adhesion 0, the drive switched off after step 1
    for name in ["halves", "quarter", "sideways"] {
        push(&format!("{}_move", name), with_move(cases::l10_build(name).unwrap(), 0), &[1, 2, 3, 4, 5, 20, 60], vec![(1, stop_dividing)]);
    }
    // pieces that keep dividing while they move (the numbers of the back daughters, with movement)
    push("again_move", with_move(cases::l10_build("again").unwrap(), 0), &[1, 6, 60], vec![]);
    // D3: a world at its limit of pieces
    for limit in 1..=5usize {
        let mut w = cases::l10_build("again").unwrap();
        w.max_pieces = limit;
        push(&format!("again_limit{}", limit), w, &[10, 60], vec![]);
    }
    {
        let mut w = cases::l10_build("halves").unwrap();
        w.max_pieces = 100;
        push("halves_limit100", w, &[1, 10, 60], vec![]);
        let mut w = cases::l10_build("again").unwrap();
        w.max_pieces = 7;
        push("again_move_limit7", with_move(w, 0), &[10, 60], vec![]);
    }
    // D3: pieces removed and pieces divided in the same step (E017 check 5, second part)
    {
        let mut v2 = cases::l10_build("empty").unwrap();
        let h = cases::l10_build("halves").unwrap();
        let n = v2.add_made(12 * CELL, 6 * CELL, [1_000_000_000_000, 0, 0], MONE, [MONE; 2], [MONE; 2], 0, 0, -fickle_engine::pieces::Q).unwrap();
        v2.chem[n] = h.chem[0];
        v2.mk[n] = h.mk[0];
        let kk = v2.params.species as usize;
        for s in 0..kk {
            v2.pools[n * kk + s] = h.pools[s];
        }
        v2.pieces[n].y = 12 * CELL;
        v2.chem[n].built = [1_000_000_000_000 / 10; 3];
        push("empty_second", v2, &[1, 2, 60], vec![]);
    }
    // D3: five empty pieces among seven that divide, in a world at 16 pieces, and with no limit
    push("mixed_limit16", mixed(16, 10_000_000_000), &[1, 2, 3, 5, 20, 60], vec![]);
    push("mixed_free", mixed(65536, 100_000_000_000), &[1, 2, 3, 10, 60, 300], vec![]);
    // D3: pieces made empty later, in two steps (removals in two steps, the list of free numbers kept
    // unsorted between divisions)
    push("late_kill", mixed(65536, 100_000_000_000), &[4, 5, 8, 9, 30, 60], vec![(3, kill_a), (7, kill_b)]);
    push("late_kill_limit", mixed(24, 10_000_000_000), &[4, 8, 30], vec![(3, kill_a), (7, kill_b)]);
    // movement with divisions and removals together
    push("mixed_move", with_move(mixed(65536, 150_000_000_000), 0), &[1, 5, 60], vec![]);
    push("mixed_move_limit", with_move(mixed(20, 10_000_000_000), 0), &[1, 5, 60], vec![]);
    v
}

/// The engine's world and the card's after `st` steps from `w0`, the phases applied to both.
fn phased(m: &Multi, d: &cl::DeviceInfo, w0: &World, st: u64, phases: &[Phase]) -> Result<(World, World), String> {
    let mut e = w0.clone();
    let mut c = w0.clone();
    let mut done = 0u64;
    for (at, f) in phases {
        if *at >= st {
            continue;
        }
        e.run(*at - done, 3);
        c = card_world(m, d, &c, &c, *at - done)?;
        f(&mut e);
        f(&mut c);
        done = *at;
    }
    e.run(st - done, 3);
    let c = card_world(m, d, &c, &c, st - done)?;
    Ok((e, c))
}

pub fn life_check_device(d: &cl::DeviceInfo) -> Result<bool, String> {
    println!("device {}: life-check", d.index);
    let m = match Multi::new(d, SOURCE, &NAMES) {
        Ok(m) => m,
        Err(e) => {
            println!("life-check FAIL program did not build: {}", e);
            return Ok(false);
        }
    };
    let (mut pass, mut fail) = (0u32, 0u32);
    let only: Vec<String> = ONLY.lock().unwrap().clone();
    for case in life_cases() {
        if !only.is_empty() && !only.iter().any(|o| *o == case.name) {
            continue;
        }
        let mut w0 = case.w.clone();
        w0.processes &= !SCATTER;
        if let Some((kt, kd, kl)) = *KCONST.lock().unwrap() {
            w0.set_constants(kt, kd, kl)?;
        }
        let mut ok = true;
        let mut detail = String::new();
        let mut last = String::new();
        for &st in &case.steps {
            let res = phased(&m, d, &w0, st, &case.phases).and_then(|(e, c1)| phased(&m, d, &w0, st, &case.phases).map(|(_, c2)| (e, c1, c2)));
            let (e, c1, c2) = match res {
                Ok(t) => t,
                Err(msg) => {
                    ok = false;
                    detail = format!("steps {}: {}", st, msg);
                    break;
                }
            };
            let (b1, b2, be) = (to_bytes(&c1), to_bytes(&c2), to_bytes(&e));
            let eq = |c: &World, bc: &Vec<u8>| bc == &be && c.held_cell == e.held_cell && c.held_pool == e.held_pool && c.scaled == e.scaled && c.light == e.light && c.cut_short == e.cut_short
                && (c.divided, c.refused, c.removed, c.free.clone(), c.pieces.len()) == (e.divided, e.refused, e.removed, e.free.clone(), e.pieces.len());
            last = format!(
                "pieces {}/{} divided {}/{} refused {}/{} removed {}/{} cut {}/{} fingerprint {:016x}/{:016x}/{:016x}",
                c1.pieces.len(), e.pieces.len(), c1.divided, e.divided, c1.refused, e.refused, c1.removed, e.removed, c1.cut_short, e.cut_short, fp_of(&b1), fp_of(&b2), fp_of(&be)
            );
            if !(eq(&c1, &b1) && eq(&c2, &b2) && b1 == b2) {
                ok = false;
                detail = format!("steps {}: {}", st, first_part_differing(&c1, &e).unwrap_or_else(|| "bytes differ in a part not listed (free numbers, mk, counters)".into()));
                if case.phases.is_empty() && st <= 400 {
                    detail.push_str(&format!(" ; {}", diagnose(&m, d, &w0, &w0, st)?));
                }
                break;
            }
        }
        let list: Vec<String> = case.steps.iter().map(|s| s.to_string()).collect();
        println!("life-check {} {} steps {} (card/card again/engine) {}{}", if ok { "PASS" } else { "FAIL" }, case.name, list.join(","), last,
                 if ok { String::new() } else { format!(" ; {}", detail) });
        if ok {
            pass += 1;
        } else {
            fail += 1;
        }
    }
    println!("life-check device {} PASS {} FAIL {}", d.index, pass, fail);
    Ok(fail == 0)
}

// ---- speed -------------------------------------------------------------------------------

pub fn bench(d: &cl::DeviceInfo, pieces: usize, species: usize, steps: u64) -> Result<(), String> {
    let mut w = cases::heap_water(pieces, species);
    w.processes = SPREAD | OBSTRUCT | EXCHANGE; // the pieces are held still
    println!(
        "world {} x {} cells, {} species, {} pieces, passage 410, permeability 1024, pieces held still where the heap starts",
        w.params.width, w.params.height, species, pieces
    );
    // the engine, 6 threads, same session
    let mut e = w.clone();
    let t = Instant::now();
    e.run(steps, 6);
    let ens = t.elapsed().as_nanos().max(1);
    println!("engine threads 6 steps {} steps_per_second {:.3}", steps, steps as f64 * 1e9 / ens as f64);

    let m = Multi::new(d, SOURCE, &NAMES)?;
    {
        let mut wr = WRun::new(&m, d, &w)?;
        wr.prepare()?;
        wr.steps(20)?;
    }
    println!("card warmed up: 20 untimed steps run before the timed ones");
    let mut r = WRun::new(&m, d, &w)?;
    let t = Instant::now();
    r.prepare()?;
    let prep_ns = t.elapsed().as_nanos().max(1);
    let t = Instant::now();
    r.steps(steps)?;
    let ns = t.elapsed().as_nanos().max(1);
    let t = Instant::now();
    let back = r.read_world(&w)?;
    let read_ms = t.elapsed().as_secs_f64() * 1000.0;
    let same = to_bytes(&back) == to_bytes(&e) && back.held_cell == e.held_cell && back.held_pool == e.held_pool;
    println!(
        "device {} steps {} steps_per_second {:.3} ms_per_step {:.3} factors_and_places_once_ms {:.3} read_back_ms {:.1} equals_engine {} held_cell {} held_pool {}",
        d.index, steps, steps as f64 * 1e9 / ns as f64, ns as f64 / 1e6 / steps as f64, prep_ns as f64 / 1e6, read_ms, same,
        back.held_cell, back.held_pool
    );
    drop(r);

    // the share of a step: spreading alone, then the factors and places repeated
    let mut rs = WRun::new(&m, d, &w)?;
    rs.exchange = false;
    rs.prepare()?;
    let t = Instant::now();
    rs.steps(steps)?;
    let sns = t.elapsed().as_nanos().max(1);
    drop(rs);
    let rf = WRun::new(&m, d, &w)?;
    rf.prepare()?;
    let t = Instant::now();
    for i in 0..steps {
        rf.enqueue_factors()?;
        if i % 32 == 31 {
            m.finish()?;
        }
    }
    m.finish()?;
    let fns = t.elapsed().as_nanos().max(1);
    let t = Instant::now();
    for i in 0..steps {
        rf.enqueue_places()?;
        if i % 32 == 31 {
            m.finish()?;
        }
    }
    m.finish()?;
    let pns = t.elapsed().as_nanos().max(1);
    let per = |x: u128| x as f64 / 1e6 / steps as f64;
    let ex_ns = ns.saturating_sub(sns);
    let total = ns + prep_ns;
    let pc = |x: u128| 100.0 * x as f64 / total as f64;
    println!(
        "device {} share_percent_of_run spreading {:.1} exchange {:.1} factors_and_places_once {:.1}",
        d.index, pc(sns), pc(ex_ns), pc(prep_ns)
    );
    println!(
        "device {} ms_per_step spreading {:.3} exchange {:.3} (full step minus spreading); if the pieces moved, per step: factors {:.3} places {:.3}",
        d.index, per(sns), per(ex_ns), per(fns), per(pns)
    );
    let _ = CELL;
    Ok(())
}

/// The heap world of `fe bench-pieces --heap --exchange --chemistry`, pieces held still.
/// The size of the world apart from the number of pieces: `width` and `depth` in cells (0: the
/// world of `heap_chem`), pieces `scatter`ed evenly through the top 280 rows, `digest` (law L7) on.
pub struct BenchWorld {
    pub width: usize,
    pub depth: usize,
    pub scatter: bool,
    pub digest: bool,
    pub light: bool,
    pub heat: bool,
    pub mv: bool,
    /// stage D: every piece made as the case `growing` makes its piece (laws L9 and L10 on)
    pub grow: bool,
    /// stage E: the full flow of law L11 (`cw 250, cd 256, cs 16, cq 17, nc 4`) on
    pub flow: bool,
    /// stage F: the adhesion of both halves of every piece made by `grow` (0 for none)
    pub adh: i64,
}

/// The world of `chem_bench`, made here and also given to the engine as a clone.
fn bench_world(pieces: usize, species: usize, bw: &BenchWorld) -> Result<World, String> {
    let mut w = cases::heap_chem(pieces, species);
    if bw.width > 0 {
        let (wc, hc) = (bw.width, bw.depth);
        let old_h = w.params.height as i64;
        let (old_wc, k) = (w.params.width as usize, species);
        if bw.scatter {
            // a lattice through the top rows: no two pieces overlap (the spacing is at least 4 cells)
            let rows_h = (hc.min(280)) as f64;
            let cols = ((pieces as f64 * wc as f64 / rows_h).sqrt().ceil() as usize).max(1);
            let rows = (pieces + cols - 1) / cols;
            let (dx, dy) = (wc as i64 * CELL / cols as i64, hc.min(280) as i64 * CELL / rows as i64);
            if dx < 4 * CELL || dy < 4 * CELL {
                return Err(format!("{} pieces do not fit in {} x {} cells without overlap", pieces, wc, hc.min(280)));
            }
            for (i, p) in w.pieces.iter_mut().enumerate() {
                let (c, r) = ((i % cols) as i64, (i / cols) as i64);
                p.x = c * dx + dx / 2;
                p.y = r * dy + dy / 2;
            }
        } else {
            if wc < old_wc {
                return Err("the heap needs a width of at least the heap's".into());
            }
            let shift = hc as i64 - old_h;
            if shift < 0 {
                return Err("the heap is deeper than the world".into());
            }
            for p in w.pieces.iter_mut() {
                p.y += shift * CELL;
            }
        }
        w.params.width = wc as u32;
        w.params.height = hc as u32;
        w.cells = vec![cases::BIG; wc * hc * k];
    }
    w.processes = SPREAD | OBSTRUCT | EXCHANGE | CHEMISTRY | if bw.digest { DIGEST } else { 0 }; // pieces held still
    if bw.mv {
        // pieces free to move from where they are put (weight W0 as the heap worlds give them)
        w.processes |= MOVE;
    }
    if bw.light {
        // as `heap_light`, direct light only (scatter off)
        w.processes |= LIGHT;
        w.lit.resize(w.pieces.len(), Default::default());
        for l in w.lit.iter_mut() {
            l.opt = [[48, 8, 16]; 2];
        }
        w.l0 = [cases::BIG, cases::BIG];
    }
    if bw.heat {
        // as `fe bench-pieces --heat`: the largest blocks (up to 8 by 8) the world is whole in, loss 16, rates not changed
        let (wc, hc) = (w.params.width as usize, w.params.height as usize);
        let hs = [3u32, 2, 1, 0].into_iter().find(|h| wc % (1 << h) == 0 && hc % (1 << h) == 0).unwrap();
        w.enable_heat(hs)?;
        w.ks = 16;
        w.tds = 0;
    }
    if bw.grow {
        // E014 stage D (D4): every piece as `growing` of E017 makes its piece: built matter of a
        // hundred thousand million of each element, normal water, the drives to reduce and to
        // build 128, no store, divides at 315 thousand million with half to each daughter; the
        // water and the light as in that case. Adhesion 0 (bonds are not on the card).
        use fickle_engine::makeup::{derive, Make, ONE as MONE};
        let g = 100_000_000_000i64;
        let k = w.params.species as usize;
        w.processes |= MAKEUP | DIVIDE;
        let d = derive([g; 3], MONE, [MONE; 2], [bw.adh, bw.adh], 0);
        let n = w.pieces.len();
        w.mk = vec![Make { on: true, sw: MONE, perm: [MONE; 2], adh: [bw.adh, bw.adh], seal: 0, divide_at: 315 * 10i64.pow(9), share: 512, born: 0 }; n];
        for i in 0..n {
            let q = &mut w.pieces[i];
            q.r = d.r;
            q.w = d.w;
            q.s = d.s;
            q.pt = d.pt as u16;
            q.pf = d.pf as u16;
            q.pb = d.pb as u16;
            q.af = d.af;
            q.ab = d.ab;
            q.ax = 0;
            q.ay = -fickle_engine::pieces::Q;
            let c = &mut w.chem[i];
            *c = Default::default();
            c.built = [g; 3];
            c.kt = d.kt;
            c.red = [128; 3];
            c.syn = [128; 3];
            w.lit[i].opt = d.opt;
        }
        let cn = (w.params.width * w.params.height) as usize;
        for s in 0..k {
            let v = if s == 0 || s == 2 || s == 4 { cases::BIG } else { 0 };
            for c in 0..cn {
                w.cells[s * cn + c] = v;
            }
        }
        if bw.light {
            w.l0 = [4 * cases::BIG, 4 * cases::BIG];
            w.kw = [8, 4];
        }
    }
    if bw.flow {
        // E014 stage E: the full flow of law L11 (a 250 by 256 roll, an even number across the world)
        let f = cases::L11_FULL;
        w.set_circulation(f[0], f[1], f[2], f[3], f[4])?;
        w.processes |= CIRCULATE;
    }
    Ok(w)
}

pub fn chem_bench(d: &cl::DeviceInfo, pieces: usize, species: usize, steps: u64, bw: &BenchWorld) -> Result<(), String> {
    let w = bench_world(pieces, species, bw)?;
    println!(
        "world {} x {} cells, {} species, {} pieces ({}), passage 410, permeability 1024, chemistry on{}{}{}, pieces held still unless --move",
        w.params.width, w.params.height, species, pieces, if bw.scatter { "scattered through the top 280 rows" } else { "in a heap" },
        if bw.digest { ", self-digestion on" } else { "" },
        if bw.light { ", direct light on (scatter off)" } else { "" },
        if bw.heat { format!(", heat on (blocks of {} cells a side, loss 16)", 1u32 << w.hs) } else { String::new() }
    );
    if bw.mv {
        println!("pieces free to move (law L2 on)");
    }
    let mut e = w.clone();
    let t = Instant::now();
    e.run(steps, 6);
    let ens = t.elapsed().as_nanos().max(1);
    println!("engine threads 6 steps {} steps_per_second {:.3}", steps, steps as f64 * 1e9 / ens as f64);

    let m = Multi::new(d, SOURCE, &NAMES)?;
    {
        let mut wr = WRun::new(&m, d, &w)?;
        wr.prepare()?;
        wr.steps(20)?;
    }
    println!("card warmed up: 20 untimed steps run before the timed ones");
    let before = cl::ALLOC.load(std::sync::atomic::Ordering::Relaxed);
    let mut r = WRun::new(&m, d, &w)?;
    let mem = cl::ALLOC.load(std::sync::atomic::Ordering::Relaxed) - before;
    println!("memory: buffers of the run on the card {:.1} MiB (cells, pools, pieces, bins, cover, heat; not the program or driver)", mem as f64 / 1048576.0);
    r.prepare()?;
    let t = Instant::now();
    r.steps(steps)?;
    let ns = t.elapsed().as_nanos().max(1);
    let t = Instant::now();
    let back = r.read_world(&w)?;
    let read_ms = t.elapsed().as_secs_f64() * 1000.0;
    let same = to_bytes(&back) == to_bytes(&e)
        && back.held_cell == e.held_cell
        && back.held_pool == e.held_pool
        && back.scaled == e.scaled
        && back.light == e.light
        && back.cut_short == e.cut_short;
    println!(
        "device {} steps {} steps_per_second {:.3} ms_per_step {:.3} read_back_ms {:.1} equals_engine {} held_cell {} held_pool {} cut {} moves_cut_short {}",
        d.index, steps, steps as f64 * 1e9 / ns as f64, ns as f64 / 1e6 / steps as f64, read_ms, same, back.held_cell,
        back.held_pool, back.scaled, back.cut_short
    );
    drop(r);
    // cumulative runs, each adding one part to the one before; the last is the run above
    // (exchange, cells, digest, light lines, light pieces, light heat, pieces, heat)
    struct Cfg {
        label: &'static str,
        ex: bool,
        cc: bool,
        dg: bool,
        lp: u8,
        cp: bool,
        ht: bool,
        mv: bool,
    }
    let mut cfgs = vec![
        Cfg { label: "spreading", ex: false, cc: false, dg: false, lp: 0, cp: false, ht: false, mv: false },
        Cfg { label: "exchange", ex: true, cc: false, dg: false, lp: 0, cp: false, ht: false, mv: false },
        Cfg { label: "chemistry_cells", ex: true, cc: true, dg: false, lp: 0, cp: false, ht: false, mv: false },
    ];
    if bw.digest {
        cfgs.push(Cfg { label: "digest", ex: true, cc: true, dg: true, lp: 0, cp: false, ht: false, mv: false });
    }
    if bw.light {
        cfgs.push(Cfg { label: "light_lines", ex: true, cc: true, dg: true, lp: 1, cp: false, ht: false, mv: false });
        cfgs.push(Cfg { label: "light_pieces", ex: true, cc: true, dg: true, lp: 2, cp: false, ht: false, mv: false });
        cfgs.push(Cfg { label: "light_add", ex: true, cc: true, dg: true, lp: 3, cp: false, ht: false, mv: false });
    }
    cfgs.push(Cfg { label: "chemistry_pieces", ex: true, cc: true, dg: true, lp: if bw.light { 3 } else { 0 }, cp: true, ht: false, mv: false });
    if bw.heat {
        cfgs.push(Cfg { label: "heat", ex: true, cc: true, dg: true, lp: if bw.light { 3 } else { 0 }, cp: true, ht: true, mv: false });
    }
    if bw.mv {
        cfgs.push(Cfg { label: "movement_with_geometry_each_step", ex: true, cc: true, dg: true, lp: if bw.light { 3 } else { 0 }, cp: true, ht: bw.heat, mv: true });
    }
    let mut times: Vec<u128> = Vec::new();
    let mut cover_ms = 0.0;
    for c in &cfgs {
        let mut rr = WRun::new(&m, d, &w)?;
        rr.exchange = c.ex;
        rr.chem_cells_on = c.cc;
        rr.digest_on = c.dg && rr.digest;
        rr.light = c.lp > 0 && rr.light;
        rr.lpart = c.lp;
        rr.chem_pieces_on = c.cp && rr.chem;
        rr.heat = c.ht && rr.heat;
        rr.moving = c.mv && rr.moving;
        let t0 = Instant::now();
        rr.prepare()?;
        if c.label == "light_lines" {
            cover_ms = t0.elapsed().as_secs_f64() * 1000.0;
        }
        let t = Instant::now();
        rr.steps(steps)?;
        times.push(t.elapsed().as_nanos().max(1));
    }
    let per = |x: u128| x as f64 / 1e6 / steps as f64;
    let pc = |x: u128| 100.0 * x as f64 / ns as f64;
    let mut line = format!("device {} ms_per_step", d.index);
    let mut share = format!("device {} share_percent", d.index);
    for (i, c) in cfgs.iter().enumerate() {
        let prev = if i == 0 { 0 } else { times[i - 1] };
        let diff = times[i].saturating_sub(prev);
        line.push_str(&format!(" {} {:.3}", c.label, per(diff)));
        share.push_str(&format!(" {} {:.1}", c.label, pc(diff)));
    }
    println!("{} (differences of cumulative runs)", line);
    println!("{}", share);
    if bw.light {
        println!("device {} light cover made once at the start (count, sort, list, sums; with the other set-up): {:.3} ms", d.index, cover_ms);
    }
    Ok(())
}

/// E014 check 5: the engine's world after `steps` steps once, then the card's, `times` times in
/// this run of the program (a fresh run each time): every fingerprint, and whether all are the
/// engine's.
pub fn chem_repeat(d: &cl::DeviceInfo, pieces: usize, species: usize, steps: u64, times: usize, bw: &BenchWorld) -> Result<bool, String> {
    let w = bench_world(pieces, species, bw)?;
    println!("world {} x {} cells, {} species, {} pieces, {} steps, {} runs of the card in this program", w.params.width, w.params.height, species, pieces, steps, times);
    let mut e = w.clone();
    e.run(steps, 6);
    let be = to_bytes(&e);
    let fe_ = fp_of(&be);
    println!("engine fingerprint {:016x} moves_cut_short {}", fe_, e.cut_short);
    let m = Multi::new(d, SOURCE, &NAMES)?;
    let mut all = true;
    let mut seen: Vec<u64> = Vec::new();
    for t in 1..=times {
        let mut r = WRun::new(&m, d, &w)?;
        r.prepare()?;
        r.steps(steps)?;
        let back = r.read_world(&w)?;
        let bc = to_bytes(&back);
        let same = bc == be && back.held_cell == e.held_cell && back.held_pool == e.held_pool && back.scaled == e.scaled && back.light == e.light && back.cut_short == e.cut_short;
        println!("device {} run {} fingerprint {:016x} equals_engine {} moves_cut_short {}", d.index, t, fp_of(&bc), same, back.cut_short);
        all &= same;
        seen.push(fp_of(&bc));
    }
    seen.dedup();
    println!("device {} one fingerprint throughout {} equal to the engine's {}", d.index, seen.len() == 1, all);
    Ok(all)
}

/// E014 stage D, check D4 (and its measurements): the world of `bench_world` with laws L9 and L10 on
/// (`--grow`), run for `steps` steps by the engine (once, 6 threads, unless `expect` gives its
/// fingerprint and number of pieces from an earlier run) and `times` times by the card. Steps a second
/// over the first and the last 200 steps; whether anything was read from or written to the card
/// between the first step and the last (D5); with `timing` also the milliseconds of the make-up and
/// of division (a run of its own, the card waited for around the two).
pub fn life_run(d: &cl::DeviceInfo, pieces: usize, species: usize, steps: u64, times: usize, bw: &BenchWorld,
                expect: Option<(u64, usize)>, timing: bool) -> Result<bool, String> {
    use std::sync::atomic::Ordering::Relaxed;
    let w = bench_world(pieces, species, bw)?;
    println!("world {} x {} cells, {} species, {} pieces at the start, {} steps, {} runs of the card in this program", w.params.width, w.params.height, species, w.pieces.len(), steps, times);
    let seg = 200u64.min(steps / 2).max(1);
    let (efp, epieces, ebytes): (u64, usize, Option<Vec<u8>>) = match expect {
        Some((fp, np)) => {
            println!("engine fingerprint {:016x} pieces at the end {} (given, from an earlier run)", fp, np);
            (fp, np, None)
        }
        None => {
            let mut e = w.clone();
            let t = Instant::now();
            e.run(seg, 6);
            let a = t.elapsed().as_secs_f64();
            e.run(steps - 2 * seg, 6);
            let t = Instant::now();
            e.run(seg, 6);
            let b = t.elapsed().as_secs_f64();
            let be = to_bytes(&e);
            println!(
                "engine threads 6 pieces at the end {} divided {} refused {} removed {} moves_cut_short {} bonds {} formed {} broken {} steps_per_second first {} {:.3} last {} {:.3} fingerprint {:016x}",
                e.pieces.len(), e.divided, e.refused, e.removed, e.cut_short, e.bonds.len(), e.formed, e.broken, seg, seg as f64 / a, seg, seg as f64 / b, fp_of(&be)
            );
            (fp_of(&be), e.pieces.len(), Some(be))
        }
    };
    let m = Multi::new(d, SOURCE, &NAMES)?;
    {
        let mut wr = WRun::new(&m, d, &w)?;
        wr.prepare()?;
        wr.steps(20)?;
    }
    println!("card warmed up: 20 untimed steps run before the timed ones");
    let mut all = true;
    let mut seen: Vec<u64> = Vec::new();
    for t in 1..=times {
        let mut r = WRun::new(&m, d, &w)?;
        r.prepare()?;
        let (rb0, wb0) = (cl::READ_BYTES.load(Relaxed), cl::WRITE_BYTES.load(Relaxed));
        let t1 = Instant::now();
        r.steps(seg)?;
        let a = t1.elapsed().as_secs_f64();
        r.steps(steps - 2 * seg)?;
        let t2 = Instant::now();
        r.steps(seg)?;
        let b = t2.elapsed().as_secs_f64();
        let (rb1, wb1) = (cl::READ_BYTES.load(Relaxed), cl::WRITE_BYTES.load(Relaxed));
        let back = r.read_world(&w)?;
        let bc = to_bytes(&back);
        let fp = fp_of(&bc);
        let same = fp == efp && back.pieces.len() == epieces && ebytes.as_ref().map_or(true, |x| *x == bc);
        let maxb = if r.bonds { r.max_bonds()? } else { 0 };
        println!(
            "device {} run {} fingerprint {:016x} pieces {} equals_engine {} steps_per_second first {} {:.3} last {} {:.3} divided {} refused {} removed {} moves_cut_short {} bonds {} formed {} broken {} max_bonds_on_one_piece {} bytes_read_during_run {} bytes_written_during_run {}",
            d.index, t, fp, back.pieces.len(), same, seg, seg as f64 / a, seg, seg as f64 / b, back.divided, back.refused, back.removed, back.cut_short, back.bonds.len(), back.formed, back.broken, maxb, rb1 - rb0, wb1 - wb0
        );
        all &= same && rb1 == rb0 && wb1 == wb0;
        seen.push(fp);
    }
    seen.dedup();
    println!("device {} one fingerprint throughout {} ; all equal to the engine's and nothing read or written during runs {}", d.index, seen.len() == 1, all);
    if timing {
        let mut r = WRun::new(&m, d, &w)?;
        r.prepare()?;
        let mut snap = [[0u128; 2]; 2];
        for i in 0..steps {
            if i == seg {
                snap[0] = r.life_ns;
            }
            if i == steps - seg {
                snap[1] = r.life_ns;
            }
            r.step_timed()?;
        }
        let tot = r.life_ns;
        let first = snap[0];
        let last = [tot[0] - snap[1][0], tot[1] - snap[1][1]];
        let ms = |x: u128, n: u64| x as f64 / 1e6 / n as f64;
        println!(
            "device {} ms_per_step (the card waited for around each; includes that wait) makeup: whole run {:.3} first {} {:.3} last {} {:.3}; division: whole run {:.3} first {} {:.3} last {} {:.3}",
            d.index, ms(tot[0], steps), seg, ms(first[0], seg), seg, ms(last[0], seg), ms(tot[1], steps), seg, ms(first[1], seg), seg, ms(last[1], seg)
        );
        println!(
            "device {} ms_per_step (card waited for around each) law L11 part (a): {:.3} ms in each of the {} steps in which it ran; movement of pieces (law L2, with part (b) if the flow is on): {:.3} ms a step over the whole run",
            d.index, if r.circ_n > 0 { r.circ_ns as f64 / 1e6 / r.circ_n as f64 } else { 0.0 }, r.circ_n, ms(r.move_ns, steps)
        );
    }
    Ok(all)
}

/// The first part of the world in which `c` (card) and `e` (engine) differ, for diagnosis.
fn first_part_differing(c: &World, e: &World) -> Option<String> {
    let mut out: Vec<String> = Vec::new();
    let cn = (c.params.width * c.params.height) as usize;
    for s in 0..c.params.species as usize {
        let (a, b) = (&c.cells[s * cn..(s + 1) * cn], &e.cells[s * cn..(s + 1) * cn]);
        let nd = (0..cn).filter(|&i| a[i] != b[i]).count();
        if nd > 0 {
            let i = (0..cn).find(|&i| a[i] != b[i]).unwrap();
            out.push(format!("cells species {} differ in {} cells, first x {} y {}: card {} engine {}", s, nd, i % c.params.width as usize, i / c.params.width as usize, a[i], b[i]));
        }
    }
    let np = c.pools.iter().zip(&e.pools).filter(|(a, b)| a != b).count();
    if np > 0 {
        out.push(format!("pools differ in {}", np));
    }
    let nq = (0..c.pieces.len()).filter(|&i| c.pieces[i] != e.pieces[i]).count();
    if nq > 0 {
        let i = (0..c.pieces.len()).find(|&i| c.pieces[i] != e.pieces[i]).unwrap();
        out.push(format!("pieces differ in {}, first {}: card {:?} engine {:?}", nq, i, c.pieces[i], e.pieces[i]));
    }
    let nc = (0..c.chem.len()).filter(|&i| c.chem[i] != e.chem[i]).count();
    if nc > 0 {
        out.push(format!("chem differ in {}", nc));
    }
    let nl = (0..c.lit.len()).filter(|&i| c.lit[i] != e.lit[i]).count();
    if nl > 0 {
        out.push(format!("lit differ in {}", nl));
    }
    let nh = c.hb.iter().zip(&e.hb).filter(|(a, b)| a != b).count();
    if nh > 0 {
        out.push(format!("heat blocks differ in {}", nh));
    }
    if (c.gone, c.entered, c.left, c.light, c.cut_short, c.scaled, c.held_cell, c.held_pool) != (e.gone, e.entered, e.left, e.light, e.cut_short, e.scaled, e.held_cell, e.held_pool) {
        out.push(format!("counters card {:?} engine {:?}", (c.gone, c.entered, c.left, c.light, c.cut_short, c.scaled, c.held_cell, c.held_pool), (e.gone, e.entered, e.left, e.light, e.cut_short, e.scaled, e.held_cell, e.held_pool)));
    }
    if out.is_empty() { None } else { Some(out.join("; ")) }
}

/// Diagnosis of a run that differed: the engine and `times` card runs, compared every `every`
/// steps (the card is read back at each; this is for finding the first step, not a check).
pub fn chem_trace(d: &cl::DeviceInfo, pieces: usize, species: usize, steps: u64, times: usize, every: u64, bw: &BenchWorld) -> Result<(), String> {
    let w = bench_world(pieces, species, bw)?;
    let m = Multi::new(d, SOURCE, &NAMES)?;
    let mut e = w.clone();
    let mut engine_at: Vec<World> = Vec::new();
    let mut done = 0;
    while done < steps {
        let k = every.min(steps - done);
        e.run(k, 6);
        done += k;
        engine_at.push(e.clone());
    }
    for t in 1..=times {
        let mut r = WRun::new(&m, d, &w)?;
        r.prepare()?;
        let mut done = 0;
        let mut bad = None;
        for (ci, ew) in engine_at.iter().enumerate() {
            let k = every.min(steps - done);
            r.steps(k)?;
            done += k;
            let back = r.read_world(&w)?;
            if let Some(what) = first_part_differing(&back, ew) {
                bad = Some(format!("first difference by step {} (checkpoint {}): {}", done, ci, what));
                break;
            }
        }
        println!("device {} run {} {}", d.index, t, bad.unwrap_or_else(|| "equal to the engine at every checkpoint".into()));
    }
    Ok(())
}

/// Timing only: the parts of exchange, by variants of its kernel (their results are never
/// checked; a variant is a copy of the true kernel text with some work switched off).
pub fn water_parts(d: &cl::DeviceInfo, pieces: usize, species: usize, steps: u64) -> Result<(), String> {
    let mut w = cases::heap_water(pieces, species);
    w.processes = SPREAD | OBSTRUCT | EXCHANGE;
    println!("world {} x {} cells, {} species, {} pieces; ms per call, {} calls each", w.params.width, w.params.height, species, pieces, steps);
    let ex_all = include_str!("exchange.cl");
    let ex_src = ex_all[..ex_all.find("/* ---- exchange with a buffer").unwrap()].replacen("void exchange(", "void exchange_probe(", 1);
    let variants: [(&str, &str); 6] = [
        ("true", ""),
        ("no_atomic_add_into_cells", "#define P_NOATOM 1\n"),
        ("and_no_count_read_for_the_shift", "#define P_NOATOM 1\n#define P_NOCOUNT 1\n"),
        ("and_no_division", "#define P_NOATOM 1\n#define P_NOCOUNT 1\n#define P_NODIV 1\n"),
        ("and_no_read_of_the_cell (arithmetic and pool traffic only)", "#define P_NOATOM 1\n#define P_NOCOUNT 1\n#define P_NODIV 1\n#define P_NOREAD 1\n"),
        ("true_again", ""),
    ];
    let mut names: Vec<&str> = NAMES.to_vec();
    names.push("exchange_probe");
    for (label, defs) in variants {
        let src = format!("{}\n{}\n{}", SOURCE, defs, ex_src);
        let m = Multi::new(d, &src, &names)?;
        let mut r = WRun::new(&m, d, &w)?;
        r.kex = NAMES.len();
        r.xmode = 0;
        r.prepare()?;
        r.enqueue_exchange()?;
        m.finish()?;
        let t = Instant::now();
        for i in 0..steps {
            r.enqueue_exchange()?;
            if i % 32 == 31 {
                m.finish()?;
            }
        }
        m.finish()?;
        println!("device {} exchange variant {}: {:.3} ms", d.index, label, t.elapsed().as_secs_f64() * 1000.0 / steps as f64);
    }
    // the other passes
    let m = Multi::new(d, SOURCE, &NAMES)?;
    let r = WRun::new(&m, d, &w)?;
    r.prepare()?;
    let time = |f: &dyn Fn() -> Result<(), String>| -> Result<f64, String> {
        f()?;
        m.finish()?;
        let t = Instant::now();
        for i in 0..steps {
            f()?;
            if i % 32 == 31 {
                m.finish()?;
            }
        }
        m.finish()?;
        Ok(t.elapsed().as_secs_f64() * 1000.0 / steps as f64)
    };
    println!("device {} spreading (all species): {:.3} ms", d.index, time(&|| r.enqueue_spread())?);
    // the new forms, in real runs of `steps` steps each (differences of cumulative runs)
    for xm in [0u8, 1, 2] {
        let mut ms = Vec::new();
        for variant in 0..4 {
            XMODE.store(xm, std::sync::atomic::Ordering::Relaxed);
            let mut rr = WRun::new(&m, d, &w)?;
            rr.xmode = xm;
            rr.no_xdl = variant == 0;
            rr.no_ccopy = variant < 3;
            rr.no_apply = variant < 2;
            if xm == 3 {
                rr.no_ccopy = variant < 2;
                rr.no_apply = variant < 3;
            }
            if xm == 0 && variant > 1 {
                ms.push(f64::NAN);
                continue;
            }
            if xm == 3 && (variant == 1 || variant == 2) {
                ms.push(f64::NAN);
                continue;
            }
            if xm == 1 && variant == 3 {
                ms.push(f64::NAN);
                continue;
            }
            rr.prepare()?;
            let t = Instant::now();
            rr.steps(steps)?;
            ms.push(t.elapsed().as_secs_f64() * 1000.0 / steps as f64);
        }
        if xm == 3 {
            println!(
                "device {} exchange mode 3: step with spreading only {:.3}; kernel of the places {:.3}; kernel of the pools {:.3}; kernel over cells {:.3} (ms, differences of runs)",
                d.index, ms[0], ms[1] - ms[0], ms[2] - ms[1], ms[3] - ms[2]
            );
        } else {
            println!(
                "device {} exchange mode {}: step with spreading only {:.3}; exchange kernel {:.3}; adding kernel {:.3}; copy kernel {:.3} (ms, differences of runs)",
                d.index, xm, ms[0], ms[1] - ms[0], ms[2] - ms[1], ms[3] - ms[2]
            );
        }
        println!("device {} exchange mode {}: whole exchange {:.3} ms", d.index, xm, if xm >= 2 { ms[3] - ms[0] } else if xm == 1 { ms[2] - ms[0] } else { ms[1] - ms[0] });
    }
    {
        XMODE.store(3, std::sync::atomic::Ordering::Relaxed);
        let rr = WRun::new(&m, d, &w)?;
        rr.prepare()?;
        let t = Instant::now();
        for i in 0..steps {
            rr.enqueue_sort()?;
            if i % 32 == 31 {
                m.finish()?;
            }
        }
        m.finish()?;
        println!("device {} counting sort of the {} places by cell (count, scan, fill), per call: {:.3} ms", d.index, rr.n * 8, t.elapsed().as_secs_f64() * 1000.0 / steps as f64);
    }
    println!("device {} clear of the whole buffer (a fill pass, for comparison): {:.3} ms", d.index, time(&|| r.fill(&r.dl, r.cn * r.na * 2, 0))?);
    println!("device {} clear of the count of places (a pass over all cells): {:.3} ms", d.index, time(&|| r.fill(&r.count, r.cn, 0))?);
    println!("device {} clear and places kernel (cell of each place, count): {:.3} ms", d.index, time(&|| r.enqueue_places())?);
    Ok(())
}

/// E014 stage W: `fg run`. Loads a save of the engine, computes `steps` steps on the card, writes
/// a save the engine can load. `times` runs of the whole thing are made and their bytes compared.
/// With `save_every` M a save is written into `record` whenever the world's step is a multiple of M
/// (and at the start and the end), named as `fe run --record` names them.
/// Stage F: `adh` gives every piece of the loaded world that adhesion on both halves (the make of each
/// piece too) before the first step; `engine` runs the engine on that many threads in this program from
/// the same world and compares its bytes with the card's (and writes them to `engine_out`).
/// Stage R: with `every` E (and `record`) the last of the `times` runs is recorded as `fe run --record DIR
/// --every E [--save-every M]` records: a chunk of E steps is run on the card, the world and the events of
/// the chunk (kept on the device in `event_places` places) are read, and the engine's recorder writes every
/// file. Without `every` nothing is read during a run.
pub fn run_saved(d: &cl::DeviceInfo, input: &str, steps: u64, out: &str, times: usize, save_every: u64, record: Option<&str>, timing: bool,
                 adh: Option<i64>, engine: Option<(usize, Option<&str>)>, every: u64, event_places: usize) -> Result<bool, String> {
    use std::sync::atomic::Ordering::Relaxed;
    let mut w = fickle_engine::save::load(input)?;
    if w.processes & fickle_engine::world::TURN != 0 {
        return Err("the turning of law L11, part (c), is not on the card yet".into());
    }
    if w.processes & fickle_engine::world::GENOME != 0 {
        return Err("the genome of law L12 is not on the card yet".into());
    }
    if w.processes & SCATTER != 0 {
        return Err("limit: the world has scattered light on (process SCATTER), which is not on the card".into());
    }
    if let Some(a) = adh {
        for p in w.pieces.iter_mut() {
            p.af = a;
            p.ab = a;
        }
        for m in w.mk.iter_mut() {
            m.adh = [a, a];
        }
        println!("adhesion {} given to the {} pieces of the world and their make", a, w.pieces.len());
    }
    let engine_bytes: Option<Vec<u8>> = match engine {
        Some((t, eout)) => {
            let mut e = w.clone();
            let t0 = Instant::now();
            e.run(steps, t);
            let el = t0.elapsed().as_secs_f64();
            let eb = fickle_engine::save::to_bytes(&e);
            println!(
                "engine threads {} {} steps in {:.1} s ({:.2} steps a second) fnv {:016x} pieces {} bonds {} formed {} broken {} divided {} refused {} removed {} moves_cut_short {}",
                t, steps, el, steps as f64 / el, fp_of(&eb), e.pieces.len(), e.bonds.len(), e.formed, e.broken, e.divided, e.refused, e.removed, e.cut_short
            );
            if let Some(f) = eout {
                std::fs::write(f, &eb).map_err(|er| format!("write {}: {}", f, er))?;
            }
            Some(eb)
        }
        None => None,
    };
    if save_every != 0 && record.is_none() {
        return Err("--save-every needs --record DIR".into());
    }
    if every != 0 && record.is_none() {
        return Err("--every needs --record DIR".into());
    }
    if let Some(dir) = record {
        std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {}", dir, e))?;
    }
    println!(
        "device {} world {} x {} cells, {} species, {} pieces, step {}, kt {} kd {} kl {}, {} steps, {} run(s)",
        d.index, w.params.width, w.params.height, w.params.species, w.pieces.len(), w.step, w.kt, w.kd, w.kl, steps, times
    );
    let m = Multi::new(d, SOURCE, &NAMES)?;
    let seg = 1000u64.min(steps / 2).max(1);
    let save_to = |dir: &str, world: &World| -> Result<(), String> {
        fickle_engine::save::save(world, &format!("{}/save-{:010}.fkw", dir, world.step))
    };
    let mut results: Vec<(Vec<u8>, u64)> = Vec::new();
    let mut ok = true;
    for t in 1..=times {
        let t_all = Instant::now();
        let mut r = WRun::new(&m, d, &w)?;
        r.prepare()?;
        if every != 0 && t == times {
            // stage R: the recorded run (the engine's recorder, the card's runner of a chunk)
            r.enable_events(event_places)?;
            let w0 = w.clone();
            let mut rec_w = w.clone();
            let opts = fickle_engine::record::Opts { every, save_every, ..Default::default() };
            let (rb0, wb0) = (cl::READ_BYTES.load(Relaxed), cl::WRITE_BYTES.load(Relaxed));
            let mut nev = 0u64;
            let t1 = Instant::now();
            {
                let mut runner = |cw: &mut World, chunk: u64| -> Result<(), String> {
                    r.steps_rec(chunk)?;
                    let evs = r.take_events()?;
                    nev += evs.len() as u64;
                    let mut back = r.read_world(&w0)?;
                    back.log_events = true;
                    back.events = evs;
                    back.light_rows = r.take_light_rows()?;
                    *cw = back;
                    Ok(())
                };
                fickle_engine::record::run_recorded_with(&mut rec_w, steps, record.unwrap(), &opts, &mut runner)?;
            }
            let el = t1.elapsed().as_secs_f64();
            let (rb1, wb1) = (cl::READ_BYTES.load(Relaxed), cl::WRITE_BYTES.load(Relaxed));
            let bc = fickle_engine::save::to_bytes(&rec_w);
            let fp = fp_of(&bc);
            println!(
                "device {} run {} recorded every {} fnv {:016x} pieces {} divided {} refused {} removed {} events {} event_places {} steps_per_second {:.1} elapsed_s {:.2} bytes_read {} bytes_written {}",
                d.index, t, every, fp, rec_w.pieces.len(), rec_w.divided, rec_w.refused, rec_w.removed, nev, event_places, steps as f64 / el.max(1e-9), t_all.elapsed().as_secs_f64(), rb1 - rb0, wb1 - wb0
            );
            results.push((bc, fp));
            continue;
        }
        if t == 1 {
            if let Some(dir) = record {
                if save_every != 0 && every == 0 {
                    save_to(dir, &w)?;
                }
            }
        }
        let (rb0, wb0) = (cl::READ_BYTES.load(Relaxed), cl::WRITE_BYTES.load(Relaxed));
        let (mut first_s, mut last_s) = (0f64, 0f64);
        let mut done = 0u64;
        let mut save_s = 0f64;
        let mut nsaves = 0u32;
        while done < steps {
            let mut next = steps;
            for mark in [seg, steps - seg] {
                if mark > done {
                    next = next.min(mark);
                }
            }
            let cur = w.step + done;
            if save_every != 0 && record.is_some() {
                next = next.min(done + (save_every - cur % save_every));
            }
            let t1 = Instant::now();
            r.steps(next - done)?;
            let el = t1.elapsed().as_secs_f64();
            if next <= seg {
                first_s += el;
            } else if done >= steps - seg {
                last_s += el;
            }
            done = next;
            if every == 0 && save_every != 0 && (w.step + done) % save_every == 0 && done < steps && t == times {
                let t2 = Instant::now();
                let back = r.read_world(&w)?;
                save_to(record.unwrap(), &back)?;
                save_s += t2.elapsed().as_secs_f64();
                nsaves += 1;
            }
        }
        let (rb1, wb1) = (cl::READ_BYTES.load(Relaxed), cl::WRITE_BYTES.load(Relaxed));
        let t3 = Instant::now();
        let back = r.read_world(&w)?;
        let bc = fickle_engine::save::to_bytes(&back);
        if t == times {
            if let Some(dir) = record {
                if save_every != 0 && every == 0 {
                    save_to(dir, &back)?;
                }
            }
        }
        let fp = fp_of(&bc);
        let maxb = if r.bonds { r.max_bonds()? } else { 0 };
        println!(
            "device {} run {} fnv {:016x} pieces {} divided {} refused {} removed {} moves_cut_short {} bonds {} formed {} broken {} max_bonds_on_one_piece {} steps_per_second first {} {:.1} last {} {:.1} elapsed_s {:.2} saves {} save_s {:.2} final_read_s {:.2} bytes_read_before_final_read {} bytes_written_during_run {}",
            d.index, t, fp, back.pieces.len(), back.divided, back.refused, back.removed, back.cut_short, back.bonds.len(), back.formed, back.broken, maxb,
            seg, seg as f64 / first_s.max(1e-9), seg, seg as f64 / last_s.max(1e-9), t_all.elapsed().as_secs_f64(), nsaves, save_s,
            t3.elapsed().as_secs_f64(), rb1 - rb0, wb1 - wb0
        );
        if save_every == 0 && (rb1 != rb0 || wb1 != wb0) {
            ok = false;
        }
        results.push((bc, fp));
    }
    let same = results.iter().all(|(b, _)| *b == results[0].0);
    println!("device {} {} run(s), one result {}", d.index, times, same);
    ok &= same;
    if let Some(eb) = &engine_bytes {
        let eq = results.iter().all(|(b, _)| b == eb);
        println!("device {} the card's file equals the engine's byte for byte in every run: {}", d.index, eq);
        ok &= eq;
    }
    std::fs::write(out, &results[0].0).map_err(|e| format!("write {}: {}", out, e))?;
    if timing {
        let mut r = WRun::new(&m, d, &w)?;
        r.prepare()?;
        for _ in 0..steps {
            r.step_timed()?;
        }
        let tot = r.life_ns;
        let ms = |x: u128, n: u64| x as f64 / 1e6 / n as f64;
        println!(
            "device {} ms_per_step (card waited for around each, includes that wait) makeup {:.3} division {:.3} law L11 part (a) {:.3} ms in each of {} steps in which it ran movement {:.3}",
            d.index, ms(tot[0], steps), ms(tot[1], steps), if r.circ_n > 0 { r.circ_ns as f64 / 1e6 / r.circ_n as f64 } else { 0.0 }, r.circ_n, ms(r.move_ns, steps)
        );
    }
    Ok(ok)
}
