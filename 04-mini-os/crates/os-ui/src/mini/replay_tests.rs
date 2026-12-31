//! Pemutar daftar gambar di PC (tanpa GPU): meniru compositor/scene.c cukup teliti untuk
//! memastikan jalur GPU menggambar layar yang sama dengan jalur CPU.

use std::collections::HashMap;

use mini_gfx::*;

#[derive(Clone)]
struct Image {
    w: i32,
    h: i32,
    px: Vec<[f32; 4]>,
}

impl Image {
    fn new(w: i32, h: i32) -> Self {
        Self { w, h, px: vec![[0.0, 0.0, 0.0, 1.0]; (w * h) as usize] }
    }

    fn blend(&mut self, x: i32, y: i32, c: [f32; 4]) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let p = &mut self.px[(y * self.w + x) as usize];
        let a = c[3].clamp(0.0, 1.0);
        for i in 0..3 {
            p[i] = c[i] * a + p[i] * (1.0 - a);
        }
        p[3] = a + p[3] * (1.0 - a);
    }
}

fn rgb(v: i32) -> [f32; 3] {
    [(v >> 16) & 255, (v >> 8) & 255, v & 255].map(|c| c as f32 / 255.0)
}

fn rounded(x: i32, y: i32, w: i32, h: i32, r: i32) -> (f32, f32) {
    let (lx, ly) = (x as f32 + 0.5, y as f32 + 0.5);
    ((r as f32 - lx.min(w as f32 - lx)).max(0.0), (r as f32 - ly.min(h as f32 - ly)).max(0.0))
}

    /// Menyimpan tekstur dan lapisan antar frame, seperti compositor.
#[derive(Default)]
pub struct Player {
    screen: (i32, i32),
    masks: HashMap<i32, (i32, Vec<u8>)>,
    images: HashMap<i32, Image>,
    layers: HashMap<i32, Image>,
}

fn sdf_rrect(x: i32, y: i32, w: i32, h: i32, radii: [i32; 4]) -> f32 {
    let px = (x as f32 + 0.5) - w as f32 * 0.5;
    let py = (y as f32 + 0.5) - h as f32 * 0.5;
    let r = if px >= 0.0 {
        if py < 0.0 { radii[1] } else { radii[2] }
    } else if py < 0.0 {
        radii[0]
    } else {
        radii[3]
    } as f32;
    let r = r.min(w as f32 * 0.5).min(h as f32 * 0.5).max(0.0);
    let qx = px.abs() - (w as f32 * 0.5 - r);
    let qy = py.abs() - (h as f32 * 0.5 - r);
    (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - r
}

impl Player {
    fn run(&mut self, list: &[u8]) -> Image {
        let (w, h) = self.screen;
        let mut stack = vec![(0, Image::new(w, h))];
        let mut clip: Option<(i32, i32, i32, i32)> = None;
        let mut at = 0;
        let int = |at: &mut usize| {
            let v = i32::from_le_bytes(list[*at..*at + 4].try_into().unwrap());
            *at += 4;
            v
        };
        while at < list.len() {
            let op = list[at];
            at += 1;
            let count = match op {
                OP_GRAD => 5,
                OP_RRECT | OP_MASK | OP_RING => 7,
                OP_TEXDEF | OP_IMGDEF => 3,
                OP_TARGET => 3,
                OP_END => 0,
                OP_QUAD => 21,
                OP_HOLE => 5,
                OP_CLIP => 4,
                OP_BOX => 14,
                OP_SHADOW => 11,
                other => panic!("perintah tidak dikenal {other}"),
            };
            let a: Vec<i32> = (0..count).map(|_| int(&mut at)).collect();
            match op {
                OP_TEXDEF => {
                    let n = (a[1] * a[2]) as usize;
                    self.masks.insert(a[0], (a[1], list[at..at + n].to_vec()));
                    at += n;
                }
                OP_IMGDEF => {
                    let n = (a[1] * a[2] * 4) as usize;
                    let mut img = Image::new(a[1], a[2]);
                    for (p, b) in img.px.iter_mut().zip(list[at..at + n].chunks(4)) {
                        *p = [b[2], b[1], b[0], b[3]].map(|c| f32::from(c) / 255.0);
                    }
                    self.images.insert(a[0], img);
                    at += n;
                }
                OP_TARGET => stack.push((a[0], Image::new(w, h))),
                OP_END => {
                    let (id, img) = stack.pop().unwrap();
                    self.layers.insert(id, img);
                }
                OP_CLIP => {
                    clip = if a[2] < 0 || a[3] < 0 { None } else { Some((a[0], a[1], a[0] + a[2], a[1] + a[3])) };
                }
                _ => self.draw(&mut stack.last_mut().unwrap().1, op, &a, clip),
            }
        }
        assert_eq!(stack.len(), 1, "lapisan tanpa akhir");
        stack.pop().unwrap().1
    }

    fn draw(&self, out: &mut Image, op: u8, a: &[i32], clip: Option<(i32, i32, i32, i32)>) {
        let in_clip = |x: i32, y: i32| match clip {
            Some((x0, y0, x1, y1)) => x >= x0 && x < x1 && y >= y0 && y < y1,
            None => true,
        };
        match op {
            OP_GRAD => {
                let (sw, sh) = (out.w as f32, out.h as f32);
                let (top, bottom, accent) = (rgb(a[0]), rgb(a[1]), rgb(a[2]));
                for y in 0..out.h {
                    for x in 0..out.w {
                        let k = y as f32 / sh;
                        let mut c: [f32; 3] = std::array::from_fn(|i| top[i] * (1.0 - k) + bottom[i] * k);
                        for (cx, cy, r, colour, strength, speed) in [
                            (0.78, 0.22, 0.62, accent, 48.0, 0.14),
                            (0.22, 0.76, 0.58, rgb(0x0E74D2), 28.0, 0.08),
                        ] {
                            let dx = x as f32 - (sw * cx - a[3] as f32 * speed);
                            let dy = y as f32 - sh * cy;
                            let r2 = (sw * r) * (sw * r);
                            let m = a[4] as f32 * (r2 - dx * dx - dy * dy).max(0.0) / r2 * strength / 256.0;
                            c = std::array::from_fn(|i| c[i] * (1.0 - m) + colour[i] * m);
                        }
                        out.px[(y * out.w + x) as usize] = [c[0], c[1], c[2], 1.0];
                    }
                }
            }
            OP_HOLE => {
                for y in a[1].max(0)..(a[1] + a[3]).min(out.h) {
                    for x in a[0].max(0)..(a[0] + a[2]).min(out.w) {
                        let keep = 1.0 - a[4] as f32 / 255.0;
                        out.px[(y * out.w + x) as usize] = out.px[(y * out.w + x) as usize].map(|c| c * keep);
                    }
                }
            }
            OP_RRECT | OP_RING | OP_MASK => {
                let (x0, y0, w, h) = (a[0], a[1], a[2], a[3]);
                let [r, g, b] = rgb(a[5]);
                let alpha = a[6] as f32 / 255.0;
                for y in 0..h {
                    for x in 0..w {
                        let cover = if op == OP_MASK {
                            let (mw, mask) = &self.masks[&a[4]];
                            f32::from(mask[(y * mw + x) as usize]) / 255.0
                        } else {
                            let (qx, qy) = rounded(x, y, w, h, a[4]);
                            let corner = qx > 0.0 && qy > 0.0;
                            let len = (qx * qx + qy * qy).sqrt();
                            if op == OP_RRECT {
                                if corner { ((0.75 - len + a[4] as f32) / 1.5).clamp(0.0, 1.0) } else { 1.0 }
                            } else {
                                let (lx, ly) = (x as f32 + 0.5, y as f32 + 0.5);
                                let d = if corner { a[4] as f32 - len } else { lx.min(w as f32 - lx).min(ly).min(h as f32 - ly) };
                                f32::from((0.0..1.0).contains(&d))
                            }
                        };
                        if in_clip(x0 + x, y0 + y) {
                            out.blend(x0 + x, y0 + y, [r, g, b, alpha * cover]);
                        }
                    }
                }
            }
            OP_BOX => {
                let (x0, y0, w, h) = (a[0], a[1], a[2], a[3]);
                let radii = [a[4], a[5], a[6], a[7]];
                let (c0, c1) = (rgb(a[8]), rgb(a[9]));
                let alpha = a[10] as f32 / 255.0;
                let border_w = a[11] as f32;
                let bc = rgb(a[12]);
                let grad_mode = a[13];
                for y in 0..h {
                    for x in 0..w {
                        if !in_clip(x0 + x, y0 + y) {
                            continue;
                        }
                        let d = sdf_rrect(x, y, w, h, radii);
                        let cover = (0.5 - d).clamp(0.0, 1.0);
                        if cover <= 0.0 {
                            continue;
                        }
                        let t = match grad_mode {
                            1 => (x as f32 + 0.5) / w.max(1) as f32,
                            2 => (y as f32 + 0.5) / h.max(1) as f32,
                            _ => 0.0,
                        };
                        let fc = [0, 1, 2].map(|i| c0[i] * (1.0 - t) + c1[i] * t);
                        if border_w > 0.0 && d > -border_w {
                            let bt = (d + border_w).clamp(0.0, 1.0);
                            let col = [0, 1, 2].map(|i| fc[i] * (1.0 - bt) + bc[i] * bt);
                            out.blend(x0 + x, y0 + y, [col[0], col[1], col[2], cover * alpha.max(bt)]);
                        } else if alpha > 0.0 {
                            out.blend(x0 + x, y0 + y, [fc[0], fc[1], fc[2], alpha * cover]);
                        }
                    }
                }
            }
            OP_SHADOW => {
                let (x0, y0, w, h) = (a[0], a[1], a[2], a[3]);
                let radii = [a[4], a[5], a[6], a[7]];
                let blur = a[8].max(1) as f32;
                let sc = rgb(a[9]);
                let alpha = a[10] as f32 / 255.0;
                let pad = blur.ceil() as i32;
                for y in -pad..h + pad {
                    for x in -pad..w + pad {
                        if !in_clip(x0 + x, y0 + y) {
                            continue;
                        }
                        let d = sdf_rrect(x, y, w, h, radii);
                        if d < blur {
                            let k = (1.0 - d.max(0.0) / blur).clamp(0.0, 1.0);
                            out.blend(x0 + x, y0 + y, [sc[0], sc[1], sc[2], alpha * k * k]);
                        }
                    }
                }
            }
            OP_QUAD => {
                let source = if a[0] == 0 { self.layers.get(&a[1]) } else { self.images.get(&a[1]) };
                let source = source.expect("sumber QUAD belum dikirim");
                let c: Vec<f32> = a[6..18].iter().map(|&v| f32::from_bits(v as u32)).collect();
                // Cukup persegi tanpa perspektif: layar diam tidak memakai yang lain.
                let (x0, y0, w, h) = (c[0], c[1], c[3] - c[0], c[7] - c[1]);
                if w < 1.0 || h < 1.0 {
                    return;
                }
                for y in y0.floor() as i32..(y0 + h).ceil() as i32 {
                    for x in x0.floor() as i32..(x0 + w).ceil() as i32 {
                        let u = (x as f32 + 0.5 - x0) / w;
                        let v = (y as f32 + 0.5 - y0) / h;
                        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                            continue;
                        }
                        let sx = (a[2] + (u * a[4] as f32) as i32).clamp(0, source.w - 1);
                        let sy = (a[3] + (v * a[5] as f32) as i32).clamp(0, source.h - 1);
                        let mut t = source.px[(sy * source.w + sx) as usize];
                        t[3] = if a[20] == 1 { 1.0 } else { t[3] } * a[19] as f32 / 255.0;
                        out.blend(x, y, t);
                    }
                }
            }
            _ => unreachable!(),
        }
    }
}

impl Player {
    /// Gambar `list` dan bandingkan dengan piksel jalur CPU: rata-rata selisih per kanal
    /// (0..255) dan persentase piksel yang jauh berbeda.
    pub fn difference(&mut self, screen: (i32, i32), list: &[u8], cpu: &[u32]) -> (f32, f32) {
        self.screen = screen;
        let gpu = self.run(list);
        let (mut sum, mut far) = (0.0, 0usize);
        for (g, c) in gpu.px.iter().zip(cpu) {
            let want = rgb(*c as i32);
            let d: f32 = (0..3).map(|i| (g[i] - want[i]).abs() * 255.0).sum::<f32>() / 3.0;
            sum += d;
            far += usize::from(d > 24.0);
        }
        (sum / cpu.len() as f32, far as f32 * 100.0 / cpu.len() as f32)
    }
}
