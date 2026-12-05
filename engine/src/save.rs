use crate::pieces::Q;
use crate::world::{Params, World};

pub fn to_bytes(w: &World) -> Vec<u8> {
    let mut b = Vec::with_capacity(64 + w.cells.len() * 8);
    b.extend_from_slice(b"FKW1");
    b.extend_from_slice(&w.params.width.to_le_bytes());
    b.extend_from_slice(&w.params.height.to_le_bytes());
    b.extend_from_slice(&w.params.species.to_le_bytes());
    b.extend_from_slice(&w.params.den.to_le_bytes());
    for n in &w.params.num {
        b.extend_from_slice(&n.to_le_bytes());
    }
    b.extend_from_slice(&w.params.seed.to_le_bytes());
    b.extend_from_slice(&w.step.to_le_bytes());
    // A world with no pieces keeps the bytes it always had: the movement flag is written
    // only when there are pieces.
    let procs = if w.pieces.is_empty() {
        w.processes
            & (crate::world::SPREAD | crate::world::OBSTRUCT | crate::world::EXCHANGE | crate::world::CHEMISTRY
                | crate::world::LIGHT | crate::world::SCATTER | crate::world::DIGEST
                | crate::world::HEAT | crate::world::MAKEUP | crate::world::DIVIDE | crate::world::CIRCULATE | crate::world::TURN
                | crate::world::GENOME | crate::world::COPY)
    } else {
        w.processes
    };
    b.extend_from_slice(&procs.to_le_bytes());
    // The file keeps the old order, (y*w + x)*k + s, whatever the memory layout.
    let k = w.params.species as usize;
    let n = w.params.width as usize * w.params.height as usize;
    for i in 0..n {
        for s in 0..k {
            b.extend_from_slice(&w.cells[s * n + i].to_le_bytes());
        }
    }
    if !w.pieces.is_empty() {
        b.extend_from_slice(b"PCS1");
        b.extend_from_slice(&(w.pieces.len() as u64).to_le_bytes());
        for p in &w.pieces {
            b.extend_from_slice(&p.n.to_le_bytes());
            for v in [p.x, p.y, p.r, p.w, p.s, p.ux, p.uy, p.qx, p.qy] {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
        let extra = !w.bonds.is_empty()
            || w.pieces.iter().any(|p| p.ax != Q || p.ay != 0 || p.qt != 0 || p.af != 0 || p.ab != 0);
        if extra {
            b.extend_from_slice(b"PCS2");
            for p in &w.pieces {
                for v in [p.ax, p.ay, p.qt, p.af, p.ab] {
                    b.extend_from_slice(&v.to_le_bytes());
                }
            }
            b.extend_from_slice(b"BND1");
            b.extend_from_slice(&(w.bonds.len() as u64).to_le_bytes());
            for bd in &w.bonds {
                b.extend_from_slice(&(bd.i as u64).to_le_bytes());
                b.extend_from_slice(&(bd.j as u64).to_le_bytes());
                for pl in &bd.pl {
                    for v in pl {
                        b.extend_from_slice(&v.to_le_bytes());
                    }
                }
                b.extend_from_slice(&(bd.fi as u64).to_le_bytes());
                b.extend_from_slice(&(bd.fj as u64).to_le_bytes());
            }
        }
    }
    // Law L4: written only when something in it differs from the defaults.
    let k = w.params.species as usize;
    let water = w.ease.iter().any(|e| *e != 1024)
        || w.pieces.iter().any(|p| p.pt != 1024 || p.pf > 0 || p.pb > 0)
        || w.pools.iter().any(|m| *m > 0);
    if water {
        b.extend_from_slice(b"PCS3");
        for e in &w.ease {
            b.extend_from_slice(&e.to_le_bytes());
        }
        for (i, p) in w.pieces.iter().enumerate() {
            for v in [p.pt as i64, p.pf as i64, p.pb as i64] {
                b.extend_from_slice(&v.to_le_bytes());
            }
            for s in 0..k {
                b.extend_from_slice(&w.pools[i * k + s].to_le_bytes());
            }
        }
    }
    // Law L5: written only when something in it differs from the defaults.
    let chm = w.kself != [1, 1, 1] || w.light > 0 || w.chem.iter().any(|c| c.any());
    if chm {
        b.extend_from_slice(b"CHM1");
        for v in w.kself.iter().chain(std::iter::once(&w.light)) {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for c in &w.chem {
            for v in c
                .built
                .iter()
                .chain([&c.e, &c.kd, &c.kt])
                .chain(&c.red)
                .chain(&c.oxi)
                .chain(&c.syn)
                .chain(&c.brk)
                .chain([&c.income])
            {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
    }
    // Law L6: written only when something in it differs from the defaults.
    let lit = w.l0 != [0, 0]
        || w.kw != [32, 4]
        || w.hours != [(1024, 0)]
        || w.per != 1
        || w.entered > 0
        || w.left > 0
        || w.lit.iter().any(|l| l.any());
    if lit {
        b.extend_from_slice(b"LIT1");
        for v in w.l0.iter().chain(w.kw.iter()) {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&w.per.to_le_bytes());
        b.extend_from_slice(&(w.hours.len() as u64).to_le_bytes());
        for (a, k) in &w.hours {
            b.extend_from_slice(&a.to_le_bytes());
            b.extend_from_slice(&k.to_le_bytes());
        }
        b.extend_from_slice(&w.entered.to_le_bytes());
        b.extend_from_slice(&w.left.to_le_bytes());
        for l in &w.lit {
            for v in l.opt.iter().flatten().chain([&l.lf, &l.lb]) {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
    }
    // Law L8: written only when the process is on.
    if w.processes & crate::world::HEAT != 0 {
        b.extend_from_slice(b"HET1");
        for v in [w.hs as i64, w.ks, w.t0, w.tds, w.gone] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for v in &w.hb {
            b.extend_from_slice(&v.to_le_bytes());
        }
    }
    // Laws L9 and L10: written only when law L9 is on.
    if w.processes & crate::world::MAKEUP != 0 {
        b.extend_from_slice(b"MKE1");
        for v in [w.max_pieces as u64, w.divided, w.refused, w.removed, w.free.len() as u64] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for v in &w.free {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for m in &w.mk {
            for v in [m.on as i64, m.sw, m.perm[0], m.perm[1], m.adh[0], m.adh[1], m.seal, m.divide_at, m.share] {
                b.extend_from_slice(&v.to_le_bytes());
            }
            // the step the piece was made: only when law L10 is on
            if w.processes & crate::world::DIVIDE != 0 {
                b.extend_from_slice(&m.born.to_le_bytes());
            }
        }
    }
    // Law L11: the five numbers of the trial flow, written only when there is a flow.
    if w.cw != 0 {
        b.extend_from_slice(b"CIR1");
        for v in [w.cw, w.cd, w.cs, w.cq, w.nc] {
            b.extend_from_slice(&v.to_le_bytes());
        }
    }
    // Build B016: the three constants, written only when one differs from its trial value.
    if w.kt != crate::makeup::KT || w.kd != crate::chem::KD || w.kl != 1 {
        b.extend_from_slice(b"CON1");
        for v in [w.kt, w.kd, w.kl] {
            b.extend_from_slice(&v.to_le_bytes());
        }
    }
    // Law L12: written only when the process is on, after everything else.
    if w.processes & crate::world::GENOME != 0 {
        use crate::genome::GMAX;
        b.extend_from_slice(b"GEN1");
        b.extend_from_slice(&w.gspent.to_le_bytes());
        b.extend_from_slice(&w.gcut.to_le_bytes());
        b.extend_from_slice(&(w.genomes.len() as u64).to_le_bytes());
        for gs in &w.genomes {
            b.extend_from_slice(&(gs.len() as u64).to_le_bytes());
            for g in gs {
                for v in [g.th as i64, g.ns as i64] {
                    b.extend_from_slice(&v.to_le_bytes());
                }
                for t in 0..g.ns as usize {
                    b.extend_from_slice(&(g.site[t] as i64).to_le_bytes());
                    b.extend_from_slice(&(g.wt[t] as i64).to_le_bytes());
                }
                for v in [g.prod as i64, g.mk as i64, g.dk as i64] {
                    b.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
        for i in 0..w.pieces.len() {
            let gid = w.gid[i] as u64;
            b.extend_from_slice(&gid.to_le_bytes());
            if gid != 0 {
                for j in 0..w.genomes[gid as usize - 1].len() {
                    b.extend_from_slice(&w.gp[i * GMAX + j].to_le_bytes());
                }
            }
        }
    }
    // Law L13: written only when the process is on, after the genome section.
    if w.processes & crate::world::COPY != 0 {
        b.extend_from_slice(b"CPY1");
        for v in [w.copy_err, w.cp_errors, w.cp_nothings, w.cp_full] {
            b.extend_from_slice(&v.to_le_bytes());
        }
    }
    b
}

pub fn save(w: &World, path: &str) -> Result<(), String> {
    std::fs::write(path, to_bytes(w)).map_err(|e| format!("write {}: {}", path, e))
}

struct Rd<'a> {
    b: &'a [u8],
    p: usize,
}
impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.p + n > self.b.len() {
            return Err("file too short".into());
        }
        let r = &self.b[self.p..self.p + n];
        self.p += n;
        Ok(r)
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
}

pub fn load(path: &str) -> Result<World, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {}: {}", path, e))?;
    let mut r = Rd { b: &bytes, p: 0 };
    if r.take(4)? != b"FKW1" {
        return Err("bad magic".into());
    }
    let width = r.u32()?;
    let height = r.u32()?;
    let species = r.u32()?;
    let den = r.u64()?;
    if species < 1 || species > 16 {
        return Err("species must be 1 to 16".into());
    }
    let mut num = Vec::new();
    for _ in 0..species {
        num.push(r.u64()?);
    }
    let seed = r.u64()?;
    let step = r.u64()?;
    let processes = r.u32()?;
    let params = Params { width, height, species, den, num, seed };
    let mut w = World::new(params)?;
    w.step = step;
    // A world saved with no pieces does not record the movement flag (so that its bytes are
    // those of E001). After loading, movement is on; if pieces follow, the saved flags are used.
    w.processes = processes | crate::world::MOVE;
    let k = w.params.species as usize;
    let n = w.params.width as usize * w.params.height as usize;
    for i in 0..n {
        for s in 0..k {
            w.cells[s * n + i] = r.u64()? as i64;
        }
    }
    let mut magic: Option<[u8; 4]> = None;
    if r.p < bytes.len() {
        let m: [u8; 4] = r.take(4)?.try_into().unwrap();
        if &m != b"PCS1" && &m != b"PCS3" && &m != b"CHM1" && &m != b"LIT1" && &m != b"HET1" && &m != b"MKE1" && &m != b"CIR1" && &m != b"CON1" && &m != b"GEN1" {
            return Err("bad pieces magic".into());
        }
        magic = Some(m);
    }
    if magic == Some(*b"PCS1") {
        let count = r.u64()?;
        w.processes = processes;
        for _ in 0..count {
            let n = r.u64()?;
            let mut v = [0i64; 9];
            for e in v.iter_mut() {
                *e = r.u64()? as i64;
            }
            w.pieces.push(crate::pieces::Piece {
                n,
                x: v[0],
                y: v[1],
                r: v[2],
                w: v[3],
                s: v[4],
                ux: v[5],
                uy: v[6],
                qx: v[7],
                qy: v[8],
                ax: crate::pieces::Q,
                ay: 0,
                qt: 0,
                af: 0,
                ab: 0,
                pt: 1024,
                pf: 0,
                pb: 0,
            });
        }
        w.pools.resize(w.pieces.len() * k, 0);
        w.chem.resize(w.pieces.len(), Default::default());
        w.lit.resize(w.pieces.len(), Default::default());
        w.mk.resize(w.pieces.len(), Default::default());
        magic = None;
        if r.p < bytes.len() {
            let m: [u8; 4] = r.take(4)?.try_into().unwrap();
            if &m != b"PCS2" && &m != b"PCS3" && &m != b"CHM1" && &m != b"LIT1" && &m != b"HET1" && &m != b"MKE1" && &m != b"CIR1" && &m != b"CON1" && &m != b"GEN1" {
                return Err("bad pieces magic".into());
            }
            magic = Some(m);
        }
        if magic == Some(*b"PCS2") {
            magic = None;
            for p in w.pieces.iter_mut() {
                p.ax = r.u64()? as i64;
                p.ay = r.u64()? as i64;
                p.qt = r.u64()? as i64;
                p.af = r.u64()? as i64;
                p.ab = r.u64()? as i64;
            }
            if r.take(4)? != b"BND1" {
                return Err("bad bonds magic".into());
            }
            let nb = r.u64()?;
            for _ in 0..nb {
                let i = r.u64()? as usize;
                let j = r.u64()? as usize;
                let mut pl = [[0i64; 4]; 2];
                for k in pl.iter_mut() {
                    for e in k.iter_mut() {
                        *e = r.u64()? as i64;
                    }
                }
                let fi = r.u64()? != 0;
                let fj = r.u64()? != 0;
                if i >= w.pieces.len() || j >= w.pieces.len() {
                    return Err("bond names a missing piece".into());
                }
                w.bonds.push(crate::pieces::Bond { i, j, pl, fi, fj });
            }
            if r.p < bytes.len() {
                let m: [u8; 4] = r.take(4)?.try_into().unwrap();
                if &m != b"PCS3" && &m != b"CHM1" && &m != b"LIT1" && &m != b"HET1" && &m != b"MKE1" && &m != b"CIR1" && &m != b"CON1" && &m != b"GEN1" {
                    return Err("bad pieces magic".into());
                }
                magic = Some(m);
            }
        }
    }
    if magic == Some(*b"PCS3") {
        for e in w.ease.iter_mut() {
            *e = r.u64()? as i64;
        }
        for i in 0..w.pieces.len() {
            w.pieces[i].pt = r.u64()? as u16;
            w.pieces[i].pf = r.u64()? as u16;
            w.pieces[i].pb = r.u64()? as u16;
            for s in 0..k {
                w.pools[i * k + s] = r.u64()? as i64;
            }
        }
        magic = None;
        if r.p < bytes.len() {
            let m: [u8; 4] = r.take(4)?.try_into().unwrap();
            if &m != b"CHM1" && &m != b"LIT1" && &m != b"HET1" && &m != b"MKE1" && &m != b"CIR1" && &m != b"CON1" && &m != b"GEN1" {
                return Err("bad chemistry magic".into());
            }
            magic = Some(m);
        }
    }
    if magic == Some(*b"CHM1") {
        for v in w.kself.iter_mut() {
            *v = r.u64()? as i64;
        }
        w.light = r.u64()? as i64;
        for i in 0..w.pieces.len() {
            let mut v = [0i64; 19];
            for e in v.iter_mut() {
                *e = r.u64()? as i64;
            }
            let c = &mut w.chem[i];
            c.built = [v[0], v[1], v[2]];
            c.e = v[3];
            c.kd = v[4];
            c.kt = v[5];
            c.red = [v[6], v[7], v[8]];
            c.oxi = [v[9], v[10], v[11]];
            c.syn = [v[12], v[13], v[14]];
            c.brk = [v[15], v[16], v[17]];
            c.income = v[18];
        }
    }
    if magic == Some(*b"CHM1") {
        magic = None;
        if r.p < bytes.len() {
            let m: [u8; 4] = r.take(4)?.try_into().unwrap();
            if &m != b"LIT1" && &m != b"HET1" && &m != b"MKE1" && &m != b"CIR1" && &m != b"CON1" && &m != b"GEN1" {
                return Err("bad light magic".into());
            }
            magic = Some(m);
        }
    }
    if magic == Some(*b"LIT1") {
        for v in w.l0.iter_mut().chain(w.kw.iter_mut()) {
            *v = r.u64()? as i64;
        }
        w.per = r.u64()? as i64;
        let nh = r.u64()? as usize;
        w.hours.clear();
        for _ in 0..nh {
            let a = r.u64()? as i64;
            let k = r.u64()? as i64;
            w.hours.push((a, k));
        }
        w.entered = r.u64()? as i64;
        w.left = r.u64()? as i64;
        w.lit.resize(w.pieces.len(), Default::default());
        for i in 0..w.pieces.len() {
            let mut v = [0i64; 8];
            for e in v.iter_mut() {
                *e = r.u64()? as i64;
            }
            let l = &mut w.lit[i];
            l.opt = [[v[0], v[1], v[2]], [v[3], v[4], v[5]]];
            l.lf = v[6];
            l.lb = v[7];
        }
        magic = None;
        if r.p < bytes.len() {
            let m: [u8; 4] = r.take(4)?.try_into().unwrap();
            if &m != b"HET1" && &m != b"MKE1" && &m != b"CIR1" && &m != b"CON1" && &m != b"GEN1" {
                return Err("bad heat magic".into());
            }
            magic = Some(m);
        }
    }
    if magic == Some(*b"HET1") {
        w.hs = r.u64()? as u32;
        w.ks = r.u64()? as i64;
        w.t0 = r.u64()? as i64;
        w.tds = r.u64()? as i64;
        w.gone = r.u64()? as i64;
        let (wd, ht) = (w.params.width as usize, w.params.height as usize);
        if w.hs > 4 || wd % (1 << w.hs) != 0 || ht % (1 << w.hs) != 0 {
            return Err("the width and depth of the world must be whole blocks".into());
        }
        let nb = (wd >> w.hs) * (ht >> w.hs);
        w.hb.clear();
        for _ in 0..nb {
            w.hb.push(r.u64()? as i64);
        }
        magic = None;
        if r.p < bytes.len() {
            let m: [u8; 4] = r.take(4)?.try_into().unwrap();
            if &m != b"MKE1" && &m != b"CIR1" && &m != b"CON1" && &m != b"GEN1" {
                return Err("bad make-up magic".into());
            }
            magic = Some(m);
        }
    }
    if magic == Some(*b"MKE1") {
        w.max_pieces = r.u64()? as usize;
        w.divided = r.u64()?;
        w.refused = r.u64()?;
        w.removed = r.u64()?;
        let nf = r.u64()? as usize;
        for _ in 0..nf {
            w.free.push(r.u64()?);
        }
        w.mk.resize(w.pieces.len(), Default::default());
        for i in 0..w.pieces.len() {
            let mut v = [0i64; 9];
            for e in v.iter_mut() {
                *e = r.u64()? as i64;
            }
            if v[0] > 1 || !(1..=crate::makeup::SW_MAX).contains(&v[1]) {
                return Err("bad make-up of a piece".into());
            }
            if v[2..7].iter().any(|x| !(0..=1024).contains(x)) {
                return Err("levels must be 0 to 1024".into());
            }
            if !(0..=1024).contains(&v[8]) || v[7] < 0 {
                return Err("bad drive to divide".into());
            }
            w.mk[i] = crate::makeup::Make {
                on: v[0] == 1,
                sw: v[1],
                perm: [v[2], v[3]],
                adh: [v[4], v[5]],
                seal: v[6],
                divide_at: v[7],
                share: v[8],
                born: 0,
            };
            if processes & crate::world::DIVIDE != 0 {
                w.mk[i].born = r.u64()?;
            }
        }
        magic = None;
        if r.p < bytes.len() {
            let m: [u8; 4] = r.take(4)?.try_into().unwrap();
            if &m != b"CIR1" && &m != b"CON1" && &m != b"GEN1" {
                return Err("bad circulation magic".into());
            }
            magic = Some(m);
        }
    }
    if magic == Some(*b"CIR1") {
        let mut v = [0i64; 5];
        for e in v.iter_mut() {
            *e = r.u64()? as i64;
        }
        if v[0] == 0 {
            return Err("a circulation section with no flow".into());
        }
        w.set_circulation(v[0], v[1], v[2], v[3], v[4])?;
        magic = None;
        if r.p < bytes.len() {
            let m: [u8; 4] = r.take(4)?.try_into().unwrap();
            if &m != b"CON1" && &m != b"GEN1" {
                return Err("bad constants magic".into());
            }
            magic = Some(m);
        }
    }
    if magic == Some(*b"CON1") {
        let mut v = [0i64; 3];
        for e in v.iter_mut() {
            *e = r.u64()? as i64;
        }
        w.set_constants(v[0], v[1], v[2])?;
        if v[0] == crate::makeup::KT && v[1] == crate::chem::KD && v[2] == 1 {
            return Err("a constants section with the trial values".into());
        }
        magic = None;
        if r.p < bytes.len() {
            let m: [u8; 4] = r.take(4)?.try_into().unwrap();
            if &m != b"GEN1" {
                return Err("bad genome magic".into());
            }
            magic = Some(m);
        }
    }
    if magic == Some(*b"GEN1") {
        use crate::genome::{Gene, GMAX, SMAX};
        if processes & crate::world::GENOME == 0 {
            return Err("a genome section in a world without the genome of law L12".into());
        }
        w.gspent = r.u64()? as i64;
        w.gcut = r.u64()?;
        let ng = r.u64()? as usize;
        for _ in 0..ng {
            let n = r.u64()? as usize;
            if !(1..=GMAX).contains(&n) {
                return Err("a genome must hold 1 to 64 genes".into());
            }
            let mut gs = Vec::with_capacity(n);
            for _ in 0..n {
                let th = r.u64()? as i64;
                let ns = r.u64()? as i64;
                if !(-32768..=32767).contains(&th) || !(0..=SMAX as i64).contains(&ns) {
                    return Err("bad gene".into());
                }
                let mut g = Gene::new(th, &[], 0, 0, 0);
                g.ns = ns as u8;
                for t in 0..ns as usize {
                    let (p, wt) = (r.u64()? as i64, r.u64()? as i64);
                    if !(0..=65535).contains(&p) || !(-1024..=1024).contains(&wt) {
                        return Err("bad site".into());
                    }
                    g.site[t] = p as u16;
                    g.wt[t] = wt as i16;
                }
                let (prod, mk, dk) = (r.u64()? as i64, r.u64()? as i64, r.u64()? as i64);
                if !(0..=65535).contains(&prod) || !(0..=65535).contains(&mk) || !(0..=1024).contains(&dk) {
                    return Err("bad product".into());
                }
                g.prod = prod as u16;
                g.mk = mk as u16;
                g.dk = dk as u16;
                gs.push(g);
            }
            w.genomes.push(gs);
        }
        w.gid = vec![0; w.pieces.len()];
        w.gp = vec![0; w.pieces.len() * GMAX];
        for i in 0..w.pieces.len() {
            let gid = r.u64()?;
            if gid as usize > w.genomes.len() {
                return Err("a piece names a genome that is not in the table".into());
            }
            w.gid[i] = gid as u32;
            if gid != 0 {
                for j in 0..w.genomes[gid as usize - 1].len() {
                    let v = r.u64()? as i64;
                    if v < 0 {
                        return Err("a part of a piece below 0".into());
                    }
                    w.gp[i * GMAX + j] = v;
                }
            }
        }
    } else if processes & crate::world::GENOME != 0 {
        return Err("a world with the genome of law L12 and no genome section".into());
    }
    if processes & crate::world::COPY != 0 {
        if processes & crate::world::GENOME == 0 {
            return Err("copying with errors (law L13) needs the genome of law L12".into());
        }
        if r.take(4)? != b"CPY1" {
            return Err("a world with copying (law L13) and no copying section".into());
        }
        w.copy_err = r.u64()?;
        w.cp_errors = r.u64()?;
        w.cp_nothings = r.u64()?;
        w.cp_full = r.u64()?;
        if !(1..=65535).contains(&w.copy_err) {
            return Err("the chance of error must be 1 to 65535".into());
        }
    }
    if processes & crate::world::HEAT != 0 && processes & crate::world::CHEMISTRY == 0 {
        return Err("heat needs the chemistry".into());
    }
    if processes & crate::world::MAKEUP != 0 && processes & crate::world::CHEMISTRY == 0 {
        return Err("the make-up of a piece needs the chemistry".into());
    }
    if processes & crate::world::DIVIDE != 0 && processes & crate::world::MAKEUP == 0 {
        return Err("division needs the make-up of a piece".into());
    }
    if processes & crate::world::TURN != 0 && processes & crate::world::DIVIDE == 0 {
        return Err("the turning of law L11, part (c), needs division".into());
    }
    if processes & crate::world::GENOME != 0
        && (processes & crate::world::CHEMISTRY == 0 || processes & crate::world::MAKEUP == 0 || processes & crate::world::DIVIDE == 0)
    {
        return Err("the genome of law L12 needs the chemistry, the make-up of a piece and division".into());
    }
    if processes & crate::world::DIGEST != 0 && processes & crate::world::CHEMISTRY == 0 {
        return Err("self-digestion needs the chemistry".into());
    }
    if processes & crate::world::LIGHT != 0 && processes & crate::world::CHEMISTRY == 0 {
        return Err("light needs the chemistry".into());
    }
    if processes & crate::world::CHEMISTRY != 0 && w.params.species < 8 {
        return Err("the chemistry needs at least 8 species".into());
    }
    if r.p != bytes.len() {
        return Err("trailing bytes".into());
    }
    Ok(w)
}
