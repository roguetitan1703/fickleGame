//! Outlines of the land over seeds 1..24 (step 4): land area against the area of its bounding
//! box, share of border cells that are sea, land share at sea_share 0.3, 0.5 and 0.7, and a
//! contact sheet of the 24 outlines (PPM, 6 by 4 thumbnails of 256 by 160).
//! `cargo run --release --example outlines -- OUT.ppm`
use fickle_core::terrain::{skeleton_height_m, Shape, Terrain};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "outlines.ppm".into());
    let quick = std::env::args().any(|a| a == "--quick");
    let skel = std::env::args().any(|a| a == "--skeleton");
    let (nx, ny) = (1024usize, 640usize);
    let (tw, th) = (256usize, 160usize);
    let (cols, rows) = (6usize, 4usize);
    let (sw, sh) = (cols * (tw + 4), rows * (th + 4));
    let mut img = vec![255u8; sw * sh * 3];
    let mut ratios = Vec::new();
    let (mut border, mut border_sea) = (0usize, 0usize);
    let mut shares = [0.0f64; 3];
    let mut rim_all = 0.0f64;
    for seed in 1..=24u64 {
        for (k, ss) in [0.3f64, 0.5, 0.7].iter().enumerate().filter(|(k, _)| !quick || *k == 1) {
            let sh0 = Shape { sea_share: *ss, ..Shape::default() };
            // --skeleton: the noise skeleton only, sampled every 4 km (fast, for tuning)
            let mask: Vec<bool> = if skel {
                let mut m = vec![false; nx * ny];
                for y in (0..ny).step_by(4) {
                    for x in (0..nx).step_by(4) {
                        let v = skeleton_height_m(seed, &sh0, (x as f64 + 2.0) * 1000.0, (y as f64 + 2.0) * 1000.0) > 0.0;
                        for dy in 0..4 {
                            for dx in 0..4 {
                                m[(y + dy) * nx + x + dx] = v;
                            }
                        }
                    }
                }
                m
            } else {
                let t = Terrain::build(seed, &sh0);
                (0..nx * ny).map(|i| t.cell_height_m(i % nx, i / nx) > 0.0).collect()
            };
            let land = |x: usize, y: usize| mask[y * nx + x];
            let mut nland = 0usize;
            let (mut x0, mut x1, mut y0, mut y1) = (nx, 0, ny, 0);
            for y in 0..ny {
                for x in 0..nx {
                    if land(x, y) {
                        nland += 1;
                        x0 = x0.min(x);
                        x1 = x1.max(x);
                        y0 = y0.min(y);
                        y1 = y1.max(y);
                    }
                }
            }
            shares[k] += nland as f64 / (nx * ny) as f64 / 24.0;
            if k != 1 {
                continue;
            }
            let mut rim = 0usize;
            for y in 0..ny {
                for x in 0..nx {
                    let d = (x.min(nx - 1 - x) as f64 / nx as f64).min(y.min(ny - 1 - y) as f64 / ny as f64);
                    if d < 0.05 && land(x, y) {
                        rim += 1;
                    }
                }
            }
            rim_all += rim as f64 / nland.max(1) as f64 / 24.0;
            let bbox = if nland > 0 { (x1 - x0 + 1) * (y1 - y0 + 1) } else { 1 };
            let r = nland as f64 / bbox as f64;
            ratios.push((seed, r));
            for y in 0..ny {
                for x in 0..nx {
                    if x == 0 || y == 0 || x + 1 == nx || y + 1 == ny {
                        border += 1;
                        if !land(x, y) {
                            border_sea += 1;
                        }
                    }
                }
            }
            println!("seed {:>2}: land {:.1}% of map, land / bounding box {:.3}", seed, 100.0 * nland as f64 / (nx * ny) as f64, r);
            // thumbnail: land dark, sea light, box outline grey
            let (cx, cy) = (((seed - 1) as usize % cols) * (tw + 4) + 2, ((seed - 1) as usize / cols) * (th + 4) + 2);
            for ty in 0..th {
                for tx in 0..tw {
                    let mut l = 0;
                    for dy in 0..4 {
                        for dx in 0..4 {
                            if land(tx * 4 + dx, ty * 4 + dy) {
                                l += 1;
                            }
                        }
                    }
                    let c: [u8; 3] = if l >= 8 { [70, 110, 60] } else { [200, 220, 240] };
                    let p = ((cy + ty) * sw + cx + tx) * 3;
                    img[p..p + 3].copy_from_slice(&c);
                }
            }
            // straight coast runs (more than 12 cells along a row or column at 512 by 320, as the
            // terrain preview counts them), in red
            if std::env::args().any(|a| a == "--straight") {
                let (mx, my) = (nx / 2, ny / 2);
                let l2 = |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < mx && (y as usize) < my && land(x as usize * 2, y as usize * 2);
                let s2 = |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < mx && (y as usize) < my && !land(x as usize * 2, y as usize * 2);
                for &(dx, dy, rx, ry) in &[(0i64, -1i64, 1i64, 0i64), (0, 1, 1, 0), (-1, 0, 0, 1), (1, 0, 0, 1)] {
                    for y in 0..my as i64 {
                        for x in 0..mx as i64 {
                            if (l2(x - rx, y - ry) && s2(x - rx + dx, y - ry + dy)) || !(l2(x, y) && s2(x + dx, y + dy)) {
                                continue;
                            }
                            let (mut k, mut ax, mut ay) = (0, x, y);
                            while l2(ax, ay) && s2(ax + dx, ay + dy) {
                                k += 1;
                                ax += rx;
                                ay += ry;
                            }
                            if k > 12 {
                                for j in 0..k {
                                    let (tx, ty) = (((x + rx * j) / 2) as usize, ((y + ry * j) / 2) as usize);
                                    let p = ((cy + ty) * sw + cx + tx) * 3;
                                    img[p..p + 3].copy_from_slice(&[220, 30, 30]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut rs: Vec<f64> = ratios.iter().map(|r| r.1).collect();
    rs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let med = (rs[11] + rs[12]) / 2.0;
    println!("land / bounding box over 24 seeds: median {:.3}, max {:.3}, min {:.3}", med, rs[23], rs[0]);
    println!("border cells that are sea: {:.2}%; land within 5% of the frame: {:.2}% of land (mean of seeds)", 100.0 * border_sea as f64 / border as f64, 100.0 * rim_all);
    println!("mean land share of the map: sea_share 0.3 {:.3}, 0.5 {:.3}, 0.7 {:.3}", shares[0], shares[1], shares[2]);
    let mut f = format!("P6\n{} {}\n255\n", sw, sh).into_bytes();
    f.extend_from_slice(&img);
    std::fs::write(&out, f).unwrap();
}
