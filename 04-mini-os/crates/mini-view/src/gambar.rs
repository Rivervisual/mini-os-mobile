//! Primitif gambar kotak, gradien, bayangan, garis tepi, dan clipping jendela/potong.
use mini_ui_kit::{MiniIconCache, UiPainter};

use super::animasi::Xf;
use super::gaya::{campur_warna, cerah, kali_cerah, Bayangan, Tema, Warna};
use super::huruf::{self, Huruf};
use super::{Keadaan, Kotak, SKALA};

#[allow(clippy::too_many_arguments)]
pub(crate) fn gambar_kotak<A: Copy + PartialEq>(
    k: &Kotak<A>,
    xf: Xf,
    tekan: Option<(f32, f32, f32, f32)>,
    sedang_aktif: bool,
    p: &mut dyn UiPainter,
    f: &mut Huruf,
    ikon: &mut MiniIconCache,
    tema: &Tema,
    keadaan: &Keadaan<A>,
    active_clip: &mut Option<[i32; 4]>,
) {
    let tepi = |v: f32| if v.is_finite() { (v * SKALA).round() as i32 } else if v > 0.0 { i32::MAX } else { i32::MIN };
    let jendela = (tepi(k.jendela.0), tepi(k.jendela.1));
    let kanan_px = (k.kanan * SKALA).round() as i32;
    let eff_x = xf.sx * k.x + xf.tx;
    let eff_y = xf.sy * k.y + xf.ty;
    let eff_w = k.w * xf.sx;
    let eff_h = k.h * xf.sy;
    let (x, y) = ((eff_x * SKALA).round() as i32, (eff_y * SKALA).round() as i32);
    let (x2, y2) = (((eff_x + eff_w) * SKALA).round() as i32, ((eff_y + eff_h) * SKALA).round() as i32);
    // Lewati kotak yang sepenuhnya berada di luar jendela gulir (hemat CPU & overdraw GPU).
    let (shadow_pad_top, shadow_pad_bot) = match k.bayangan {
        Some(Bayangan::Jatuh { dy: sdy, kabur, .. }) => {
            let p = ((sdy.abs() + kabur) * SKALA).ceil() as i32;
            (p, p)
        }
        _ => (0, 0),
    };
    if y2 + shadow_pad_bot <= jendela.0 || y - shadow_pad_top >= jendela.1 {
        return;
    }
    let has_clip = jendela.0 > i32::MIN / 2 || jendela.1 < i32::MAX / 2 || (k.kanan.is_finite() && kanan_px < p.width());
    let want_clip = if has_clip {
        let cx0 = 0;
        let cy0 = jendela.0.max(0);
        let cx1 = kanan_px.min(p.width()).max(0);
        let cy1 = jendela.1.min(p.height()).max(0);
        Some([cx0, cy0, (cx1 - cx0).max(0), (cy1 - cy0).max(0)])
    } else {
        None
    };
    let mut gpu_clip = active_clip.is_some();
    if *active_clip != want_clip {
        if active_clip.is_some() {
            p.pop_clip();
            *active_clip = None;
            gpu_clip = false;
        }
        if let Some(c) = want_clip {
            if p.push_clip(c[0], c[1], c[2], c[3]) {
                *active_clip = Some(c);
                gpu_clip = true;
            }
        }
    }
    let mut jendela_p;
    let mut potongan;
    let p: &mut dyn UiPainter = if gpu_clip || !has_clip {
        &mut *p
    } else {
        jendela_p = Jendela { p: &mut *p, atas: jendela.0, bawah: jendela.1 };
        potongan = Potong { p: &mut jendela_p, kanan: kanan_px };
        &mut potongan
    };
    let ak = sedang_aktif.then_some(k.aktif).flatten();
    let faktor_cerah = ak.and_then(|a| a.cerah).unwrap_or(k.cerah);
    let ada_override_warna = ak.is_some_and(|a| a.latar.is_some() || a.warna.is_some() || a.cerah.is_some());
    let di_dalam = !ada_override_warna && tekan.is_some_and(|(x, y, w, h)| k.x >= x && k.y >= y && k.x + k.w <= x + w && k.y + k.h <= y + h);
    let warna = |w: Warna| {
        let base = tema.rgb(w);
        let c = if di_dalam { cerah(base) } else { base };
        kali_cerah(c, faktor_cerah)
    };
    let alfa = (xf.alfa.clamp(0.0, 1.0) * 255.0).round() as u8;
    let atas = k.atas * SKALA;
    let (w_px, h_px) = (x2 - x, y2 - y);
    let sudut_px = k.sudut.map(|s| s.map(|r| r * SKALA)).unwrap_or([k.radius * SKALA; 4]);
    let latar = ak.and_then(|a| a.latar).or(k.latar);
    let warna_teks = ak.and_then(|a| a.warna).unwrap_or(k.warna);
    if let Some(Bayangan::Jatuh { dx, dy: sdy, kabur, alfa: ba }) = k.bayangan {
        bayangan_jatuh(p, (x, y, w_px, h_px), sudut_px, (dx * SKALA).round() as i32, (sdy * SKALA).round() as i32, (kabur * SKALA).round() as i32, ba, atas);
    }
    if let Some((mendatar, awal, akhir)) = k.gradien {
        gradien_kotak(p, (x, y, w_px, h_px), sudut_px, mendatar, warna(awal), warna(akhir), alfa, atas);
    } else if let Some(c) = latar.filter(|_| k.kurva.len() > 1) {
        bawah_kurva(p, (x, y, w_px, h_px), &k.kurva, warna(c), alfa);
    } else if let Some(c) = latar {
        if let Some(s) = k.sudut {
            kotak_sudut(p, (x, y, w_px, h_px), s.map(|r| r * SKALA), warna(c), alfa, atas);
        } else {
            kotak_latar(p, (x, y, w_px, h_px), (k.radius * SKALA) as i32, warna(c), alfa, atas);
        }
    }
    // tombol tanpa latar yang ditekan: lapisan tipis, seperti :active di mockup
    if k.gradien.is_none() && latar.is_none() && k.aksi.is_some() && k.aksi == keadaan.ditekan && ak.is_none() {
        p.fill_rect_alpha(x, y, w_px, h_px, tema.fg, 26);
    }
    if let Some((tebal, c)) = k.garis {
        let t_px = (tebal * SKALA).round().max(1.0) as i32;
        garis_kotak(p, (x, y, w_px, h_px), sudut_px, t_px, warna(c), alfa, atas);
    }
    if let Some(Bayangan::Inset { tebal, warna: c }) = k.bayangan {
        let t_px = (tebal * SKALA).round().max(1.0) as i32;
        garis_kotak(p, (x, y, w_px, h_px), sudut_px, t_px, warna(c), alfa, atas);
    }
    if let Some((tebal, c, offset)) = k.tepi_luar {
        let t_px = (tebal * SKALA).round().max(1.0) as i32;
        let off = (offset * SKALA).round() as i32;
        let s = sudut_px.map(|r| (r + off as f32).max(0.0));
        garis_kotak(p, (x - off, y - off, w_px + off * 2, h_px + off * 2), s, t_px, warna(c), alfa, atas);
    }
    if let Some((tebal, c)) = k.garis_atas {
        let t_px = (tebal * SKALA).round().max(1.0) as i32;
        let y_mulai = y.max(atas.ceil() as i32);
        let h_garis = (y + t_px).min(y2) - y_mulai;
        if w_px > 0 && h_garis > 0 {
            p.fill_rect_alpha(x, y_mulai, w_px, h_garis, warna(c), alfa);
        }
    }
    if let Some(teks) = &k.teks {
        let [kiri, naik, kanan, turun] = k.bantalan;
        let geser_y = eff_y - k.y;
        let (tx, ty, tw, th) = (eff_x + kiri, k.y + k.naik + naik, eff_w - kiri - kanan, eff_h - naik - turun);
        let pendek = k.pangkas.then(|| f.pangkas(teks, tw, k.huruf, k.jarak, k.tabular)).flatten();
        let gaya = huruf::Gaya {
            ukuran_css: k.huruf,
            jarak_css: k.jarak,
            tabular: k.tabular,
            tengah: k.tengah,
            coret: k.coret,
            rgb: warna(warna_teks),
            alfa,
            atas,
            geser: (geser_y - k.naik) * SKALA,
        };
        match k.bungkus {
            Some(baris) => {
                for (i, isi) in f.pecah(teks, tw + 0.01, k.huruf, k.jarak, k.tabular).iter().enumerate() {
                    f.tulis(p, isi, (tx * SKALA, (ty + i as f32 * baris) * SKALA, tw * SKALA, baris * SKALA), gaya);
                }
            }
            None => f.tulis(p, pendek.as_ref().unwrap_or(teks), (tx * SKALA, ty * SKALA, tw * SKALA, th * SKALA), gaya),
        }
    }
    // ikon tidak pernah berada di dalam bidang yang dipotong
    if let Some(i) = k.ikon {
        if (y as f32) >= atas {
            ikon.draw_exact(p, i, (x + x2) / 2, (y + y2) / 2, w_px as u32, warna(warna_teks));
        }
    }
}

/// Drop-shadow berlapis ringan (hemat CPU di ARM Cortex-A53).
#[allow(clippy::too_many_arguments)]
fn bayangan_jatuh(p: &mut dyn UiPainter, (x, y, w, h): (i32, i32, i32, i32), s: [f32; 4], dx: i32, dy: i32, kabur: i32, alfa: f32, atas: f32) {
    if w <= 0 || h <= 0 || alfa <= 0.0 {
        return;
    }
    if atas <= y as f32 {
        let radii = s.map(|r| r.round() as i32);
        let a8 = (alfa.clamp(0.0, 1.0) * 255.0).round() as u8;
        if p.draw_shadow([x + dx, y + dy, w, h], radii, kabur.max(1), 0x000000, a8) {
            return;
        }
    }
    let lapis = 4;
    let base_a = (alfa.clamp(0.0, 1.0) * 255.0) / (lapis as f32 * 1.4);
    for i in (0..lapis).rev() {
        let kembang = (kabur * (i + 1) / (lapis * 2)).max(1);
        let a = (base_a * (1.0 - i as f32 / (lapis as f32 + 1.0))).round().clamp(0.0, 255.0) as u8;
        kotak_sudut(
            p,
            (x + dx - kembang, y + dy - kembang / 2, w + kembang * 2, h + kembang * 2),
            s.map(|r| r + kembang as f32),
            0x000000,
            a,
            atas,
        );
    }
}

/// Gradien linear 2 warna (tegak = `to bottom`, mendatar = `to right`), ikut sudut bulat.
#[allow(clippy::too_many_arguments)]
fn gradien_kotak(p: &mut dyn UiPainter, (x, y, w, h): (i32, i32, i32, i32), s: [f32; 4], mendatar: bool, awal: u32, akhir: u32, alfa: u8, atas: f32) {
    if w <= 0 || h <= 0 || alfa == 0 || atas >= (y + h) as f32 {
        return;
    }
    if atas <= y as f32 {
        let radii = s.map(|r| r.round() as i32);
        let grad_mode = if mendatar { 1 } else { 2 };
        if p.draw_box([x, y, w, h], radii, awal, akhir, alfa, 0, 0, grad_mode) {
            return;
        }
    }
    let bulat = s.iter().any(|&r| r > 0.0);
    let campur_f = |t: f32| {
        let persen = (t.clamp(0.0, 1.0) * 100.0).round() as u32;
        campur_warna(akhir, awal, persen)
    };
    let y0 = y.max(atas.ceil() as i32);
    let hh = y + h - y0;
    if hh <= 0 {
        return;
    }
    if mendatar {
        let denom = (w - 1).max(1) as f32;
        if !bulat {
            // Gabung jadi paling banyak 32 pita agar hemat draw call GPU di Adreno 505.
            let step = (w / 32).max(1);
            let mut i = 0;
            while i < w {
                let sw = step.min(w - i);
                let t = (i as f32 + sw as f32 * 0.5) / denom;
                p.fill_rect_alpha(x + i, y0, sw, hh, campur_f(t), alfa);
                i += sw;
            }
            return;
        }
        let rmax = s[0].max(s[1]).max(s[2]).max(s[3]).ceil() as i32;
        let mid_step = ((w - rmax * 2) / 16).max(1);
        let mut mask = vec![0u8; hh as usize];
        let mut i = 0;
        while i < w {
            if i >= rmax && i < w - rmax {
                let sw = mid_step.min(w - rmax - i);
                let t = (i as f32 + sw as f32 * 0.5) / denom;
                p.fill_rect_alpha(x + i, y0, sw, hh, campur_f(t), alfa);
                i += sw;
                continue;
            }
            let color = campur_f(i as f32 / denom);
            for (j, slot) in mask.iter_mut().enumerate() {
                let d = jarak_sudut(i as f32 + 0.5, (y0 - y + j as i32) as f32 + 0.5, w as f32, h as f32, s);
                *slot = ((0.5 - d).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            p.draw_alpha_mask(x + i, y0, 1, hh, &mask, color, alfa);
            i += 1;
        }
    } else {
        let denom = (h - 1).max(1) as f32;
        if !bulat {
            // Gabung jadi paling banyak 32 pita agar hemat draw call GPU di Adreno 505.
            let step = (h / 32).max(1);
            let mut ry = y0;
            while ry < y + h {
                let sh = step.min(y + h - ry);
                let t = ((ry - y) as f32 + sh as f32 * 0.5) / denom;
                p.fill_rect_alpha(x, ry, w, sh, campur_f(t), alfa);
                ry += sh;
            }
            return;
        }
        let rmax = s[0].max(s[1]).max(s[2]).max(s[3]).ceil() as i32;
        let mut mask = vec![0u8; w as usize];
        for ry in y0..y + h {
            let local_y = ry - y;
            let color = campur_f(local_y as f32 / denom);
            // Bagian tengah tanpa lengkungan sudut cukup fill_rect_alpha (hemat puluhan upload tekstur/frame!).
            if local_y >= rmax && local_y < h - rmax {
                p.fill_rect_alpha(x, ry, w, 1, color, alfa);
                continue;
            }
            let py = local_y as f32 + 0.5;
            for (i, slot) in mask.iter_mut().enumerate() {
                let d = jarak_sudut(i as f32 + 0.5, py, w as f32, h as f32, s);
                *slot = ((0.5 - d).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            p.draw_alpha_mask(x, ry, w, 1, &mask, color, alfa);
        }
    }
}

/// Jarak ke tepi persegi bersudut [tl, tr, br, bl] (negatif = di dalam).
fn jarak_sudut(px: f32, py: f32, w: f32, h: f32, s: [f32; 4]) -> f32 {
    let half = (w.min(h) * 0.5).max(0.0);
    let r = if py < h * 0.5 {
        if px < w * 0.5 { s[0] } else { s[1] }
    } else if px < w * 0.5 {
        s[3]
    } else {
        s[2]
    }
    .clamp(0.0, half);
    let qx = (px - w * 0.5).abs() - (w * 0.5 - r);
    let qy = (py - h * 0.5).abs() - (h * 0.5 - r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

/// Latar persegi dengan radius per sudut `[tl, tr, br, bl]` (px layar).
fn kotak_sudut(p: &mut dyn UiPainter, (x, y, w, h): (i32, i32, i32, i32), s: [f32; 4], rgb: u32, alfa: u8, atas: f32) {
    if w <= 0 || h <= 0 || alfa == 0 || atas >= (y + h) as f32 {
        return;
    }
    if (s[0] - s[1]).abs() < 0.01 && (s[1] - s[2]).abs() < 0.01 && (s[2] - s[3]).abs() < 0.01 {
        kotak_latar(p, (x, y, w, h), s[0] as i32, rgb, alfa, atas);
        return;
    }
    if atas <= y as f32 {
        let radii = s.map(|r| r.round() as i32);
        if p.draw_box([x, y, w, h], radii, rgb, rgb, alfa, 0, 0, 0) {
            return;
        }
    }
    let y0 = y.max(atas.floor() as i32);
    let tinggi = y + h - y0;
    if tinggi <= 0 {
        return;
    }
    let mut topeng = Vec::with_capacity((w * tinggi) as usize);
    for by in y0 - y..y0 - y + tinggi {
        let klip = ((y + by + 1) as f32 - atas).clamp(0.0, 1.0);
        for bx in 0..w {
            let d = jarak_sudut(bx as f32 + 0.5, by as f32 + 0.5, w as f32, h as f32, s);
            let tutup = (0.5 - d).clamp(0.0, 1.0) * klip;
            topeng.push((tutup * 255.0).round() as u8);
        }
    }
    let unclipped = y0 == y && tinggi == h;
    if unclipped {
        let key = (0xCu64 << 60)
            | (u64::from(w as u16) << 44)
            | (u64::from(h as u16) << 28)
            | (u64::from((s[0].round() as u8) & 0x7F) << 21)
            | (u64::from((s[1].round() as u8) & 0x7F) << 14)
            | (u64::from((s[2].round() as u8) & 0x7F) << 7)
            | u64::from((s[3].round() as u8) & 0x7F);
        p.draw_alpha_mask_keyed(key, x, y0, w, tinggi, &topeng, rgb, alfa);
    } else {
        p.draw_alpha_mask(x, y0, w, tinggi, &topeng, rgb, alfa);
    }
}

/// Garis tepi penuh persegi (mendukung radius per sudut dan ketebalan > 1 px).
fn garis_kotak(p: &mut dyn UiPainter, (x, y, w, h): (i32, i32, i32, i32), s: [f32; 4], tebal: i32, rgb: u32, alfa: u8, atas: f32) {
    if w <= 0 || h <= 0 || tebal <= 0 || alfa == 0 || atas >= (y + h) as f32 {
        return;
    }
    if s.iter().all(|&r| r <= 0.0) {
        let t = tebal.min(w / 2).min(h / 2).max(1);
        let isi = |p: &mut dyn UiPainter, rx: i32, ry: i32, rw: i32, rh: i32| {
            let y0 = ry.max(atas.ceil() as i32);
            let hh = (ry + rh) - y0;
            if rw > 0 && hh > 0 {
                p.fill_rect_alpha(rx, y0, rw, hh, rgb, alfa);
            }
        };
        isi(p, x, y, w, t);
        isi(p, x, y + h - t, w, t);
        isi(p, x, y + t, t, h - t * 2);
        isi(p, x + w - t, y + t, t, h - t * 2);
        return;
    }
    let seragam = (s[0] - s[1]).abs() < 0.01 && (s[1] - s[2]).abs() < 0.01 && (s[2] - s[3]).abs() < 0.01;
    if seragam && tebal == 1 && atas <= y as f32 {
        p.stroke_round_alpha(x, y, w, h, s[0] as i32, rgb, alfa);
        return;
    }
    if atas <= y as f32 {
        let radii = s.map(|r| r.round() as i32);
        // grad_mode == 3: border-only (fill transparan, border memakai `alfa`).
        if p.draw_box([x, y, w, h], radii, 0, 0, alfa, tebal, rgb, 3) {
            return;
        }
    }
    let y0 = y.max(atas.floor() as i32);
    let tinggi = y + h - y0;
    if tinggi <= 0 {
        return;
    }
    let tf = tebal as f32;
    let mut topeng = Vec::with_capacity((w * tinggi) as usize);
    for by in y0 - y..y0 - y + tinggi {
        let klip = ((y + by + 1) as f32 - atas).clamp(0.0, 1.0);
        for bx in 0..w {
            let d = jarak_sudut(bx as f32 + 0.5, by as f32 + 0.5, w as f32, h as f32, s);
            let luar = (0.5 - d).clamp(0.0, 1.0);
            let dalam = (0.5 - (d + tf)).clamp(0.0, 1.0);
            let tutup = (luar - dalam).clamp(0.0, 1.0) * klip;
            topeng.push((tutup * 255.0).round() as u8);
        }
    }
    p.draw_alpha_mask(x, y0, w, tinggi, &topeng, rgb, alfa);
}

/// Isi bidang di bawah garis lurus antar titik; tepi atasnya dihaluskan.
/// Kolom yang jatuh pada baris yang sama digabung agar hemat draw call GPU di Adreno 505.
fn bawah_kurva(p: &mut dyn UiPainter, (x, y, w, h): (i32, i32, i32, i32), titik: &[f32], rgb: u32, alfa: u8) {
    let mut i = 0;
    while i < w {
        let t = (i as f32 + 0.5) / w as f32 * (titik.len() - 1) as f32;
        let (a, sisa) = (t as usize, t.fract());
        let v = titik[a] + (titik[(a + 1).min(titik.len() - 1)] - titik[a]) * sisa;
        let atas = h as f32 * (1.0 - v.clamp(0.0, 1.0));
        let penuh = atas.ceil() as i32;
        let aa = (f32::from(alfa) * (penuh as f32 - atas)) as u8;
        let mut run = 1;
        while i + run < w {
            let tn = ((i + run) as f32 + 0.5) / w as f32 * (titik.len() - 1) as f32;
            let (an, sn) = (tn as usize, tn.fract());
            let vn = titik[an] + (titik[(an + 1).min(titik.len() - 1)] - titik[an]) * sn;
            let atas_n = h as f32 * (1.0 - vn.clamp(0.0, 1.0));
            let penuh_n = atas_n.ceil() as i32;
            let aa_n = (f32::from(alfa) * (penuh_n as f32 - atas_n)) as u8;
            if penuh_n == penuh && (aa_n as i32 - aa as i32).abs() <= 8 {
                run += 1;
            } else {
                break;
            }
        }
        p.fill_rect_alpha(x + i, y + penuh, run, h - penuh, rgb, alfa);
        if aa > 0 && penuh > 0 {
            p.fill_rect_alpha(x + i, y + penuh - 1, run, 1, rgb, aa);
        }
        i += run;
    }
}

/// Persegi (boleh bersudut bulat) yang hanya terlihat mulai baris `atas`.
fn kotak_latar(p: &mut dyn UiPainter, (x, y, w, h): (i32, i32, i32, i32), r: i32, rgb: u32, alfa: u8, atas: f32) {
    if w <= 0 || h <= 0 || alfa == 0 || atas >= (y + h) as f32 {
        return;
    }
    if atas <= y as f32 {
        match (r > 0, alfa == 255) {
            (true, true) => p.fill_round(x, y, w, h, r, rgb),
            (true, false) => p.fill_round_alpha(x, y, w, h, r, rgb, alfa),
            (false, true) => p.fill_rect(x, y, w, h, rgb),
            (false, false) => p.fill_rect_alpha(x, y, w, h, rgb, alfa),
        }
        return;
    }
    // Baris potong terisi sebagian, seperti clip-path di browser.
    let penuh = atas.ceil() as i32;
    let sisa = penuh as f32 - atas;
    if r > 0 {
        // sudut di atas garis potong hilang, sudut bawah tetap bulat
        let mut bagian = |atas, bawah, alfa| Jendela { p: &mut *p, atas, bawah }.fill_round_alpha(x, y, w, h, r, rgb, alfa);
        if sisa > 0.0 {
            bagian(penuh - 1, penuh, (f32::from(alfa) * sisa).round() as u8);
        }
        bagian(penuh, i32::MAX, alfa);
        return;
    }
    if sisa > 0.0 {
        p.fill_rect_alpha(x, penuh - 1, w, 1, rgb, (f32::from(alfa) * sisa).round() as u8);
    }
    let tinggi = y + h - penuh;
    if alfa == 255 {
        p.fill_rect(x, penuh, w, tinggi, rgb);
    } else {
        p.fill_rect_alpha(x, penuh, w, tinggi, rgb, alfa);
    }
}

/// Painter yang membuang baris di luar [atas, bawah): jendela bidang gulir.
struct Jendela<'a> {
    p: &'a mut dyn UiPainter,
    atas: i32,
    bawah: i32,
}

impl Jendela<'_> {
    fn baris(&self, y: i32, h: i32) -> (i32, i32) {
        let y1 = y.max(self.atas);
        (y1, y.saturating_add(h).min(self.bawah) - y1)
    }
}

impl UiPainter for Jendela<'_> {
    fn width(&self) -> i32 { self.p.width() }
    fn height(&self) -> i32 { self.p.height() }
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        let (y, h) = self.baris(y, h);
        if h > 0 { self.p.fill_rect(x, y, w, h, rgb); }
    }
    fn fill_rect_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32, alpha: u8) {
        let (y, h) = self.baris(y, h);
        if h > 0 { self.p.fill_rect_alpha(x, y, w, h, rgb, alpha); }
    }
    fn fill_round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32) {
        self.fill_round_alpha(x, y, w, h, r, rgb, 255);
    }
    fn fill_round_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32, alpha: u8) {
        let (y1, tinggi) = self.baris(y, h);
        if tinggi == h {
            self.p.fill_round_alpha(x, y, w, h, r, rgb, alpha);
        } else if tinggi > 0 && w > 0 {
            let r = r.min(w / 2).min(h / 2) as f32;
            let mut topeng = Vec::with_capacity((w * tinggi) as usize);
            for by in y1 - y..y1 - y + tinggi {
                let dy = (r - (by as f32 + 0.5)).max(by as f32 + 0.5 - (h as f32 - r)).max(0.0);
                for bx in 0..w {
                    let dx = (r - (bx as f32 + 0.5)).max(bx as f32 + 0.5 - (w as f32 - r)).max(0.0);
                    let tutup = if dx > 0.0 && dy > 0.0 { (r + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0) } else { 1.0 };
                    topeng.push((tutup * 255.0) as u8);
                }
            }
            self.p.draw_alpha_mask(x, y1, w, tinggi, &topeng, rgb, alpha);
        }
    }
    fn stroke_round_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32, alpha: u8) {
        if y >= self.atas && y.saturating_add(h) <= self.bawah {
            self.p.stroke_round_alpha(x, y, w, h, r, rgb, alpha);
        }
    }
    fn draw_alpha_mask_keyed(&mut self, key: u64, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32, alpha: u8) {
        let (y1, tinggi) = self.baris(y, h);
        if tinggi == h && w > 0 {
            self.p.draw_alpha_mask_keyed(key, x, y, w, h, mask, rgb, alpha);
        } else if tinggi > 0 && w > 0 {
            let awal = ((y1 - y) * w) as usize;
            self.p.draw_alpha_mask(x, y1, w, tinggi, &mask[awal..awal + (tinggi * w) as usize], rgb, alpha);
        }
    }
    fn draw_alpha_mask(&mut self, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32, alpha: u8) {
        let (y1, tinggi) = self.baris(y, h);
        if tinggi > 0 && w > 0 {
            let awal = ((y1 - y) * w) as usize;
            self.p.draw_alpha_mask(x, y1, w, tinggi, &mask[awal..awal + (tinggi * w) as usize], rgb, alpha);
        }
    }
    fn draw_box(
        &mut self,
        rect: [i32; 4],
        radii: [i32; 4],
        rgb0: u32,
        rgb1: u32,
        alpha: u8,
        border_w: i32,
        border_rgb: u32,
        grad_mode: i32,
    ) -> bool {
        let (_, tinggi) = self.baris(rect[1], rect[3]);
        if tinggi == rect[3] {
            self.p.draw_box(rect, radii, rgb0, rgb1, alpha, border_w, border_rgb, grad_mode)
        } else {
            false
        }
    }
    fn draw_shadow(&mut self, rect: [i32; 4], radii: [i32; 4], blur: i32, rgb: u32, alpha: u8) -> bool {
        let (_, tinggi) = self.baris(rect[1], rect[3]);
        if tinggi == rect[3] {
            self.p.draw_shadow(rect, radii, blur, rgb, alpha)
        } else {
            false
        }
    }
    fn draw_text(&mut self, font: &mut dyn mini_ui_kit::MiniFont, x: i32, y: i32, text: &str, px: u16, rgb: u32) {
        self.p.draw_text(font, x, y, text, px, rgb);
    }
    fn text_width(&mut self, font: &mut dyn mini_ui_kit::MiniFont, text: &str, px: u16) -> i32 {
        self.p.text_width(font, text, px)
    }
}

/// Painter yang membuang semua yang ada di kanan `kanan` (piksel layar).
struct Potong<'a> {
    p: &'a mut dyn UiPainter,
    kanan: i32,
}

impl UiPainter for Potong<'_> {
    fn width(&self) -> i32 { self.p.width() }
    fn height(&self) -> i32 { self.p.height() }
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        let w = w.min(self.kanan.saturating_sub(x));
        if w > 0 { self.p.fill_rect(x, y, w, h, rgb); }
    }
    fn fill_rect_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32, alpha: u8) {
        let w = w.min(self.kanan.saturating_sub(x));
        if w > 0 { self.p.fill_rect_alpha(x, y, w, h, rgb, alpha); }
    }
    fn fill_round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32) {
        self.fill_round_alpha(x, y, w, h, r, rgb, 255);
    }
    fn fill_round_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32, alpha: u8) {
        let lebar = w.min(self.kanan.saturating_sub(x));
        if lebar == w {
            self.p.fill_round_alpha(x, y, w, h, r, rgb, alpha);
        } else if lebar > 0 {
            let r = r.min(lebar);
            self.p.fill_round_alpha(x, y, (r * 2).min(lebar), h, r, rgb, alpha);
            if lebar > r { self.fill_rect_alpha(x + r, y, lebar - r, h, rgb, alpha); }
        }
    }
    fn stroke_round_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32, alpha: u8) {
        if x + w <= self.kanan { self.p.stroke_round_alpha(x, y, w, h, r, rgb, alpha); }
    }
    fn draw_alpha_mask_keyed(&mut self, key: u64, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32, alpha: u8) {
        let lebar = w.min(self.kanan.saturating_sub(x));
        if lebar == w {
            self.p.draw_alpha_mask_keyed(key, x, y, w, h, mask, rgb, alpha);
        } else if lebar > 0 {
            let potong: Vec<u8> = mask.chunks_exact(w as usize).flat_map(|b| &b[..lebar as usize]).copied().collect();
            self.p.draw_alpha_mask(x, y, lebar, h, &potong, rgb, alpha);
        }
    }
    fn draw_alpha_mask(&mut self, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32, alpha: u8) {
        let lebar = w.min(self.kanan.saturating_sub(x));
        if lebar == w {
            self.p.draw_alpha_mask(x, y, w, h, mask, rgb, alpha);
        } else if lebar > 0 {
            let potong: Vec<u8> = mask.chunks_exact(w as usize).flat_map(|b| &b[..lebar as usize]).copied().collect();
            self.p.draw_alpha_mask(x, y, lebar, h, &potong, rgb, alpha);
        }
    }
    fn draw_text(&mut self, font: &mut dyn mini_ui_kit::MiniFont, x: i32, y: i32, text: &str, px: u16, rgb: u32) {
        self.p.draw_text(font, x, y, text, px, rgb);
    }
    fn text_width(&mut self, font: &mut dyn mini_ui_kit::MiniFont, text: &str, px: u16) -> i32 {
        self.p.text_width(font, text, px)
    }
}
