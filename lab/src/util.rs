//! Small helpers: arguments, statistics, a deterministic random stream for the lab's own choices,
//! and a PNG writer (stored deflate blocks, no compression library needed).

pub fn arg<T: std::str::FromStr>(args: &[String], key: &str, default: T) -> T {
    args.iter().position(|a| a == key).and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(default)
}
pub fn flag(args: &[String], key: &str) -> bool {
    args.iter().any(|a| a == key)
}

/// The lab's own random stream (splitmix64), separate from the world's.
#[derive(Clone)]
pub struct LabRng(u64);
impl LabRng {
    pub fn new(s: u64) -> Self {
        LabRng(s.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x1234_5678_9ABC_DEF1)
    }
    pub fn u(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn f(&mut self) -> f64 {
        (self.u() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.u() % n.max(1) as u64) as usize
    }
}

pub fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.iter().sum::<f64>() / v.len() as f64
}
pub fn sd(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return 0.0;
    }
    let m = mean(v);
    (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() - 1) as f64).sqrt()
}
pub fn percentile(v: &[f64], p: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let mut s: Vec<f64> = v.iter().cloned().filter(|x| x.is_finite()).collect();
    if s.is_empty() {
        return f64::NAN;
    }
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let k = ((s.len() - 1) as f64 * p).round() as usize;
    s[k.min(s.len() - 1)]
}
pub fn median(v: &[f64]) -> f64 {
    percentile(v, 0.5)
}
pub fn corr(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    if n < 3 {
        return 0.0;
    }
    let (ma, mb) = (mean(&a[..n]), mean(&b[..n]));
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for i in 0..n {
        sab += (a[i] - ma) * (b[i] - mb);
        saa += (a[i] - ma) * (a[i] - ma);
        sbb += (b[i] - mb) * (b[i] - mb);
    }
    if saa <= 0.0 || sbb <= 0.0 {
        return 0.0;
    }
    sab / (saa * sbb).sqrt()
}
/// Least-squares slope of v against 0..n.
pub fn slope(v: &[f64]) -> f64 {
    let n = v.len();
    if n < 2 {
        return 0.0;
    }
    let mx = (n - 1) as f64 / 2.0;
    let my = mean(v);
    let (mut sxy, mut sxx) = (0.0, 0.0);
    for (i, y) in v.iter().enumerate() {
        sxy += (i as f64 - mx) * (y - my);
        sxx += (i as f64 - mx) * (i as f64 - mx);
    }
    sxy / sxx
}

/// A number in short form for tables.
pub fn g(v: f64) -> String {
    if !v.is_finite() {
        return format!("{}", v);
    }
    let a = v.abs();
    if a == 0.0 {
        "0".into()
    } else if a >= 1000.0 {
        format!("{:.0}", v)
    } else if a >= 10.0 {
        format!("{:.1}", v)
    } else if a >= 0.01 {
        format!("{:.3}", v)
    } else {
        format!("{:.2e}", v)
    }
}
pub fn pct(v: f64) -> String {
    format!("{:.1}%", v * 100.0)
}

// ---------- PNG ----------

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for n in 0..256u32 {
        let mut c = n;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        table[n as usize] = c;
    }
    let mut c = 0xFFFF_FFFFu32;
    for b in data {
        c = table[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut c = kind.to_vec();
    c.extend_from_slice(data);
    out.extend_from_slice(&c);
    out.extend_from_slice(&crc32(&c).to_be_bytes());
}

pub fn write_png(path: &str, w: usize, h: usize, rgb: &[u8]) {
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * w * 3..(y + 1) * w * 3]);
    }
    // zlib stream with stored blocks.
    let mut z = vec![0x78, 0x01];
    let mut pos = 0;
    while pos < raw.len() {
        let len = (raw.len() - pos).min(65535);
        let last = pos + len == raw.len();
        z.push(if last { 1 } else { 0 });
        z.extend_from_slice(&(len as u16).to_le_bytes());
        z.extend_from_slice(&(!(len as u16)).to_le_bytes());
        z.extend_from_slice(&raw[pos..pos + len]);
        pos += len;
    }
    let (mut a, mut b) = (1u32, 0u32);
    for x in &raw {
        a = (a + *x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    if let Some(p) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(p);
    }
    std::fs::write(path, out).unwrap();
}

/// A field as a picture: dark blue (low) through white to dark red (high), `k` pixels per cell.
/// If `lo == hi` the range is taken from the data.
pub fn field_png(path: &str, v: &[f64], w: usize, h: usize, k: usize, lo: f64, hi: f64) {
    let (mut a, mut b) = (lo, hi);
    if a == b {
        a = percentile(v, 0.0);
        b = percentile(v, 1.0);
        if a == b {
            b = a + 1.0;
        }
    }
    let mut rgb = vec![0u8; w * k * h * k * 3];
    for y in 0..h {
        for x in 0..w {
            let t = ((v[y * w + x] - a) / (b - a)).clamp(0.0, 1.0);
            let c = if !v[y * w + x].is_finite() {
                [255.0, 0.0, 255.0]
            } else if t < 0.5 {
                let s = t * 2.0;
                [30.0 + 225.0 * s, 50.0 + 205.0 * s, 120.0 + 135.0 * s]
            } else {
                let s = (t - 0.5) * 2.0;
                [255.0 - 115.0 * s, 255.0 - 225.0 * s, 255.0 - 225.0 * s]
            };
            for dy in 0..k {
                for dx in 0..k {
                    let p = ((y * k + dy) * w * k + x * k + dx) * 3;
                    rgb[p] = c[0] as u8;
                    rgb[p + 1] = c[1] as u8;
                    rgb[p + 2] = c[2] as u8;
                }
            }
        }
    }
    write_png(path, w * k, h * k, &rgb);
}
