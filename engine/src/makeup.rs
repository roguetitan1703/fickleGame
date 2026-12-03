// Law L9: from what a piece is made of to its properties. The arithmetic is that of
// docs/spec/worked/L9.py (`derive`), operation for operation: every division of whole numbers
// that are not negative, `>>` rounding down (also below zero), the whole-number square root.
//
// What a piece holds for this law (`Make`) is kept apart from `Piece`, in the world's order of
// pieces. At the start of each step every piece that is `on` has its radius, weight, stiffness,
// adhesion, passage, permeability, capacity and light numbers set from what it holds.
use crate::pieces::{isqrt, Piece};
use crate::world::{World, CHEMISTRY, DIVIDE, MAKEUP};

pub const ONE: i64 = 1024;
/// Built matter in 1,024ths of a cell at normal packing (trial).
pub const VOL: i64 = 23_320_000;
/// Weight in water of A and B, lift of C, and the scale (trial).
pub const WA: i64 = 12;
pub const WB: i64 = 7;
pub const WC: i64 = 2;
pub const WS: u32 = 21;
pub const SMIN: i64 = 64;
pub const PMIN: i64 = 64;
pub const PT0: i64 = 410;
pub const KT: i64 = 2;
pub const KC: i64 = 144;
pub const KH: i64 = 8;
pub const KS: i64 = 96;
pub const RMIN: i64 = 4096;
pub const RMAX: i64 = 1 << 20;
/// The greatest water a piece may hold against its normal amount, in 1,024ths (law L9's limits
/// on `T * sw`).
pub const SW_MAX: i64 = 4096;

/// What a piece holds for laws L9 and L10. `on` says the piece is made by law L9 (the lead's
/// program: `'sw' in a`); the water `sw` in 1,024ths; permeability and adhesion of the front and
/// back half, and the sealing, each 0 to 1,024; the amount of built matter at which the drive
/// to divide is on (0: never) and the share the front daughter takes (0 to 1,024).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Make {
    pub on: bool,
    pub sw: i64,
    pub perm: [i64; 2],
    pub adh: [i64; 2],
    pub seal: i64,
    pub divide_at: i64,
    pub share: i64,
    /// The step the piece was made (saved only when law L10 is on).
    pub born: u64,
}

impl Default for Make {
    fn default() -> Make {
        Make { on: false, sw: ONE, perm: [ONE, ONE], adh: [ONE, ONE], seal: 0, divide_at: 0, share: 0, born: 0 }
    }
}

/// What law L9 gives a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Props {
    pub r: i64,
    pub w: i64,
    pub s: i64,
    pub smax: i64,
    pub pt: i64,
    pub pf: i64,
    pub pb: i64,
    pub af: i64,
    pub ab: i64,
    pub kt: i64,
    pub opt: [[i64; 3]; 2],
}

/// `derive` of L9.py. `built` is A, B, C (not negative); `sw` is 1 to `SW_MAX`.
pub fn derive(built: [i64; 3], sw: i64, perm: [i64; 2], adh: [i64; 2], seal: i64) -> Props {
    derive_k(built, sw, perm, adh, seal, KT)
}

/// `derive` with the capacity of a unit of built B `kt` (a value of the world).
pub fn derive_k(built: [i64; 3], sw: i64, perm: [i64; 2], adh: [i64; 2], seal: i64, kt: i64) -> Props {
    let [a_, b_, c_] = built;
    let t = a_ + b_ + c_;
    if t == 0 {
        return Props {
            r: RMIN,
            w: 0,
            s: SMIN,
            smax: 0,
            pt: PT0,
            pf: PMIN,
            pb: PMIN,
            af: 0,
            ab: 0,
            kt,
            opt: [[0; 3]; 2],
        };
    }
    let a = (a_ * ONE) / t;
    let b = (b_ * ONE) / t;
    let c = (c_ * ONE) / t;
    let pk = (ONE * ONE) / sw;
    let vk = ((t as i128 * sw as i128) / (VOL as i128 * ONE as i128)) as i64;
    // above 2^30 the radius is the greatest in any case (it is reached at about 2^20), and
    // `vk << 28` stays in 63 bits below it
    let r = if vk >= 1 << 30 { RMAX } else { (isqrt(((vk << 28) / 201) as u64) as i64).clamp(RMIN, RMAX) };
    let w = (WA * a_ + WB * b_ - WC * c_) >> WS;
    let s = (SMIN + ((a * pk) >> 10) * 3).min(ONE);
    let smax = ((4 * b * pk) >> 10).min(ONE);
    let heat = (pk * KH) >> 10;
    let sc = (a * pk * KS) >> 20;
    Props {
        r,
        w,
        s,
        smax,
        pt: (PT0 * (ONE - seal.min(smax))) >> 10,
        pf: PMIN.max(perm[0].min(smax)),
        pb: PMIN.max(perm[1].min(smax)),
        af: adh[0].min(smax),
        ab: adh[1].min(smax),
        kt,
        opt: [[(b * pk * KC) >> 20, heat, sc], [(c * pk * KC) >> 20, heat, sc]],
    }
}

/// Law L9 at the start of a step: the properties of every piece that is `on`, from what it
/// holds. Returns true if any radius or passage changed (so that paths and places must be
/// worked again).
pub fn derive_all(world: &mut World) -> bool {
    let mut changed = false;
    for i in 0..world.pieces.len() {
        let m = world.mk[i];
        if !m.on {
            continue;
        }
        let d = derive_k(world.chem[i].built, m.sw, m.perm, m.adh, m.seal, world.kt);
        let p: &mut Piece = &mut world.pieces[i];
        if d.r != p.r || d.pt != p.pt as i64 {
            changed = true;
        }
        p.r = d.r;
        p.w = d.w;
        p.s = d.s;
        p.pt = d.pt as u16;
        p.pf = d.pf as u16;
        p.pb = d.pb as u16;
        p.af = d.af;
        p.ab = d.ab;
        world.chem[i].kt = d.kt;
        world.lit[i].opt = d.opt;
    }
    changed
}

impl World {
    /// Turn law L9 on: an error without the chemistry.
    pub fn enable_makeup(&mut self) -> Result<(), String> {
        if self.processes & CHEMISTRY == 0 {
            return Err("the make-up of a piece needs the chemistry".into());
        }
        self.processes |= MAKEUP;
        Ok(())
    }

    /// Turn law L10 on: an error without law L9.
    pub fn enable_divide(&mut self) -> Result<(), String> {
        if self.processes & MAKEUP == 0 {
            return Err("division needs the make-up of a piece".into());
        }
        self.processes |= DIVIDE;
        Ok(())
    }

    /// A piece as `add_made` of L9.py: built matter `built` (A, B, C), water `sw`, the
    /// permeability and adhesion of the front and back half and the sealing; its properties
    /// are those `derive` gives. Its axis is `(ax, ay)`; the energy and the drives of law L5
    /// are set by the caller through `chem[n]`.
    #[allow(clippy::too_many_arguments)]
    pub fn add_made(
        &mut self,
        x: i64,
        y: i64,
        built: [i64; 3],
        sw: i64,
        perm: [i64; 2],
        adh: [i64; 2],
        seal: i64,
        ax: i64,
        ay: i64,
    ) -> Result<usize, String> {
        if built.iter().any(|v| *v < 0) {
            return Err("built matter must not be negative".into());
        }
        if !(1..=SW_MAX).contains(&sw) {
            return Err("sw must be 1 to 4096".into());
        }
        for v in perm.iter().chain(&adh).chain(std::iter::once(&seal)) {
            if !(0..=ONE).contains(v) {
                return Err("levels must be 0 to 1024".into());
            }
        }
        let d = derive_k(built, sw, perm, adh, seal, self.kt);
        let n = self.add_piece_water(x, y, d.r, d.w, d.pt, d.pf, d.pb, ax, ay)? as usize;
        let p = &mut self.pieces[n];
        p.s = d.s;
        p.af = d.af;
        p.ab = d.ab;
        self.chem[n].built = built;
        self.chem[n].kt = d.kt;
        self.lit[n].opt = d.opt;
        self.mk[n] = Make { on: true, sw, perm, adh, seal, divide_at: 0, share: 0, born: self.step };
        Ok(n)
    }
}
