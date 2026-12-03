// E014 stage A: laws L1 and L4 (factors, the eight places, exchange) on the card, with pieces that
// do not move, compared with the engine's saved bytes and counters.
use crate::cl::{self, Arg, Buf, Multi};
use fickle_engine::cases;
use fickle_engine::pieces::CELL;
use fickle_engine::save::to_bytes;
use fickle_engine::world::{World, CHEMISTRY, DIGEST, EXCHANGE, HEAT, LIGHT, MOVE, OBSTRUCT, SCATTER, SPREAD};
use std::time::Instant;

pub const SOURCE: &str = concat!(include_str!("water.cl"), "\n", include_str!("exchange.cl"), "\n", include_str!("exchange3.cl"), "\n", include_str!("chem.cl"), "\n", include_str!("move.cl"));
const NAMES: [&str; 29] = ["fill_int", "factors", "places", "spread_f", "copy_cells", "exchange", "chem_cells", "chem_pieces", "exchange_dl", "cell_copy", "apply_dl", "scan1", "scan2", "scan3", "sort_fill", "exch_a3", "exch_c3", "exch_b3", "digest", "heat_end", "cover_count", "cover_fill", "cover_tot", "light_lines", "light_pieces", "light_add", "mv_clear", "mv_fill", "mv_step"];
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
/// Pieces a bin of the movement holds; one more sets a flag and the run ends with an error.
const CAPB: usize = 64;

/// How exchange is done: 0 atomic adds into the cell arrays (the first form), 1 atomic adds into a
/// buffer by cell then species, added by a kernel over cells, 2 as 1 with the old amounts also
/// copied by cell then species, 3 places sorted by cell and summed by cell without atomic adds into cells. Set by `--xmode` (default 1).
/// Only these cases are checked when not empty (`--only a,b`).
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
    pub moving: bool,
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
}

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
}

impl<'a> WRun<'a> {
    pub fn new(m: &'a Multi, d: &cl::DeviceInfo, world: &World) -> Result<WRun<'a>, String> {
        let p = &world.params;
        let (w, h, k) = (p.width as usize, p.height as usize, p.species as usize);
        let n = world.pieces.len();
        let cn = w * h;
        let procs = world.processes;
        let allowed = SPREAD | OBSTRUCT | EXCHANGE | CHEMISTRY | DIGEST | HEAT | LIGHT | MOVE;
        if procs & !allowed != 0 {
            return Err(format!("stage A computes spreading, factors and exchange with pieces that do not move (processes {})", procs));
        }
        let moving = procs & MOVE != 0 && n > 0;
        if moving {
            if !world.bonds.is_empty() || world.pieces.iter().any(|q| q.af > 0 || q.ab > 0) {
                return Err("bonds (law L3) are not on the card: a world with bonds or adhesion is refused".into());
            }
            if world.pieces.iter().any(|q| q.r < 4096 || q.r > (1 << 20)) {
                return Err("limit: radius outside 4096 to 2^20".into());
            }
            if world.pieces.iter().any(|q| q.w.unsigned_abs() > (1u64 << 40) || q.s < 1 || q.s > 1024) {
                return Err("limit: a weight above 2^40 or a stiffness outside 1 to 1024".into());
            }
        }
        let exchange = procs & EXCHANGE != 0 && n > 0;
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
            if world.lit.len() != n && !world.lit.is_empty() {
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
        if chem && n > 0 && !exchange {
            return Err("stage B: the chemistry of pieces needs exchange on".into());
        }
        if chem {
            if world.chem.len() != n {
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
            if world.pools.len() != n * k {
                return Err("pools of the wrong length".into());
            }
            if let Some(c) = world.pools.iter().find(|c| **c < 0 || **c > LIMIT_POOL) {
                return Err(format!("limit: a pool holds {} (limit 0 to 2^52)", c));
            }
            if world.pieces.iter().any(|q| q.r < 4096 || q.r > (1 << 20)) {
                return Err("limit: radius outside 4096 to 2^20".into());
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
        let (mut mnx, mut mny, mut mbw, mut mbh, mut mnbins) = (1i64, 1i64, 1i64, 1i64, 0usize);
        if moving {
            let rmax = world.pieces.iter().map(|q| q.r).max().unwrap();
            let reach = (9 * rmax + 3) / 4;
            let wpv = world.wp();
            mnx = (wpv / reach).max(1);
            mny = ((world.yf() / reach) + 1).max(1);
            mbw = wpv / mnx;
            mbh = reach;
            mnbins = (mnx * mny) as usize;
            if mnbins * CAPB * 4 > (1usize << 31) {
                return Err(format!("the bins of the movement need {} bytes", mnbins * CAPB * 4));
            }
        }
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
        let active: Vec<i64> = (0..n).map(|i| lit_of(i).opt.iter().flatten().any(|v| *v > 0) as i64).collect();
        let mut room: u64 = 0;
        for i in 0..n {
            if active[i] != 0 {
                let side = ((2 * world.pieces[i].r) / CELL + 2) as u64;
                room += side * side;
            }
        }
        if light && room >= (1u64 << 31) {
            return Err("limit: the cover of light would need 2^31 places".into());
        }
        let has_cover = light && room > 0;
        let mut optv: Vec<i64> = Vec::with_capacity(6 * n);
        for s in 0..2 {
            for a in 0..3 {
                for i in 0..n {
                    optv.push(lit_of(i).opt[s][a]);
                }
            }
        }
        let mut ocapv: Vec<i64> = Vec::with_capacity(2 * n);
        for s in 0..2 {
            for i in 0..n {
                ocapv.push(lit_of(i).opt[s][0]);
            }
        }
        let hoursv: Vec<i64> = if light { world.hours.iter().flat_map(|(a, k)| [*a, *k]).collect() } else { vec![0i64; 2] };
        let act32: Vec<u32> = active.iter().map(|v| *v as u32).collect();
        let c0 = ib(k * cn * 8)?;
        let c1 = ib(k * cn * 8)?;
        m.write_i64(&c0, &world.cells)?;
        m.write_i64(&c1, &world.cells)?;
        let numv: Vec<i64> = p.num.iter().map(|v| *v as i64).collect();
        let pools_card: Vec<i64> = if exchange { world.pools.clone() } else { vec![0i64; 1] };
        let pc = &world.pieces;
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
            px: two(&col(pc, |q| q.x))?,
            py: two(&col(pc, |q| q.y))?,
            pr: one(&col(pc, |q| q.r))?,
            pax: two(&col(pc, |q| q.ax))?,
            pay: two(&col(pc, |q| q.ay))?,
            pc: 0,
            pux: two(&col(pc, |q| q.ux))?,
            puy: two(&col(pc, |q| q.uy))?,
            pqx: two(&col(pc, |q| q.qx))?,
            pqy: two(&col(pc, |q| q.qy))?,
            pqt: two(&col(pc, |q| q.qt))?,
            pw: one(&col(pc, |q| q.w))?,
            ps: one(&col(pc, |q| q.s))?,
            mcounts: ib(if moving { mnbins * 4 } else { 8 })?,
            mitems: ib(if moving { mnbins * CAPB * 4 } else { 8 })?,
            moving,
            mnx: mnx as i32,
            mny: mny as i32,
            mbw,
            mbh,
            mnbins,
            yf: world.yf(),
            kfac: world.contact,
            ppt: one(&col(pc, |q| q.pt as i64))?,
            ppf: one(&col(pc, |q| q.pf as i64))?,
            ppb: one(&col(pc, |q| q.pb as i64))?,
            pools: [one(&pools_card)?, one(&pools_card)?],
            pcur: 0,
            kself: one(&world.kself)?,
            pid: one(&col(pc, |q| q.n as i64))?,
            built: one(&(0..3).flat_map(|k| world.chem.iter().map(move |c| c.built[k])).collect::<Vec<i64>>())?,
            en: one(&world.chem.iter().map(|c| c.e).collect::<Vec<i64>>())?,
            kd: one(&world.chem.iter().map(|c| c.kd).collect::<Vec<i64>>())?,
            kt: one(&world.chem.iter().map(|c| c.kt).collect::<Vec<i64>>())?,
            drv: one(&(0..12).flat_map(|d| world.chem.iter().map(move |c| {
                let (g, k) = (d / 3, d % 3);
                match g { 0 => c.red[k], 1 => c.oxi[k], 2 => c.syn[k], _ => c.brk[k] }
            })).collect::<Vec<i64>>())?,
            income: one(&world.chem.iter().map(|c| c.income).collect::<Vec<i64>>())?,
            seed: p.seed,
            gx: ib(cn * 4)?,
            gy: ib(cn * 4)?,
            cellof: ib((n * 8).max(1) * 4)?,
            count: ib(cn * 4)?,
            flags: ib(16)?,
            cnt: ib(128)?,
            light,
            lpart: 3,
            lcount: ib(if has_cover { cn * 4 } else { 8 })?,
            lstart: ib(if has_cover { (cn + 1) * 4 } else { 8 })?,
            lcsum: ib(if has_cover { (cn / 1024 + 3) * 4 } else { 8 })?,
            lfill: ib(if has_cover { cn * 4 } else { 8 })?,
            litems: ib(if has_cover { room as usize * 4 } else { 8 })?,
            lroom: room as u32,
            lact: ib((n * 4).max(8))?,
            lopt: one(&if light && n > 0 { optv } else { vec![0i64; 1] })?,
            locap: one(&if light && n > 0 { ocapv } else { vec![0i64; 1] })?,
            ltot: ib(if has_cover { cn * 2 * 8 } else { 8 })?,
            lh: ib(if light { cn * 8 } else { 8 })?,
            lacc: ib(if light { (n * 16).max(8) } else { 8 })?,
            lfb: ib(if light { (n * 8).max(8) } else { 8 })?,
            lbb: ib(if light { (n * 8).max(8) } else { 8 })?,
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
            chem_pieces_on: chem && n > 0,
            digest,
            digest_on: digest && n > 0,
            shift: p.den.trailing_zeros() as i32,
            mask: (p.den - 1) as i64,
            wp: world.wp(),
            step0: world.step,
            steps_done: 0,
        };
        m.write_u32(&run.flags, &[0; 4])?;
        if na > 0 {
            m.write_u32(&run.act, &xact)?;
        }
        if nsa > 0 {
            m.write_u32(&run.sact, &sact)?;
        }
        if light && n > 0 {
            m.write_i64(&run.lfb, &(0..n).map(|i| lit_of(i).lf).collect::<Vec<i64>>())?;
            m.write_i64(&run.lbb, &(0..n).map(|i| lit_of(i).lb).collect::<Vec<i64>>())?;
            m.write_u32(&run.lact, &act32)?;
            m.write_i64(&run.lacc, &vec![0i64; n * 2])?;
        }
        m.write_i64(&run.cnt, &[0; 16])?;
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
                ],
                self.n,
            )?;
        }
        Ok(())
    }

    /// As the engine does at the start of a run: the factors and the places, once (the pieces
    /// do not move).
    pub fn prepare(&self) -> Result<(), String> {
        if (self.xmode == 1 || self.xmode == 2) && self.exchange {
            self.fill(&self.dl, self.cn * self.na * 2, 0)?;
        }
        if !self.moving {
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
        self.m.launch(K_MVCLEAR, &[Arg::B(&self.mcounts), Arg::I32(self.mnbins as i32)], self.mnbins)?;
        self.m.launch(
            K_MVFILL,
            &[
                Arg::B(&self.px[c]),
                Arg::B(&self.py[c]),
                Arg::B(&self.mcounts),
                Arg::B(&self.mitems),
                Arg::B(&self.flags),
                Arg::I64(self.mbw),
                Arg::I64(self.mbh),
                Arg::I32(self.mnx),
                Arg::I32(self.mny),
                Arg::I32(CAPB as i32),
                Arg::I32(self.n as i32),
            ],
            self.n,
        )?;
        self.m.launch(
            K_MVSTEP,
            &[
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
                Arg::I64(self.mbw),
                Arg::I64(self.mbh),
                Arg::I32(self.mnx),
                Arg::I32(self.mny),
                Arg::I32(CAPB as i32),
                Arg::I32(self.n as i32),
            ],
            self.n,
        )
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

    /// One step, enqueued, not waited for.
    pub fn step_enqueue(&mut self) -> Result<(), String> {
        if self.moving {
            self.enqueue_geometry()?;
        }
        self.enqueue_spread()?;
        self.enqueue_digest()?;
        self.enqueue_light()?;
        self.enqueue_exchange()?;
        self.enqueue_chem_cells()?;
        self.enqueue_chem_pieces()?;
        self.enqueue_heat_end()?;
        self.enqueue_move()?;
        if self.moving {
            self.pc = 1 - self.pc;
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
            return Err(format!("limit passed: a bin of the movement held more than {} pieces", CAPB));
        }
        if f[0] & 512 != 0 {
            return Err("limit passed: a piece had more than 64 neighbours in reach".into());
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
        let mut cells = vec![0i64; self.k * self.cn];
        self.m.read_i64(&self.cells[self.cur], &mut cells)?;
        let mut c = [0i64; 16];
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
        if self.moving {
            let c = self.pc;
            for b in [&self.px[c], &self.py[c], &self.pux[c], &self.puy[c], &self.pqx[c], &self.pqy[c], &self.pqt[c], &self.pax[c], &self.pay[c]] {
                let mut v = vec![0i64; self.n];
                self.m.read_i64(b, &mut v)?;
                mv.push(v);
            }
        }
        let (mut inc, mut lfv, mut lbv) = (Vec::new(), Vec::new(), Vec::new());
        if self.light && self.n > 0 {
            inc = vec![0i64; self.n];
            self.m.read_i64(&self.income, &mut inc)?;
            lfv = vec![0i64; self.n];
            self.m.read_i64(&self.lfb, &mut lfv)?;
            lbv = vec![0i64; self.n];
            self.m.read_i64(&self.lbb, &mut lbv)?;
        }
        Ok(Out { cells, pools, held_cell: c[0] as u64, held_pool: c[1] as u64, scaled: c[2] as u64, light: c[3] + c[7], built, en, kd, hb: hbv, gone: c[4], entered: c[5], left: c[6], income: inc, lf: lfv, lb: lbv, mv, cut: c[8] as u64 })
    }

    /// The world as the engine would hold it after the steps run here.
    pub fn read_world(&self, from: &World) -> Result<World, String> {
        let o = self.read()?;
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
        }
        out.held_cell = from.held_cell + o.held_cell;
        out.held_pool = from.held_pool + o.held_pool;
        out.step = self.step0 + self.steps_done;
        Ok(out)
    }
}

fn fp_of(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &x in b {
        h ^= x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// The card's world after `steps` steps from `w0`.
fn card_world(m: &Multi, d: &cl::DeviceInfo, wc: &World, w0: &World, steps: u64) -> Result<World, String> {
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
