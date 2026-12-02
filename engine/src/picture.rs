use crate::world::World;

pub fn write_ppm(w: &World, s: u32, path: &str) -> Result<(), String> {
    let k = w.params.species as usize;
    let n = w.params.width as usize * w.params.height as usize;
    let _ = k;
    let max = (0..n).map(|i| w.cells[s as usize * n + i]).max().unwrap_or(0);
    let mut out = format!("P6\n{} {}\n255\n", w.params.width, w.params.height).into_bytes();
    for i in 0..n {
        let a = w.cells[s as usize * n + i];
        let g: u8 = if max <= 0 || a <= 0 {
            0
        } else {
            ((a as i128 * 255) / max as i128) as u8
        };
        out.extend_from_slice(&[g, g, g]);
    }
    std::fs::write(path, out).map_err(|e| format!("write {}: {}", path, e))
}
