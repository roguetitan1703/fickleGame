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
    b.extend_from_slice(&w.processes.to_le_bytes());
    for c in &w.cells {
        b.extend_from_slice(&c.to_le_bytes());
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
    w.processes = processes;
    for i in 0..w.cells.len() {
        w.cells[i] = r.u64()? as i64;
    }
    if r.p != bytes.len() {
        return Err("trailing bytes".into());
    }
    Ok(w)
}
