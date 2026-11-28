//! Materials and reactions as data tables. Rules read these rows; no rule reads a name.

#[derive(Clone, Debug)]
pub struct Material {
    pub name: &'static str,
    pub hardness: f64,
    /// Food (docs/BODY.md section 6): energy per gram of dry matter, share of water, hours to digest.
    /// All zero for what is not food.
    pub kj_dry: f64,
    pub water: f64,
    pub hours: f64,
    pub harm: f64,
    pub smell: u8,
    pub colour: u8,
    /// Harm that comes later (docs/TESTS.md section 4): damage per kg of dry matter eaten, arriving evenly over the
    /// 60 minutes that begin `late_delay` minutes after eating. Zero for every food of the pen.
    pub late_harm: f64,
    pub late_delay: i64,
    /// Decay (docs/LOG.md E10 step 2; read only when the world's decay is on): minutes a thing of this material may
    /// lie on the ground before it is gone, by what it is made of; 0 = never. Its spoiling, where it has one, is a
    /// `Becomes` row (wet pulp to rotten pulp after 1 day).
    pub gone: u32,
}

#[derive(Clone, Debug)]
pub enum Reaction {
    /// On the ground (not held, not attached, not in a water cell) the material becomes another after `ticks`.
    Becomes { material: usize, to: usize, ticks: u32 },
    /// In a water cell hardness moves evenly to `to_hardness` over `wet_ticks`; out of water it moves back over `dry_ticks`.
    Soak { material: usize, to_hardness: f64, wet_ticks: u32, dry_ticks: u32 },
}

#[derive(Clone, Debug)]
pub struct Tables {
    pub name: &'static str,
    pub mats: Vec<Material>,
    pub reactions: Vec<Reaction>,
    pub soak: Vec<Option<(f64, u32, u32)>>,
    pub becomes: Vec<Option<(usize, u32)>>,
}

impl Tables {
    /// Look a material up by name. Used only by set-up code.
    pub fn id(&self, name: &str) -> usize {
        self.mats.iter().position(|m| m.name == name).expect("material")
    }
    pub fn hardness(&self, mat: usize, wet: f64) -> f64 {
        let h = self.mats[mat].hardness;
        match self.soak[mat] {
            Some((to, _, _)) => h + (to - h) * wet,
            None => h,
        }
    }
    pub fn finish(&mut self) {
        let n = self.mats.len();
        self.soak = vec![None; n];
        self.becomes = vec![None; n];
        for r in &self.reactions {
            match r {
                Reaction::Soak { material, to_hardness, wet_ticks, dry_ticks } => {
                    self.soak[*material] = Some((*to_hardness, *wet_ticks, *dry_ticks));
                }
                Reaction::Becomes { material, to, ticks } => {
                    self.becomes[*material] = Some((*to, *ticks));
                }
            }
        }
    }
}

fn m(name: &'static str, hardness: f64, harm: f64, smell: u8, colour: u8) -> Material {
    Material { name, hardness, kj_dry: 0.0, water: 0.0, hours: 0.0, harm, smell, colour, late_harm: 0.0, late_delay: 0, gone: 0 }
}

/// A food row: the same, with its three food amounts.
fn f(name: &'static str, hardness: f64, kj_dry: f64, water: f64, hours: f64, harm: f64, smell: u8, colour: u8) -> Material {
    Material { name, hardness, kj_dry, water, hours, harm, smell, colour, late_harm: 0.0, late_delay: 0, gone: 0 }
}

/// Fresh weight of one seed, kg (docs/TESTS.md section 2: 11.8 g, so 180 kJ).
pub const SEED_KG: f64 = 0.0118;
/// Damage one bad seed does, later (docs/TESTS.md T4).
pub const BAD_SEED_HARM: f64 = 0.03;

/// The test situations only (docs/TESTS.md sections 2 and 4): rows appended after every other row, so no earlier
/// row changes its number. Builder's choices where the file names no number: the colours and smells (each pair
/// its own), the hardness of the seeds (a kernel's, 1.0) and of thorn (wood's, 4.0). The bad seed's delay is set by
/// the situation.
pub fn add_test_rows(t: &mut Tables) {
    let mut bad = f("bad seed", 1.0, 16.9, 0.10, 8.0, 0.0, 21, 21);
    // BAD_SEED_HARM for one item's dry matter (its water share is 0.10)
    bad.late_harm = BAD_SEED_HARM / (SEED_KG * (1.0 - 0.10));
    let rows = [
        f("seed", 1.0, 16.9, 0.10, 8.0, 0.0, 20, 20),
        bad,
        // no energy and no harm: taken in, it passes out unchanged
        m("empty seed", 1.0, 0.0, 22, 22),
        m("thorn", 4.0, 0.0, 23, 23),
        // a stone of its own colour (T6)
        m("bright stone", 20.0, 0.0, 0, 24),
    ];
    for r in rows {
        t.mats.push(r);
    }
    t.finish();
}

/// Table A, or table B (`b == true`): same rows with smells of the two pulps swapped, nut case hardness 2,
/// bark hardness 8 and every colour moved one step on. The reaction rows are the same rows.
pub fn table(b: bool) -> Tables {
    let mut mats = vec![
        m("flesh", 2.0, 0.0, 1, 1),
        m("tooth", 6.0, 0.0, 0, 0),
        f("sweet pulp", 0.2, 6.6, 0.73, 4.0, 0.0, 2, 2),
        // Lead, 26 Nov: doses reworked by hand against healing (0.1 a day). A berry was 0.15 and a rotten fruit
        // 0.10, so one a day killed. Now a berry costs 0.05 and a rotten fruit 0.02.
        f("bitter pulp", 0.2, 6.6, 0.73, 4.0, 0.001, 3, 2),
        m("nut case", 8.0, 0.0, 0, 3),
        f("nut kernel", 1.0, 16.9, 0.10, 8.0, 0.0, 4, 4),
        f("grub flesh", 0.5, 18.7, 0.66, 4.0, 0.0, 5, 4),
        f("rotten pulp", 0.1, 2.2, 0.73, 4.0, 0.0002, 6, 3),
        m("bark", 1.5, 0.0, 7, 3),
        m("wood", 4.0, 0.0, 7, 3),
        m("stone", 20.0, 0.0, 0, 5),
        m("water", 0.0, 0.0, 0, 0),
        // Step 2: a real poison. One 20 g cap costs 0.30 damage.
        f("pale flesh", 0.3, 10.0, 0.90, 6.0, 0.015, 6, 0),
    ];
    if b {
        let si = mats.iter().position(|x| x.name == "sweet pulp").unwrap();
        let bi = mats.iter().position(|x| x.name == "bitter pulp").unwrap();
        let (ss, bs) = (mats[si].smell, mats[bi].smell);
        mats[si].smell = bs;
        mats[bi].smell = ss;
        let ni = mats.iter().position(|x| x.name == "nut case").unwrap();
        mats[ni].hardness = 2.0;
        let ki = mats.iter().position(|x| x.name == "bark").unwrap();
        mats[ki].hardness = 8.0;
        for x in mats.iter_mut() {
            x.colour += 1;
        }
    }
    let mut t = Tables { name: if b { "B" } else { "A" }, mats, reactions: vec![], soak: vec![], becomes: vec![] };
    let sweet = t.id("sweet pulp");
    let rotten = t.id("rotten pulp");
    let case = t.id("nut case");
    t.reactions.push(Reaction::Becomes { material: sweet, to: rotten, ticks: 1440 });
    t.reactions.push(Reaction::Soak { material: case, to_hardness: 2.0, wet_ticks: 480, dry_ticks: 1440 });
    // decay times by what a thing is made of (docs/HAND-DAY.md section 4); stone, wood, bark, tooth and water never
    for (name, days) in [("sweet pulp", 5), ("bitter pulp", 5), ("rotten pulp", 5), ("flesh", 3), ("grub flesh", 3), ("pale flesh", 3), ("nut kernel", 120), ("nut case", 120)] {
        set_gone(&mut t, name, days);
    }
    t.finish();
    t
}

/// Set-up: a material's decay time in days.
fn set_gone(t: &mut Tables, name: &str, days: u32) {
    let i = t.id(name);
    t.mats[i].gone = days * 1440;
}

/// Decay on (docs/LOG.md E10 step 2): wet bitter pulp spoils as sweet pulp does, after 1 day on the ground, into its
/// own rotten row appended after every other row (so no earlier row changes its number). Energy a third, as sweet pulp
/// to rotten pulp; harm 0.001 + 0.0002 (rotten pulp's added harm): PROVISIONAL, the lead to decide (see the report).
/// Builder's choices: hardness 0.1 (rotten pulp's), smell 13, colour 13 (table B one on).
pub fn add_decay_rows(t: &mut Tables) {
    let shift = if t.name == "B" { 1 } else { 0 };
    let mut r = f("rotten bitter pulp", 0.1, 2.2, 0.73, 4.0, ROTTEN_BITTER_HARM, 13, 13 + shift);
    r.gone = 5 * 1440;
    t.mats.push(r);
    let (bitter, rotten) = (t.id("bitter pulp"), t.id("rotten bitter pulp"));
    t.reactions.push(Reaction::Becomes { material: bitter, to: rotten, ticks: 1440 });
    t.finish();
}

/// docs/LOG.md E16 change `root`: two rows appended after every other row when the change happens (so no earlier row
/// changes its number): the root (the tuber's water share and digestion time, no harm, decays as tuber flesh does, 20
/// days on the ground) and the skin of a root spot (not food, never decays). Builder's choices: the root's energy per
/// gram of dry matter is the tuber's (14.0; a root of 40 g then holds 140 kJ); hardness 1.0 for both (tuber flesh's,
/// comb wall's); smells and colours 14 and 15, numbers no other row has. Returns (root, skin).
pub fn add_root_rows(t: &mut Tables) -> (usize, usize) {
    let tuber = &t.mats[t.id("tuber flesh")];
    let mut root = f("root", 1.0, ROOT_KJ_DRY, tuber.water, tuber.hours, 0.0, 14, 14);
    root.gone = tuber.gone;
    t.mats.push(root);
    t.mats.push(m("root skin", ROOT_SKIN_HARD, 0.0, 15, 15));
    t.finish();
    (t.mats.len() - 2, t.mats.len() - 1)
}

/// marked: the root's energy per gram of dry matter (the tuber's).
pub const ROOT_KJ_DRY: f64 = 14.0;
/// marked: hardness of a root spot's skin (see `World::place_roots` for what each bare limb drives into it).
pub const ROOT_SKIN_HARD: f64 = 1.0;

/// docs/LOG.md E16 change `harm-stand`: the stand fruit's own material, appended when the change happens: sweet pulp's
/// row with bitter pulp's harm per gram, spoiling to rotten pulp after a day on the ground as sweet pulp does. Returns its
/// number.
pub fn add_stand_pulp_row(t: &mut Tables) -> usize {
    let mut r = t.mats[t.id("sweet pulp")].clone();
    r.name = "stand pulp";
    r.harm = t.mats[t.id("bitter pulp")].harm;
    t.mats.push(r);
    let (n, rotten) = (t.mats.len() - 1, t.id("rotten pulp"));
    t.reactions.push(Reaction::Becomes { material: n, to: rotten, ticks: 1440 });
    t.finish();
    n
}

/// marked: the lead's to decide. Harm per gram of rotten bitter pulp (bitter pulp 0.001 plus rotten pulp's 0.0002).
pub const ROTTEN_BITTER_HARM: f64 = 0.0012;

/// Big world only (milestone 2, build A2): rows for leaves, root patches, hoppers and hives, appended after the
/// rows above so every earlier row keeps its number. Table B moves these colours one step on too.
/// Builder's choices where the design names no number: smells of the case materials and of leaf mould, every
/// colour, the hardness of comb (0.5).
pub fn add_big_rows(t: &mut Tables) {
    let shift = if t.name == "B" { 1 } else { 0 };
    let rows = [
        f("leaf", 0.1, 11.5, 0.67, 15.0, 0.0, 8, 6 + shift),
        m("leaf mould", 0.1, 0.0, 12, 7 + shift),
        m("tough stalk", 3.0, 0.0, 7, 8 + shift),
        f("tuber flesh", 1.0, 14.0, 0.75, 8.0, 0.0, 9, 9 + shift),
        f("hopper flesh", 0.5, 18.7, 0.66, 4.0, 0.0, 10, 10 + shift),
        m("comb wall", 1.0, 0.0, 0, 11 + shift),
        f("comb", 0.5, 16.0, 0.20, 2.0, 0.0, 11, 12 + shift),
    ];
    for r in rows {
        t.mats.push(r);
    }
    let (leaf, mould) = (t.id("leaf"), t.id("leaf mould"));
    // a leaf on the ground turns to leaf mould after 30 days
    t.reactions.push(Reaction::Becomes { material: leaf, to: mould, ticks: 30 * 1440 });
    // decay times (docs/HAND-DAY.md section 4). Tuber flesh: the lead, docs/LOG.md E10, a tuber out of its tuft is gone
    // after 20 days on the ground (inside a tuft it lies nowhere and the tuft's own time holds).
    for (name, days) in [("leaf", 20), ("leaf mould", 20), ("tough stalk", 20), ("hopper flesh", 3), ("comb wall", 120), ("comb", 120), ("tuber flesh", 20)] {
        set_gone(t, name, days);
    }
    t.finish();
}
