//! Materials and reactions as data tables. Rules read these rows; no rule reads a name.

#[derive(Clone, Debug)]
pub struct Material {
    pub name: &'static str,
    pub hardness: f64,
    pub energy: f64,
    pub harm: f64,
    pub smell: u8,
    pub colour: u8,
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
    fn finish(&mut self) {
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

fn m(name: &'static str, hardness: f64, energy: f64, harm: f64, smell: u8, colour: u8) -> Material {
    Material { name, hardness, energy, harm, smell, colour }
}

/// Table A, or table B (`b == true`): same rows with smells of the two pulps swapped, nut case hardness 2,
/// bark hardness 8 and every colour moved one step on. The reaction rows are the same rows.
pub fn table(b: bool) -> Tables {
    let mut mats = vec![
        m("flesh", 2.0, 0.0, 0.0, 1, 1),
        m("tooth", 6.0, 0.0, 0.0, 0, 0),
        m("sweet pulp", 0.2, 3.0, 0.0, 2, 2),
        // Lead, 26 Nov: doses reworked by hand against healing (0.1 a day). A berry was 0.15 and a rotten fruit
        // 0.10, so one a day killed. Now a berry costs 0.05 and a rotten fruit 0.02.
        m("bitter pulp", 0.2, 2.0, 0.001, 3, 2),
        m("nut case", 8.0, 0.0, 0.0, 0, 3),
        m("nut kernel", 1.0, 8.0, 0.0, 4, 4),
        m("grub flesh", 0.5, 5.0, 0.0, 5, 4),
        m("rotten pulp", 0.1, 1.0, 0.0002, 6, 3),
        m("bark", 1.5, 0.0, 0.0, 7, 3),
        m("wood", 4.0, 0.0, 0.0, 7, 3),
        m("stone", 20.0, 0.0, 0.0, 0, 5),
        m("water", 0.0, 0.0, 0.0, 0, 0),
        // Step 2: a real poison. One 20 g cap costs 0.30 damage.
        m("pale flesh", 0.3, 2.0, 0.015, 6, 0),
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
    t.finish();
    t
}
