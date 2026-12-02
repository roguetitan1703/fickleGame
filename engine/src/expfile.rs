use crate::world::{Params, World};

pub type Put = (u32, u32, u32, i64);

pub fn parse(path: &str) -> Result<(Params, String, u64, Vec<Put>), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("read {}: {}", path, e))?;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut species = 0u32;
    let mut den = 0u64;
    let mut num: Vec<u64> = Vec::new();
    let mut seed = 0u64;
    let mut fill = String::from("zero");
    let mut fill_max = 0u64;
    let mut puts: Vec<Put> = Vec::new();
    for (ln, raw) in text.lines().enumerate() {
        let line = match raw.find('#') {
            Some(i) => &raw[..i],
            None => raw,
        }
        .trim();
        if line.is_empty() {
            continue;
        }
        let (k, v) = line
            .split_once('=')
            .ok_or(format!("line {}: expected key = value", ln + 1))?;
        let (k, v) = (k.trim(), v.trim());
        let e = |m: &str| format!("line {}: {}", ln + 1, m);
        match k {
            "width" => width = v.parse().map_err(|_| e("bad width"))?,
            "height" => height = v.parse().map_err(|_| e("bad height"))?,
            "species" => species = v.parse().map_err(|_| e("bad species"))?,
            "den" => den = v.parse().map_err(|_| e("bad den"))?,
            "seed" => seed = v.parse().map_err(|_| e("bad seed"))?,
            "fill_max" => fill_max = v.parse().map_err(|_| e("bad fill_max"))?,
            "fill" => {
                if v != "zero" && v != "uneven" {
                    return Err(e("fill must be zero or uneven"));
                }
                fill = v.to_string();
            }
            "num" => {
                num.clear();
                for p in v.split(',') {
                    num.push(p.trim().parse().map_err(|_| e("bad num"))?);
                }
            }
            "put" => {
                let p: Vec<&str> = v.split(',').map(|s| s.trim()).collect();
                if p.len() != 4 {
                    return Err(e("put needs x,y,s,amount"));
                }
                puts.push((
                    p[0].parse().map_err(|_| e("bad put x"))?,
                    p[1].parse().map_err(|_| e("bad put y"))?,
                    p[2].parse().map_err(|_| e("bad put s"))?,
                    p[3].parse().map_err(|_| e("bad put amount"))?,
                ));
            }
            _ => return Err(e(&format!("unknown key {}", k))),
        }
    }
    let params = Params { width, height, species, den, num, seed };
    params.validate()?;
    if fill == "uneven" && fill_max == 0 {
        return Err("fill = uneven needs fill_max > 0".into());
    }
    Ok((params, fill, fill_max, puts))
}

pub fn build(path: &str) -> Result<World, String> {
    let (params, fill, fill_max, puts) = parse(path)?;
    let mut w = World::new(params)?;
    if fill == "uneven" {
        w.fill_uneven(fill_max)?;
    }
    for (x, y, s, a) in puts {
        if x >= w.params.width || y >= w.params.height || s >= w.params.species {
            return Err("put out of range".into());
        }
        w.put(x, y, s, a)?;
    }
    Ok(w)
}
