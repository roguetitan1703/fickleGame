//! Loose things. A thing is a bundle of quantities; `label` is for report text only.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Ground,
    Held(u8, u8),
    Inside(u32),
    Under(u32),
    Gone,
}

#[derive(Clone, Debug)]
pub struct Regen {
    pub cap: u32,
    pub every: u32,
    pub timer: u32,
    pub child: usize,
    pub inside: bool,
    /// Seasons (bits) in which it grows; read only in the big world.
    pub seasons: u8,
}

#[derive(Clone, Debug)]
pub struct Thing {
    pub id: u32,
    pub label: &'static str, // report text only
    pub place: Place,
    pub x: i32,
    pub y: i32,
    pub height: f64,
    pub len: f64,
    pub wid: f64,
    pub thick: f64,
    pub skin: f64, // thickness that must be broken through (case, bark); 0 = use thick
    pub end_area: f64,
    pub edge: f64,
    pub weight: f64,
    pub payload: f64, // weight of hidden contents
    pub mat: usize,
    pub attached: bool,
    pub hold: f64,
    pub fixed: bool,
    pub wet: f64,
    pub ground_age: u32,
    pub hang_age: u32,
    pub fall_after: u32,
    pub moved: i64,
    pub plant: i32,
    pub regen: Option<Regen>,
    pub birth: Option<(usize, bool)>, // child made with it: (proto, inside)
    /// Block of the grid this thing is listed in (-1 when it is not on the ground).
    pub blk: i32,
    /// How much shelter it gives the cell it lies in (0 for most things); read only in the big world.
    pub cover: f64,
    /// Its last move was a creature's release or push.
    pub by_creature: bool,
    /// Big world (A2): chance each minute of moving to a random neighbouring land cell.
    pub wander: f64,
    /// Big world (A2): chance each minute of moving 2 cells away from a living creature within 1 m.
    pub shy: f64,
    /// Big world (A2): damage taken by a creature that strikes, pushes, grips or takes in this thing with a
    /// reach shorter than `guard_reach` (metres).
    pub guard: f64,
    pub guard_reach: f64,
    /// Decay (read only when the world's decay is on): minutes it has lain on the ground, not in water and not
    /// attached, since it first lay there; never set back (a change of material keeps it).
    pub lain: u32,
    /// The tick it was made (set by `World::spawn`; a broken thing's pieces keep it).
    pub born: i64,
    /// The root patch it grew on (index into `World::patches`), -1 for none.
    pub site: i32,
    /// docs/LOG.md E19, sizes dealt: the factor its mass was scaled by when it was made (1 unless sizes are dealt; a
    /// broken thing's pieces keep it).
    pub size: f64,
}

impl Thing {
    pub fn new(label: &'static str, len: f64, wid: f64, thick: f64, weight: f64, mat: usize) -> Thing {
        Thing {
            id: 0,
            label,
            place: Place::Ground,
            x: 0,
            y: 0,
            height: 0.0,
            len,
            wid,
            thick,
            skin: 0.0,
            end_area: 0.785 * wid * thick,
            edge: 0.0,
            weight,
            payload: 0.0,
            mat,
            attached: false,
            hold: 0.0,
            fixed: false,
            wet: 0.0,
            ground_age: 0,
            hang_age: 0,
            fall_after: 0,
            moved: -1000,
            plant: -1,
            regen: None,
            birth: None,
            blk: -1,
            cover: 0.0,
            by_creature: false,
            wander: 0.0,
            shy: 0.0,
            guard: 0.0,
            guard_reach: 0.0,
            lain: 0,
            born: 0,
            site: -1,
            size: 1.0,
        }
    }
    pub fn break_thick(&self) -> f64 {
        if self.skin > 0.0 {
            self.skin
        } else {
            self.thick
        }
    }
    pub fn total_weight(&self) -> f64 {
        self.weight + self.payload
    }
}
