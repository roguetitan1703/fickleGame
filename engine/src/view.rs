// `fe picture DIR --step S --show WHAT --out FILE.bmp`: a picture from the save nearest step S.
// One pixel for a cell. The water is shaded by WHAT; pieces are discs coloured by the shares of
// A, B and C in their built matter (red, green, blue), dimmed by how empty their store is. The
// colours are a first choice and will be changed.
use crate::pieces::CELL;
use crate::world::{World, HEAT, LIGHT};

/// The save in `dir` nearest `step`.
pub fn nearest_save(dir: &str, step: u64) -> Result<String, String> {
    let mut saves: Vec<(u64, String)> = Vec::new();
    for e in std::fs::read_dir(dir).map_err(|e| format!("read {}: {}", dir, e))? {
        let name = e.map_err(|e| e.to_string())?.file_name().to_string_lossy().to_string();
        if let Some(n) = name.strip_prefix("save-").and_then(|s| s.strip_suffix(".fkw")) {
            if let Ok(s) = n.parse::<u64>() {
                saves.push((s, name));
            }
        }
    }
    saves.into_iter().min_by_key(|(s, _)| (s.abs_diff(step), *s)).map(|(_, n)| format!("{}/{}", dir, n)).ok_or(format!("no save in {}", dir))
}

/// The amount shown for each cell, by name.
fn field(w: &World, what: &str) -> Result<Vec<i128>, String> {
    let (wd, ht) = (w.params.width as usize, w.params.height as usize);
    let cn = wd * ht;
    let species = |s: usize| (0..cn).map(|c| w.cells[s * cn + c] as i128).collect::<Vec<_>>();
    Ok(match what {
        "A_ox" => species(0),
        "A_red" => species(1),
        "B_ox" => species(2),
        "B_red" => species(3),
        "C_ox" => species(4),
        "C_red" => species(5),
        "oxidant" => species(6),
        "heat" => {
            let mut v = species(HEAT_SP);
            if w.processes & HEAT != 0 {
                let bw = wd >> w.hs;
                let area = 1i128 << (2 * w.hs);
                for c in 0..cn {
                    let (x, y) = (c % wd, c / wd);
                    v[c] += w.hb[(y >> w.hs) * bw + (x >> w.hs)] as i128 / area;
                }
            }
            v
        }
        "light" => {
            // the direct light entering each row in a step, first waveband, worked from the save
            let mut c = w.clone();
            if c.processes & LIGHT != 0 {
                crate::light::shine(&mut c, 1);
            }
            let mut v = vec![0i128; cn];
            for y in 0..ht {
                let r = c.light_rows[0].get(y).copied().unwrap_or(0) as i128;
                for x in 0..wd {
                    v[y * wd + x] = r;
                }
            }
            v
        }
        _ => return Err("--show must be A_ox, A_red, B_ox, B_red, C_ox, C_red, oxidant, heat or light".into()),
    })
}

const HEAT_SP: usize = 7;

/// The picture as the bytes of a 24-bit BMP, `width * height` pixels.
pub fn bmp(w: &World, what: &str) -> Result<Vec<u8>, String> {
    let (wd, ht) = (w.params.width as usize, w.params.height as usize);
    let f = field(w, what)?;
    let max = f.iter().copied().max().unwrap_or(0).max(1);
    let mut px: Vec<[u8; 3]> = f
        .iter()
        .map(|v| {
            let g = if *v <= 0 { 0 } else { (*v * 255 / max) as u8 };
            [g / 4, g / 2, g] // r, g, b
        })
        .collect();
    for (i, p) in w.pieces.iter().enumerate() {
        let c = &w.chem[i];
        let t: i64 = c.built.iter().sum();
        let (mut r, mut g, mut b) = (128i128, 128i128, 128i128);
        let mut dim = 255i128;
        if t > 0 {
            r = c.built[0] as i128 * 255 / t as i128;
            g = c.built[1] as i128 * 255 / t as i128;
            b = c.built[2] as i128 * 255 / t as i128;
            let share = (c.e as i128 * 1024 / (4 * t as i128)).min(1024);
            dim = 64 + 191 * share / 1024;
        }
        let col = [(r * dim / 255) as u8, (g * dim / 255) as u8, (b * dim / 255) as u8];
        let rad = p.r;
        for j in ((p.y - rad).div_euclid(CELL).max(0))..=((p.y + rad).div_euclid(CELL).min(ht as i64 - 1)) {
            for i in (p.x - rad).div_euclid(CELL)..=(p.x + rad).div_euclid(CELL) {
                let (dx, dy) = (i * CELL + CELL / 2 - p.x, j * CELL + CELL / 2 - p.y);
                if dx * dx + dy * dy <= rad * rad {
                    px[j as usize * wd + i.rem_euclid(wd as i64) as usize] = col;
                }
            }
        }
    }
    let row = (wd * 3 + 3) / 4 * 4;
    let size = 54 + row * ht;
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(wd as u32).to_le_bytes());
    out.extend_from_slice(&(ht as u32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for y in (0..ht).rev() {
        for x in 0..wd {
            let [r, g, b] = px[y * wd + x];
            out.extend_from_slice(&[b, g, r]);
        }
        out.extend(std::iter::repeat(0u8).take(row - wd * 3));
    }
    Ok(out)
}

pub fn picture(dir: &str, step: u64, what: &str, out: &str) -> Result<(), String> {
    let w = crate::save::load(&nearest_save(dir, step)?)?;
    std::fs::write(out, bmp(&w, what)?).map_err(|e| format!("write {}: {}", out, e))
}
