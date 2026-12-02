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

#[derive(Clone, Debug)]
pub struct World {
    pub params: Params,
    pub step: u64,
    pub processes: u32,
    pub cells: Vec<i64>,
}

impl World {
    pub fn new(params: Params) -> Result<World, String> {
        params.validate()?;
        let n = params.width as usize * params.height as usize * params.species as usize;
        Ok(World { params, step: 0, processes: SPREAD, cells: vec![0; n] })
    }

    pub fn fill_uneven(&mut self, fill_max: u64) {
        let (w, h, k) = (self.params.width, self.params.height, self.params.species);
        for y in 0..h {
            for x in 0..w {
                for s in 0..k {
                    let idx = (y as usize * w as usize + x as usize) * k as usize + s as usize;
                    self.cells[idx] =
                        (rnd(self.params.seed, x as u64, y as u64, s as u64) % fill_max) as i64;
                }
            }
        }
    }

    pub fn put(&mut self, x: u32, y: u32, s: u32, amount: i64) {
        let idx = (y as usize * self.params.width as usize + x as usize)
            * self.params.species as usize
            + s as usize;
        self.cells[idx] = amount;
    }

    pub fn total(&self, s: u32) -> i128 {
        let k = self.params.species as usize;
        let mut t: i128 = 0;
        let mut i = s as usize;
        while i < self.cells.len() {
            t += self.cells[i] as i128;
            i += k;
        }
        t
    }

    pub fn min(&self) -> i64 {
        self.cells.iter().copied().min().unwrap_or(0)
    }

    pub fn advance(&mut self, threads: usize) {
        if self.processes & SPREAD != 0 {
            let w = self.params.width as usize;
            let h = self.params.height as usize;
            let k = self.params.species as usize;
            let den = self.params.den as i128;
            let num = &self.params.num;
            let old = &self.cells;
            let mut new = vec![0i64; old.len()];
            let band = |row0: usize, out: &mut [i64]| {
                let rows = out.len() / (w * k);
                for ry in 0..rows {
                    let y = row0 + ry;
                    for x in 0..w {
                        let left = (x + w - 1) % w;
                        let right = (x + 1) % w;
                        for s in 0..k {
                            let idx = (y * w + x) * k + s;
                            let a = old[idx] as i128;
                            let nu = num[s] as i128;
                            let mut sum: i128 = 0;
                            sum += nu * (a - old[(y * w + left) * k + s] as i128) / den;
                            sum += nu * (a - old[(y * w + right) * k + s] as i128) / den;
                            if y > 0 {
                                sum += nu * (a - old[((y - 1) * w + x) * k + s] as i128) / den;
                            }
                            if y + 1 < h {
                                sum += nu * (a - old[((y + 1) * w + x) * k + s] as i128) / den;
                            }
                            out[(ry * w + x) * k + s] = (a - sum) as i64;
                        }
                    }
                }
            };
            let t = threads.max(1);
            if t == 1 {
                band(0, &mut new[..]);
            } else {
                std::thread::scope(|sc| {
                    let mut rest: &mut [i64] = &mut new[..];
                    for i in 0..t {
                        let r0 = i * h / t;
                        let r1 = (i + 1) * h / t;
                        let (head, tail) = rest.split_at_mut((r1 - r0) * w * k);
                        rest = tail;
                        let band = &band;
                        sc.spawn(move || band(r0, head));
                    }
                });
            }
            self.cells = new;
        }
        self.step += 1;
    }
}
