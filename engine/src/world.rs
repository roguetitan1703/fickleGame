use crate::pieces::{self, Bond, Bonds, Ctx, Grid, Piece, StepOut, CELL, CONTACT, Q};
use crate::rnd::rnd;

#[derive(Clone, Debug)]
pub struct Params {
    pub width: u32,
    pub height: u32,
    pub species: u32,
    pub den: u64,
    pub num: Vec<u64>,
    pub seed: u64,
}

impl Params {
    pub fn validate(&self) -> Result<(), String> {
        if self.width < 1 || self.height < 1 {
            return Err("width and height must be at least 1".into());
        }
        if self.species < 1 || self.species > 16 {
            return Err("species must be 1 to 16".into());
        }
        if self.den == 0 {
            return Err("den must be positive".into());
        }
        if !self.den.is_power_of_two() {
            return Err("den must be a power of two".into());
        }
        if self.den > 65536 {
            return Err("den must not exceed 65536".into());
        }
        if self.num.len() != self.species as usize {
            return Err("num must have one entry per species".into());
        }
        for (s, n) in self.num.iter().enumerate() {
            if (*n as u128) * 8 > self.den as u128 {
                return Err(format!("8 * num[{}] must not exceed den", s));
            }
        }
        Ok(())
    }
}

pub const SPREAD: u32 = 1;
pub const MOVE: u32 = 2;
/// Law L4 part (a): matter in the way of spreading. Off unless a world turns it on.
pub const OBSTRUCT: u32 = 4;
/// Law L4 part (b): exchange between the pieces' pools and the water. Off unless turned on.
pub const EXCHANGE: u32 = 8;
/// Law L5: the chemistry. Off unless a world turns it on; needs at least 8 species.
pub const CHEMISTRY: u32 = 16;
/// Law L6: light. Needs the chemistry. Off unless a world turns it on.
pub const LIGHT: u32 = 32;
/// Law L6: scattered light. Does nothing without `LIGHT`.
pub const SCATTER: u32 = 64;
/// Law L7: self-digestion. Needs the chemistry. Off unless a world turns it on.
pub const DIGEST: u32 = 128;
/// Law L8: heat held in blocks. Needs the chemistry. Off unless a world turns it on.
pub const HEAT: u32 = 256;
/// Law L9: the properties of a piece from what it holds. Needs the chemistry. Off unless turned on.
pub const MAKEUP: u32 = 512;
/// Law L10: division, and the end of a piece. Needs `MAKEUP`. Off unless turned on.
pub const DIVIDE: u32 = 1024;
/// Law L11: the circulation of the water. Does nothing without a flow (`cw` not 0). Off unless turned on.
pub const CIRCULATE: u32 = 2048;
/// Law L11, part (c): the turning of a free piece, its axis drawn anew at a division. Needs `DIVIDE`.
pub const TURN: u32 = 4096;
/// Law L12: the genome and its network. Needs `DIVIDE` (and so the chemistry and `MAKEUP`). Off unless turned on.
pub const GENOME: u32 = 8192;
/// Law L13: each daughter's genome is copied separately, with errors. Needs `GENOME`; the world's
/// chance of error `copy_err` (1 to 65,535 of 65,536) is not 0 while it is on.
pub const COPY: u32 = 16384;
/// The most pieces a world may hold unless it says otherwise (law L10's `NMAX`).
pub const MAX_PIECES: usize = 1 << 16;
pub const MAX_AMOUNT: i64 = 1 << 46;

#[derive(Clone, Debug)]
pub struct World {
    pub params: Params,
    pub step: u64,
    pub processes: u32,
    pub cells: Vec<i64>,
    pub scratch: Vec<i64>,
    pub pieces: Vec<Piece>,
    pub pscratch: Vec<Piece>,
    pub cut_short: u64,
    pub contact: i64,
    /// Law L3: the bonds, in order of (lower, higher). Counters are not saved.
    pub bonds: Vec<Bond>,
    pub formed: u64,
    pub broken: u64,
    /// Law L4: the ease of passing a surface of each species (0 to 1,024).
    pub ease: Vec<i64>,
    /// Law L4: the pools, `pools[piece * species + s]`.
    pub pools: Vec<i64>,
    /// Counters, not saved: places held to the cell's limit, and to the pool's limit.
    pub held_cell: u64,
    pub held_pool: u64,
    /// Law L5: what each piece holds (in the order of the pieces), the rate of oxidation by
    /// itself of each element, the energy come in from outside, and a counter (not saved) of
    /// the times a piece's spending was cut to its usable energy.
    pub chem: Vec<crate::chem::Chem>,
    pub kself: [i64; 3],
    pub light: i64,
    pub scaled: u64,
    /// Law L6: what each piece holds (optical numbers and what it captured last step); the
    /// energy entering each top cell in a step for two wavebands; the water's share for each
    /// (at most 512); the table of hours (amount in 1,024ths, slope in half cells); the steps
    /// in an hour; the energy that has entered, and that has left through the surface.
    pub lit: Vec<crate::light::Lit>,
    pub l0: [i64; 2],
    pub kw: [i64; 2],
    pub hours: Vec<(i64, i64)>,
    pub per: i64,
    pub entered: i64,
    pub left: i64,
    /// Law L8: the side of a block is `1 << hs` cells (0 to 4); the heat of each block; the
    /// share of a top block's heat that leaves in a step (in 1,024ths, 0 to 512); the
    /// temperature at which every rate is as written; a rate doubles for every `1 << tds`
    /// (0, or 10 to 50); heat that has left in all.
    pub hs: u32,
    pub hb: Vec<i64>,
    pub ks: i64,
    pub t0: i64,
    pub tds: i64,
    pub gone: i64,
    /// Laws L9 and L10: what each piece holds for them (in the order of the pieces); the most
    /// pieces the world may hold; the numbers free for the next piece made; and how many
    /// pieces have divided, were refused and were removed.
    pub mk: Vec<crate::makeup::Make>,
    pub max_pieces: usize,
    pub free: Vec<u64>,
    pub divided: u64,
    pub refused: u64,
    pub removed: u64,
    /// For the recorder, not saved and not part of any result: the events of law L10 since the
    /// log was last taken, if `log_events`; and the direct light that entered each row of cells
    /// in the last step, for each waveband.
    pub log_events: bool,
    pub events: Vec<crate::divide::Event>,
    pub light_rows: [Vec<i64>; 2],
    /// Law L11: the trial flow (rolls `cw` cells wide down to row `cd`, `psi` shifted right by
    /// `cs`) and the two shifts `cq` and `nc`; `cw` 0 means no flow. Saved only when `cw` is not 0.
    pub cw: i64,
    pub cd: i64,
    pub cs: i64,
    pub cq: i64,
    pub nc: i64,
    /// Law L11: the flow across the sides, made from the five numbers above; not saved.
    pub flow: Option<crate::circ::Flow>,
    /// Constants held by the world (build B016): the capacity of one unit of built B in 1,024ths
    /// (law L9), the rate of self-digestion for a share of B of one and the leak of the store
    /// (law L7: `(E * kl) >> 12` a step). Trial values 2, 768 and 1; saved (section CON1) only
    /// when one differs.
    pub kt: i64,
    pub kd: i64,
    pub kl: i64,
    /// Law L12 (only when `GENOME` is on): the table of genomes; for each piece, in the world's
    /// order, the genome it carries (0: none, else its place in the table counted from 1) and,
    /// at `gp[piece * 64 ..]`, the part of its built B that is each gene's product; the usable
    /// energy turned to heat by remaking products, and the ticks at which a unit could not pay for
    /// all of it. Saved only when `GENOME` is on.
    pub genomes: Vec<Vec<crate::genome::Gene>>,
    pub gid: Vec<u32>,
    pub gp: Vec<i64>,
    pub gspent: i64,
    pub gcut: u64,
    /// Law L13 (only when `COPY` is on): the chance of an error in one gene of one copy, of 65,536;
    /// the errors that changed a genome, the errors that could not happen ("nothings") and, of those,
    /// the second copies refused at 64 genes, all since the start. Saved only when `COPY` is on.
    pub copy_err: u64,
    pub cp_errors: u64,
    pub cp_nothings: u64,
    pub cp_full: u64,
    /// For the recorder, not saved: what each division copied since the log was last taken (in the
    /// order of the `Divide` events), if `log_events` and `COPY` are on.
    pub copy_log: Vec<crate::genome::CopyLog>,
}

impl World {
    pub fn new(params: Params) -> Result<World, String> {
        params.validate()?;
        let species_n = params.species as usize;
        let n = params.width as usize * params.height as usize * params.species as usize;
        Ok(World {
            params,
            step: 0,
            processes: SPREAD | MOVE,
            cells: vec![0; n],
            scratch: Vec::new(), // unused: a run keeps its own buffers
            pieces: Vec::new(),
            pscratch: Vec::new(),
            cut_short: 0,
            contact: CONTACT,
            bonds: Vec::new(),
            formed: 0,
            broken: 0,
            ease: vec![1024; species_n],
            pools: Vec::new(),
            held_cell: 0,
            held_pool: 0,
            chem: Vec::new(),
            kself: [1, 1, 1],
            light: 0,
            scaled: 0,
            lit: Vec::new(),
            l0: [0, 0],
            kw: [32, 4],
            hours: vec![(1024, 0)],
            per: 1,
            entered: 0,
            left: 0,
            hs: 3,
            hb: Vec::new(),
            ks: 0,
            t0: 0,
            tds: 0,
            gone: 0,
            mk: Vec::new(),
            max_pieces: MAX_PIECES,
            free: Vec::new(),
            divided: 0,
            refused: 0,
            removed: 0,
            log_events: false,
            events: Vec::new(),
            light_rows: [Vec::new(), Vec::new()],
            cw: 0,
            cd: 0,
            cs: 0,
            cq: 0,
            nc: 0,
            flow: None,
            kt: crate::makeup::KT,
            kd: crate::chem::KD,
            kl: 1,
            genomes: Vec::new(),
            gid: Vec::new(),
            gp: Vec::new(),
            gspent: 0,
            gcut: 0,
            copy_err: 0,
            cp_errors: 0,
            cp_nothings: 0,
            cp_full: 0,
            copy_log: Vec::new(),
        })
    }

    /// Set the three constants of build B016: `kt` 1 to 1,024, `kd` 1 to 8,192, `kl` 1 to 64;
    /// otherwise an error and nothing is changed.
    pub fn set_constants(&mut self, kt: i64, kd: i64, kl: i64) -> Result<(), String> {
        if !(1..=1024).contains(&kt) {
            return Err(format!("kt must be 1 to 1024, not {}", kt));
        }
        if !(1..=8192).contains(&kd) {
            return Err(format!("kd must be 1 to 8192, not {}", kd));
        }
        if !(1..=64).contains(&kl) {
            return Err(format!("kl must be 1 to 64, not {}", kl));
        }
        self.kt = kt;
        self.kd = kd;
        self.kl = kl;
        Ok(())
    }

    /// Give the world the trial flow of law L11 (`cw` 0: no flow). The world is refused, with a
    /// message, if its width is not an even number of rolls, `cd` is greater than its depth, any
    /// flow is greater than `2^(cq + nc - 7)` or any cell would give up more than half of what
    /// it holds. The process itself is switched on in `processes` (`CIRCULATE`).
    pub fn set_circulation(&mut self, cw: i64, cd: i64, cs: i64, cq: i64, nc: i64) -> Result<(), String> {
        if cw == 0 {
            self.cw = 0;
            self.cd = 0;
            self.cs = 0;
            self.cq = 0;
            self.nc = 0;
            self.flow = None;
            return Ok(());
        }
        let fl = crate::circ::Flow::new(self.params.width as usize, self.params.height as usize, cw, cd, cs, cq, nc)?;
        self.cw = cw;
        self.cd = cd;
        self.cs = cs;
        self.cq = cq;
        self.nc = nc;
        self.flow = Some(fl);
        Ok(())
    }

    pub fn fill_uneven(&mut self, fill_max: u64) -> Result<(), String> {
        if fill_max > MAX_AMOUNT as u64 {
            return Err("amount exceeds 2^46".into());
        }
        let (w, h, k) = (self.params.width, self.params.height, self.params.species);
        for y in 0..h {
            for x in 0..w {
                for s in 0..k {
                    let idx = self.index(x, y, s);
                    self.cells[idx] =
                        (rnd(self.params.seed, x as u64, y as u64, s as u64) % fill_max) as i64;
                }
            }
        }
        Ok(())
    }

    pub fn put(&mut self, x: u32, y: u32, s: u32, amount: i64) -> Result<(), String> {
        if amount < 0 || amount > MAX_AMOUNT {
            return Err("amount exceeds 2^46".into());
        }
        let idx = self.index(x, y, s);
        self.cells[idx] = amount;
        Ok(())
    }

    /// Index of species `s` at column `x`, row `y`: each species has its own block.
    pub fn index(&self, x: u32, y: u32, s: u32) -> usize {
        let n = self.params.width as usize * self.params.height as usize;
        s as usize * n + y as usize * self.params.width as usize + x as usize
    }

    pub fn cell(&self, x: u32, y: u32, s: u32) -> i64 {
        self.cells[self.index(x, y, s)]
    }

    pub fn total(&self, s: u32) -> i128 {
        let n = self.params.width as usize * self.params.height as usize;
        self.cells[s as usize * n..(s as usize + 1) * n].iter().map(|c| *c as i128).sum()
    }

    pub fn min(&self) -> i64 {
        self.cells.iter().copied().min().unwrap_or(0)
    }

    /// The slow, plainly written form of L1 (128-bit, division). Each species in its own
    /// block: row r = s*h + y holds the w numbers at index r*w.
    ///
    /// It knows only spreading and movement. A world with any other process (matter in the
    /// way, exchange, the chemistry, light, scattered light, self-digestion, heat, make-up,
    /// division) is refused with a panic that says so, never given a wrong reference.
    pub fn advance_reference(&mut self, threads: usize) {
        let unknown = self.processes & !(SPREAD | MOVE);
        if unknown != 0 {
            panic!(
                "advance_reference knows only spreading and movement; this world also has processes {:#x} (use run)",
                unknown
            );
        }
        if self.processes & SPREAD != 0 {
            let w = self.params.width as usize;
            let h = self.params.height as usize;
            let k = self.params.species as usize;
            let den = self.params.den as i128;
            let num = &self.params.num;
            let old = &self.cells;
            let mut new = vec![0i64; old.len()];
            let band = |row0: usize, out: &mut [i64]| {
                let rows = out.len() / w;
                for lr in 0..rows {
                    let r = row0 + lr;
                    let (s, y) = (r / h, r % h);
                    let nu = num[s] as i128;
                    for x in 0..w {
                        let left = (x + w - 1) % w;
                        let right = (x + 1) % w;
                        let a = old[r * w + x] as i128;
                        let mut sum: i128 = 0;
                        sum += nu * (a - old[r * w + left] as i128) / den;
                        sum += nu * (a - old[r * w + right] as i128) / den;
                        if y > 0 {
                            sum += nu * (a - old[(r - 1) * w + x] as i128) / den;
                        }
                        if y + 1 < h {
                            sum += nu * (a - old[(r + 1) * w + x] as i128) / den;
                        }
                        out[lr * w + x] = (a - sum) as i64;
                    }
                }
            };
            let total_rows = k * h;
            let t = threads.max(1).min(total_rows);
            if t == 1 {
                band(0, &mut new[..]);
            } else {
                std::thread::scope(|sc| {
                    let mut rest: &mut [i64] = &mut new[..];
                    for i in 0..t {
                        let r0 = i * total_rows / t;
                        let r1 = (i + 1) * total_rows / t;
                        let (head, tail) = rest.split_at_mut((r1 - r0) * w);
                        rest = tail;
                        let band = &band;
                        sc.spawn(move || band(r0, head));
                    }
                });
            }
            self.cells = new;
        }
        if self.processes & MOVE != 0 {
            self.step_pieces(threads, true);
        }
        self.step += 1;
    }

    /// One step: the same as `run(1, threads)`.
    pub fn advance(&mut self, threads: usize) {
        self.run(1, threads);
    }

    /// `steps` steps with the threads started once and kept; the same result as calling
    /// `advance(threads)` that many times.
    pub fn run(&mut self, steps: u64, threads: usize) {
        if self.processes & (EXCHANGE | CHEMISTRY | LIGHT | DIGEST | HEAT | MAKEUP | DIVIDE | CIRCULATE) != 0
            || (self.processes & OBSTRUCT != 0 && self.processes & MOVE != 0 && !self.pieces.is_empty())
        {
            crate::water::run_water(self, steps, threads);
        } else {
            crate::run::run(self, steps, threads);
        }
    }

    pub fn wp(&self) -> i64 {
        self.params.width as i64 * CELL
    }

    pub fn yf(&self) -> i64 {
        self.params.height as i64 * CELL
    }

    fn ctx(&self) -> Ctx<'_> {
        let flow = if self.processes & CIRCULATE != 0 { self.flow.as_ref() } else { None };
        Ctx { wp: self.wp(), yf: self.yf(), seed: self.params.seed, step: self.step, kfac: self.contact, flow }
    }

    pub fn add_piece(&mut self, x: i64, y: i64, r: i64, w: i64, s: i64) -> Result<u64, String> {
        self.add_piece_full(x, y, r, w, s, 0, 0, Q, 0)
    }

    /// A piece with adhesion `af` (front half) and `ab` (back half), 0 to 1,024, and an axis
    /// `(ax, ay)` (a unit vector at scale 2^30).
    #[allow(clippy::too_many_arguments)]
    pub fn add_piece_full(
        &mut self,
        x: i64,
        y: i64,
        r: i64,
        w: i64,
        s: i64,
        af: i64,
        ab: i64,
        ax: i64,
        ay: i64,
    ) -> Result<u64, String> {
        if !(0..=1024).contains(&af) || !(0..=1024).contains(&ab) {
            return Err("adhesion must be 0 to 1024".into());
        }
        if r < 4096 || r > 1_048_576 {
            return Err("r must be 4096 to 1048576".into());
        }
        if w.abs() > (1i64 << 40) {
            return Err("|w| must not exceed 2^40".into());
        }
        if s < 1 || s > 1024 {
            return Err("s must be 1 to 1024".into());
        }
        if x < 0 || x >= self.wp() {
            return Err("x outside the world".into());
        }
        if y < 0 || y > self.yf() {
            return Err("y outside the world".into());
        }
        let n = self.pieces.len() as u64;
        self.pieces.push(Piece {
            n,
            x,
            y,
            r,
            w,
            s,
            ux: 0,
            uy: 0,
            qx: 0,
            qy: 0,
            ax,
            ay,
            qt: 0,
            af,
            ab,
            pt: 1024,
            pf: 0,
            pb: 0,
        });
        self.pools.resize(self.pieces.len() * self.params.species as usize, 0);
        self.chem.resize(self.pieces.len(), Default::default());
        self.lit.resize(self.pieces.len(), Default::default());
        self.mk.resize(self.pieces.len(), Default::default());
        Ok(n)
    }

    /// A piece as `add_piece_full`, with law L4's passage `pt` and permeabilities `pf`, `pb`
    /// (0 to 1,024) and no adhesion.
    #[allow(clippy::too_many_arguments)]
    pub fn add_piece_water(
        &mut self,
        x: i64,
        y: i64,
        r: i64,
        w: i64,
        pt: i64,
        pf: i64,
        pb: i64,
        ax: i64,
        ay: i64,
    ) -> Result<u64, String> {
        for v in [pt, pf, pb] {
            if !(0..=1024).contains(&v) {
                return Err("passage and permeability must be 0 to 1024".into());
            }
        }
        let n = self.add_piece_full(x, y, r, w, 1024, 0, 0, ax, ay)?;
        let p = &mut self.pieces[n as usize];
        p.pt = pt as u16;
        p.pf = pf as u16;
        p.pb = pb as u16;
        Ok(n)
    }

    /// Turn the chemistry (law L5) on: an error with fewer than 8 species.
    pub fn enable_chemistry(&mut self) -> Result<(), String> {
        if self.params.species < 8 {
            return Err("the chemistry needs at least 8 species".into());
        }
        self.processes |= CHEMISTRY;
        Ok(())
    }

    /// Turn self-digestion (law L7) on: an error without the chemistry.
    pub fn enable_digest(&mut self) -> Result<(), String> {
        if self.processes & CHEMISTRY == 0 {
            return Err("self-digestion needs the chemistry".into());
        }
        self.processes |= DIGEST;
        Ok(())
    }

    /// Turn heat (law L8) on, with blocks of `1 << hs` cells: an error without the chemistry or
    /// if the width or depth is not whole blocks. The blocks start empty unless already set.
    pub fn enable_heat(&mut self, hs: u32) -> Result<(), String> {
        if self.processes & CHEMISTRY == 0 {
            return Err("heat needs the chemistry".into());
        }
        let (w, h) = (self.params.width as usize, self.params.height as usize);
        if hs > 4 || w % (1 << hs) != 0 || h % (1 << hs) != 0 {
            return Err("the width and depth of the world must be whole blocks".into());
        }
        if self.hs != hs || self.hb.len() != (w >> hs) * (h >> hs) {
            self.hs = hs;
            self.hb = vec![0; (w >> hs) * (h >> hs)];
        }
        self.processes |= HEAT;
        Ok(())
    }

    /// Turn light on (and scattered light if asked): an error without the chemistry.
    pub fn enable_light(&mut self, scatter: bool) -> Result<(), String> {
        if self.processes & CHEMISTRY == 0 {
            return Err("light needs the chemistry".into());
        }
        self.processes |= LIGHT | if scatter { SCATTER } else { 0 };
        Ok(())
    }

    /// Set the ease of species `s` (0 to 1,024).
    pub fn set_ease(&mut self, s: u32, e: i64) -> Result<(), String> {
        if !(0..=1024).contains(&e) || s >= self.params.species {
            return Err("ease must be 0 to 1024 for a species of the world".into());
        }
        self.ease[s as usize] = e;
        Ok(())
    }

    /// The pool of piece `i` for species `s`.
    pub fn pool(&self, i: usize, s: u32) -> i64 {
        self.pools[i * self.params.species as usize + s as usize]
    }

    pub(crate) fn step_pieces(&mut self, threads: usize, single: bool) {
        // not `self.ctx()`: the flow it holds borrows `self.flow` only, so that the buffers can be taken
        let flow = if self.processes & CIRCULATE != 0 { self.flow.as_ref() } else { None };
        let ctx = Ctx {
            wp: self.params.width as i64 * CELL,
            yf: self.params.height as i64 * CELL,
            seed: self.params.seed,
            step: self.step,
            kfac: self.contact,
            flow,
        };
        let mut new = std::mem::take(&mut self.pscratch);
        let bs = Bonds::from_list(std::mem::take(&mut self.bonds), self.pieces.len());
        let (cut, out) = pieces::step_all(&self.pieces, &mut new, &ctx, &bs, threads, single);
        self.cut_short += cut;
        self.bonds = bs.list;
        let (f, b) = pieces::apply_bonds(&mut self.bonds, out.new_bonds, out.broken);
        self.formed += f;
        self.broken += b;
        self.pscratch = std::mem::replace(&mut self.pieces, new);
    }

    /// Bonds whose force on one piece is not exactly the opposite of that on the other, or
    /// that one of the two pieces sees as broken and the other does not.
    pub fn bond_violations(&self) -> u64 {
        let ctx = self.ctx();
        let mut bad = 0;
        for bd in &self.bonds {
            let a = pieces::bond_effect(bd, &self.pieces, &ctx, bd.i);
            let b = pieces::bond_effect(bd, &self.pieces, &ctx, bd.j);
            match (a, b) {
                (None, None) => {}
                (Some(x), Some(y)) => {
                    if x.0 + y.0 != 0 || x.1 + y.1 != 0 {
                        bad += 1;
                    }
                }
                _ => bad += 1,
            }
        }
        bad
    }

    /// Sums over pieces for the present state: total force along x, total force along y
    /// (contacts, floor, surface and weight), and the signed sum of wall pushes along y.
    pub fn contact_sums(&self) -> (i64, i64, i64) {
        let ctx = self.ctx();
        let grid = Grid::build(&self.pieces, ctx.wp, ctx.yf, true);
        let mut buf = Vec::new();
        let bs = Bonds::from_list(self.bonds.clone(), self.pieces.len());
        let mut so = StepOut::default();
        let (mut sx, mut sy, mut sw) = (0i64, 0i64, 0i64);
        for i in 0..self.pieces.len() {
            let f = pieces::forces(i, &self.pieces, &grid, &bs, &ctx, &mut buf, &mut so);
            sx += f.fx;
            sy += f.fy;
            sw += f.wall;
        }
        (sx, sy, sw)
    }

    pub fn overlap_energy(&self) -> i128 {
        let ctx = self.ctx();
        let p = &self.pieces;
        let mut e: i128 = 0;
        for i in 0..p.len() {
            for j in i + 1..p.len() {
                if let Some(q) = pieces::pair(&p[i], &p[j], &ctx) {
                    e += q.n as i128 * q.o as i128;
                }
            }
            e += pieces::walls(&p[i], &ctx).2;
        }
        e
    }

    /// The same figure as `deepest_overlap`, found through the neighbour grid (for large worlds).
    pub fn deepest_overlap_grid(&self) -> i64 {
        let ctx = self.ctx();
        let p = &self.pieces;
        let grid = Grid::build(p, ctx.wp, ctx.yf, false);
        let mut worst = 0i64;
        for (i, a) in p.iter().enumerate() {
            worst = worst.max(a.y + a.r - ctx.yf);
            grid.for_each(a.x, a.y, |j| {
                if j <= i {
                    return;
                }
                let b = &p[j];
                let mut dx = b.x - a.x;
                let half = ctx.wp / 2;
                if dx > half {
                    dx -= ctx.wp;
                } else if dx < -half {
                    dx += ctx.wp;
                }
                let dy = b.y - a.y;
                let rs = a.r + b.r;
                if dx.abs() > rs || dy.abs() > rs {
                    return;
                }
                let d = pieces::isqrt((dx * dx + dy * dy) as u64) as i64;
                worst = worst.max(rs - d);
            });
        }
        worst
    }

    pub fn deepest_overlap(&self) -> i64 {
        let ctx = self.ctx();
        let p = &self.pieces;
        let mut worst = 0i64;
        for i in 0..p.len() {
            let a = &p[i];
            worst = worst.max(a.y + a.r - ctx.yf);
            for j in i + 1..p.len() {
                let b = &p[j];
                let mut dx = b.x - a.x;
                let half = ctx.wp / 2;
                if dx > half {
                    dx -= ctx.wp;
                } else if dx < -half {
                    dx += ctx.wp;
                }
                let dy = b.y - a.y;
                let rs = a.r + b.r;
                if dx.abs() > rs || dy.abs() > rs {
                    continue;
                }
                let d = pieces::isqrt((dx * dx + dy * dy) as u64) as i64;
                worst = worst.max(rs - d);
            }
        }
        worst
    }

    pub fn reach_count(&self) -> u64 {
        pieces::count_reach(&self.pieces, &self.ctx())
    }
}
