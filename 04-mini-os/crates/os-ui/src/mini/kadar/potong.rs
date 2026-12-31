//! Potong tangkapan layar atau foto: tepi atas dan bawah ditarik, hasilnya PNG baru di folder foto.
use std::path::PathBuf;
use std::sync::Arc;

use super::{Aksi, Jembatan};
use crate::apps::layar::{potong, PotongAksi as A, PotongData};
use crate::apps::photos::{self as logika, Galeri, Gambar};
use crate::canvas::Backbuffer;
use crate::mini::anim::{blit_pixels, Rect};
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;
use mini_view::SKALA;

pub(super) struct L;

/// Bagian yang disisakan paling sedikit, persen.
const SELA: f32 = 15.0;

#[derive(Default)]
struct Potong {
    gambar: Option<Arc<Gambar>>,
    /// Foto yang diedit; `None` = tangkapan layar.
    asal: Option<PathBuf>,
    atas: f32,
    bawah: f32,
    /// Tepi yang dipegang (true = atas) dan nilainya saat jari turun.
    pegang: Option<(bool, f32)>,
}

impl MiniOs {
    /// Tangkap yang sedang tampil, lalu buka pemotongnya.
    pub(in crate::mini) fn tangkap_layar(&mut self) {
        let (tekan, terang) = (self.press.take(), std::mem::replace(&mut self.prefs.brightness, 100));
        let mut bb = Backbuffer::new(self.width as u32, self.height as u32);
        self.render(&mut bb);
        (self.press, self.prefs.brightness) = (tekan, terang);
        self.potong_gambar(Gambar { w: bb.width, h: bb.height, px: bb.pixels }, None);
    }

    pub(super) fn potong_gambar(&mut self, g: Gambar, asal: Option<PathBuf>) {
        *self.simpanan::<Potong>() = Potong { gambar: Some(Arc::new(g)), asal, atas: 0.0, bawah: 100.0, pegang: None };
        self.buka_layar("potong");
    }

    /// Tulis hasilnya dan tutup layarnya.
    fn simpan_potongan(&mut self) -> Option<PathBuf> {
        let (dir, t) = (self.photo_dir(), self.today());
        let detik = self.local_secs().rem_euclid(86_400);
        let p = self.simpanan::<Potong>();
        let g = p.gambar.clone()?;
        let hasil = match &p.asal {
            Some(asal) => logika::simpan_potong(asal, p.atas, p.bawah),
            None => {
                let nama = format!("Screenshot {:04}-{:02}-{:02} {:02}{:02}{:02}.png", t.0, t.1, t.2, detik / 3600, detik / 60 % 60, detik % 60);
                logika::simpan_bagian(&g, p.atas, p.bawah, &dir.join(nama))
            }
        };
        if hasil.is_none() {
            self.show_toast("Could not save, storage may be full");
            return None;
        }
        self.simpanan::<Potong>().gambar = None;
        self.tutup_layar("potong");
        self.simpanan::<Galeri>().segarkan();
        hasil
    }
}

/// Kotak gambar di layar `l` x `t` px CSS: (x, lebar, tinggi); setinggi 420 di layar 640 seperti mockup.
fn bingkai(l: f32, t: f32, g: &Gambar) -> (f32, f32, f32) {
    let rasio = g.w as f32 / g.h.max(1) as f32;
    let h = (t - 220.0).min((l - 24.0) / rasio);
    let w = h * rasio;
    ((l - w) / 2.0, w, h)
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.di_atas("potong")
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let (l, t) = (os.width as f32 / SKALA, os.height as f32 / SKALA);
        let base = os.tokens().base_bg;
        bb.fill_rect(0, 0, os.width, os.height, base);
        let p = os.simpanan::<Potong>();
        let Some(g) = p.gambar.clone() else { return };
        let (x, w, h) = bingkai(l, t, &g);
        let data = PotongData {
            judul: if p.asal.is_some() { "Edit photo" } else { "Screenshot" }.into(),
            sub: format!("Drag the edges. Keeping {}%", (p.bawah - p.atas).round()),
            x: x / l,
            w: w / l,
            h,
            atas: p.atas / 100.0 * h,
            bawah: (100.0 - p.bawah) / 100.0 * h,
            y_atas: p.atas / 100.0,
            y_bawah: p.bawah / 100.0,
        };
        let px = |v: f32| (v * SKALA).round() as i32;
        blit_pixels(bb, &g.px, g.w, g.h, Rect::new(px(x), px(108.0), px(w), px(h)), 0, 255);
        os.pasang(bb, potong(&data), (0.0, 1.0), Aksi::Potong);
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        let p = os.simpanan::<Potong>();
        p.pegang = match aksi {
            Some(Aksi::Potong(A::Atas)) => Some((true, p.atas)),
            Some(Aksi::Potong(A::Bawah)) => Some((false, p.bawah)),
            _ => None,
        };
    }
    fn geser(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32, _dx: i32, dy: i32) -> bool {
        let (l, t) = (os.width as f32 / SKALA, os.height as f32 / SKALA);
        let p = os.simpanan::<Potong>();
        let (Some((atas, awal)), Some(g)) = (p.pegang, &p.gambar) else { return false };
        let kini = awal + dy as f32 / SKALA / bingkai(l, t, g).2 * 100.0;
        if atas {
            p.atas = kini.clamp(0.0, p.bawah - SELA);
        } else {
            p.bawah = kini.clamp(p.atas + SELA, 100.0);
        }
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Potong(a) = aksi else { return };
        let foto = os.simpanan::<Potong>().asal.is_some();
        match a {
            A::Atas | A::Bawah => {}
            A::Buang => {
                os.simpanan::<Potong>().gambar = None;
                os.tutup_layar("potong");
            }
            A::Bagi => {
                if let Some(p) = os.simpan_potongan() {
                    os.bagikan(if foto { "Share photo" } else { "Share screenshot" }, p.display().to_string());
                }
            }
            A::Simpan => {
                if os.simpan_potongan().is_none() {
                    return;
                }
                if foto {
                    os.show_toast("Saved a copy");
                } else {
                    if !os.locked {
                        os.dispatch(MiniAction::GoHome);
                    }
                    os.notify(MiniAppId::Photos, "Screenshot saved", "In Photos");
                }
            }
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.locked = false;
        let px = (0..320).flat_map(|y| (0..180).map(move |x| (0xf6 - y / 3) << 16 | (0xb3 - y / 4) << 8 | (0x6b + x / 3))).collect();
        os.potong_gambar(Gambar { w: 180, h: 320, px }, None);
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn tangkap_potong_simpan() {
        let mut hp = Hp::baru("potong");
        let dir = std::env::temp_dir().join(format!("uji-potong-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        hp.os.conf_path = dir.join("os.conf");
        hp.os.locked = false;
        hp.os.tangkap_layar();
        hp.diam();
        let (x, y) = hp.os.debug_kadar(Aksi::Potong(A::Atas)).expect("tepi atas");
        hp.geser((x, y), (x, y + 210));
        assert_eq!(hp.os.simpanan::<Potong>().atas.round(), 25.0);
        let (x, y) = hp.os.debug_kadar(Aksi::Potong(A::Bawah)).expect("tepi bawah");
        hp.geser((x, y), (x, y - 800));
        assert_eq!(hp.os.simpanan::<Potong>().bawah.round(), 40.0, "tidak boleh melewati tepi atas");
        hp.ketuk(Aksi::Potong(A::Simpan));
        assert!(!hp.os.di_atas("potong"));
        let foto = std::fs::read_dir(hp.os.photo_dir()).unwrap().next().unwrap().unwrap().path();
        let g = logika::baca(&foto).unwrap();
        assert_eq!((g.w, g.h), (hp.os.width, hp.os.height * 15 / 100));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
