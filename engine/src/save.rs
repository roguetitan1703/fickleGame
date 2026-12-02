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
    let procs = if w.pieces.is_empty() { w.processes & crate::world::SPREAD } else { w.processes };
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
    if r.p < bytes.len() {
        if r.take(4)? != b"PCS1" {
            return Err("bad pieces magic".into());
        }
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
            });
        }
    }
    if r.p != bytes.len() {
        return Err("trailing bytes".into());
    }
    Ok(w)
}
