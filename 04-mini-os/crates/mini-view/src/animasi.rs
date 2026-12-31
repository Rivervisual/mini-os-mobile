//! Kurva percepatan, `@keyframes`, evaluasi animasi, dan komposisi transformasi induk → anak.
use super::{Keadaan, Kotak};

/// Kurva percepatan animasi CSS (`@keyframes`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kurva {
    Linear,
    Ease,
    EaseOut,
    EaseInOut,
    CubicBezier(f32, f32, f32, f32),
}

impl Kurva {
    pub fn nilai(self, t: f32) -> f32 {
        match self {
            Kurva::Linear => t.clamp(0.0, 1.0),
            Kurva::Ease => bezier(t, 0.25, 0.1, 0.25, 1.0),
            Kurva::EaseOut => bezier(t, 0.0, 0.0, 0.58, 1.0),
            Kurva::EaseInOut => bezier(t, 0.42, 0.0, 0.58, 1.0),
            Kurva::CubicBezier(x1, y1, x2, y2) => bezier(t, x1, y1, x2, y2),
        }
    }
}

/// Satu titik kunci (`keyframe`) animasi CSS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameKunci {
    /// Posisi 0.0..=1.0.
    pub p: f32,
    pub alfa: Option<f32>,
    /// Geser `(nilai, persen)`.
    pub tx: Option<(f32, bool)>,
    pub ty: Option<(f32, bool)>,
    pub sx: Option<f32>,
    pub sy: Option<f32>,
    /// Rotasi sumbu X (derajat) — diproyeksikan ke `scale_y = cos(deg)`.
    pub rot_x: Option<f32>,
}

/// Definisi animasi CSS (`animation` + `@keyframes`).
#[derive(Clone, Debug, PartialEq)]
pub struct Animasi {
    pub durasi: f32,
    pub tunda: f32,
    pub ulang: bool,
    pub balik: bool,
    pub tahan: bool,
    pub kurva: Kurva,
    pub frame: Vec<FrameKunci>,
}

/// Transformasi afin 2D kumulatif (skala + geser + opacity) dari akar sampai elemen.
#[derive(Clone, Copy)]
pub(crate) struct Xf {
    pub sx: f32,
    pub sy: f32,
    pub tx: f32,
    pub ty: f32,
    pub alfa: f32,
}

pub(crate) fn hitung_xf<A: Copy + PartialEq>(
    i: usize,
    kotak: &[Kotak<A>],
    cache: &mut [Option<Xf>],
    keadaan: &Keadaan<A>,
) -> Xf {
    if let Some(c) = cache[i] {
        return c;
    }
    let k = &kotak[i];
    let sedang_aktif = k.aksi.is_some() && k.aksi == keadaan.ditekan;
    let ak = sedang_aktif.then_some(k.aktif).flatten();
    let (dy, pekat) = if k.gerak { keadaan.geser } else { (0.0, 1.0) };
    let base_alfa = ak.and_then(|a| a.alfa).unwrap_or(k.alfa);
    let (btx, bty) = match k.geser_statis {
        Some((gx, gy)) => (if gx.1 { gx.0 * k.w } else { gx.0 }, if gy.1 { gy.0 * k.h } else { gy.0 }),
        None => (0.0, 0.0),
    };
    let (tx_css, ty_css, sx_l, sy_l, anim_alfa) = match &k.animasi {
        Some(anim) => evaluasi_animasi(anim, keadaan.waktu, k.w, k.h, base_alfa, btx, bty),
        None => (btx, bty, 1.0, 1.0, base_alfa),
    };
    let ox = k.x + k.w * k.asal_skala.0;
    let oy = k.y + k.h * k.asal_skala.1;
    let lokal = Xf {
        sx: sx_l,
        sy: sy_l,
        tx: ox * (1.0 - sx_l) + tx_css,
        ty: oy * (1.0 - sy_l) + ty_css + dy,
        alfa: (anim_alfa * pekat).clamp(0.0, 1.0),
    };
    let hasil = match k.induk {
        Some(p) => {
            let pf = hitung_xf(p, kotak, cache, keadaan);
            Xf {
                sx: pf.sx * lokal.sx,
                sy: pf.sy * lokal.sy,
                tx: pf.sx * lokal.tx + pf.tx,
                ty: pf.sy * lokal.ty + pf.ty,
                alfa: (pf.alfa * lokal.alfa).clamp(0.0, 1.0),
            }
        }
        None => lokal,
    };
    cache[i] = Some(hasil);
    hasil
}

#[allow(clippy::type_complexity)]
fn evaluasi_animasi(
    anim: &Animasi,
    waktu: f32,
    w: f32,
    h: f32,
    base_alfa: f32,
    base_tx: f32,
    base_ty: f32,
) -> (f32, f32, f32, f32, f32) {
    if anim.frame.is_empty() || anim.durasi <= 0.0 {
        return (base_tx, base_ty, 1.0, 1.0, base_alfa);
    }
    let elapsed = waktu - anim.tunda;
    let raw_t = if elapsed <= 0.0 {
        0.0
    } else if anim.ulang {
        let siklus = elapsed / anim.durasi;
        let f = siklus.fract();
        if anim.balik && (siklus.floor() as i64) % 2 == 1 { 1.0 - f } else { f }
    } else if elapsed >= anim.durasi {
        if anim.tahan { 1.0 } else { return (base_tx, base_ty, 1.0, 1.0, base_alfa); }
    } else {
        elapsed / anim.durasi
    };
    let t = anim.kurva.nilai(raw_t);
    let default_kf = |p: f32| FrameKunci { p, alfa: None, tx: None, ty: None, sx: None, sy: None, rot_x: None };
    let first = &anim.frame[0];
    let last = &anim.frame[anim.frame.len() - 1];
    let implicit_start = default_kf(0.0);
    let implicit_end = default_kf(1.0);
    let (a, b) = if t < first.p {
        (&implicit_start, first)
    } else if t > last.p {
        (last, &implicit_end)
    } else {
        let mut pair = (first, first);
        for w in anim.frame.windows(2) {
            if t >= w[0].p && t <= w[1].p {
                pair = (&w[0], &w[1]);
                break;
            }
        }
        pair
    };
    let frac = if (b.p - a.p).abs() < 1e-6 { 0.0 } else { ((t - a.p) / (b.p - a.p)).clamp(0.0, 1.0) };
    let lerp = |x: f32, y: f32| x + (y - x) * frac;
    let to_px = |v: (f32, bool), dim: f32| if v.1 { v.0 * dim } else { v.0 };
    let alfa = lerp(a.alfa.unwrap_or(base_alfa), b.alfa.unwrap_or(base_alfa));
    let tx = lerp(a.tx.map_or(base_tx, |v| to_px(v, w)), b.tx.map_or(base_tx, |v| to_px(v, w)));
    let ty = lerp(a.ty.map_or(base_ty, |v| to_px(v, h)), b.ty.map_or(base_ty, |v| to_px(v, h)));
    let sx = lerp(a.sx.unwrap_or(1.0), b.sx.unwrap_or(1.0));
    let sy_raw = lerp(a.sy.unwrap_or(1.0), b.sy.unwrap_or(1.0));
    let rot_x = lerp(a.rot_x.unwrap_or(0.0), b.rot_x.unwrap_or(0.0));
    let sy = sy_raw * rot_x.to_radians().cos().abs();
    (tx, ty, sx, sy, alfa)
}

/// Solver cubic-bezier(x1, y1, x2, y2) untuk kurva animasi CSS.
fn bezier(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let b = |u: f32, a: f32, c: f32| 3.0 * u * (1.0 - u) * (1.0 - u) * a + 3.0 * u * u * (1.0 - u) * c + u * u * u;
    let (mut rendah, mut tinggi) = (0.0, 1.0);
    for _ in 0..24 {
        let u = (rendah + tinggi) / 2.0;
        if b(u, x1, x2) < t { rendah = u } else { tinggi = u }
    }
    b(rendah, y1, y2)
}

/// cubic-bezier(.1,.9,.2,1) — kurva WP dari mockup, t 0..1.
pub fn kurva(t: f32) -> f32 {
    bezier(t, 0.1, 0.9, 0.2, 1.0)
}
