use mini_view::SKALA;

use super::{Aksi, Jembatan};
use crate::apps::layar::{photos, PhotosAksi as A, PhotosAngka, PhotosBlok, PhotosData, PhotosPilih, PhotosSisir};
use crate::apps::photos::{self as logika, tutupi, Galeri, BOBOT, BULAN, SISIR};
use crate::canvas::Backbuffer;
use crate::mini::anim::{blit_pixels, Rect};
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;

pub(super) struct L;

/// Galeri yang sudah dimuat.
pub(super) fn galeri(os: &mut MiniOs) -> &mut Galeri {
    let dir = os.conf_path.parent().unwrap_or(std::path::Path::new(".")).join("photos");
    let geser = i64::from(os.prefs.tz_hours) * 3600;
    let hari_ini = os.local_secs().div_euclid(86_400);
    let g = os.simpanan::<Galeri>();
    g.muat(&dir, hari_ini, geser);
    g
}

/// Batang, angka biasa, dan angka terpilih pada sisir.
pub(super) fn sisir(g: &Galeri) -> (Vec<(f32, f32, f32)>, Vec<(f32, String)>, Vec<(f32, String)>) {
    let langkah = g.langkah();
    let x = |i: usize| i as f32 * langkah / SISIR;
    let batang = g.hitungan().iter().enumerate()
        .map(|(i, &c)| (x(i), 4.0 + c as f32 * 9.5, if i as u32 + 1 == g.hari { 100.0 } else { 34.0 }))
        .collect();
    let angka = (0..g.sampai as usize)
        .filter(|i| (i + 1) % 5 == 0 && *i as u32 + 1 != g.hari)
        .map(|i| (x(i), (i + 1).to_string()))
        .collect();
    let pilih = vec![(x(g.hari.saturating_sub(1) as usize), g.hari.to_string())];
    (batang, angka, pilih)
}

/// Bidang foto pada layar ini, px CSS (340 x 408 di layar 360 x 640).
fn bidang(os: &MiniOs) -> (f32, f32) {
    (os.width as f32 / SKALA - 20.0, os.height as f32 / SKALA - 232.0)
}

/// Letak petak foto hari terpilih di bidang `w` x `h`, px CSS.
fn kotak(n: usize, (w, h): (f32, f32)) -> Vec<[f32; 4]> {
    mini_view::petak(&BOBOT[..n.min(7)], w, h, 0.045)
        .iter()
        .map(|k| [k[0] * w, k[1] * h, (k[2] * w - 4.0).max(1.0), (k[3] * h - 4.0).max(1.0)])
        .collect()
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Photos) && os.content.viewer.is_none()
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let (lebar, tinggi) = bidang(os);
        let buka = os.kadar_foto_buka();
        let suka = buka.as_ref().is_some_and(|p| logika::suka(&os.prefs.kv, p));
        let g = galeri(os);
        let utuh = g.utuh;
        let berkas = g.pada(g.hari);
        let k = kotak(berkas.len(), (lebar, tinggi));
        let (batang, angka, pilih) = sisir(g);
        let data = PhotosData {
            judul: format!("{} {}", BULAN[g.bulan.1 as usize - 1], g.hari),
            jumlah: match berkas.len() {
                0 => "No photos this day".into(),
                1 => "1 photo".into(),
                n => format!("{n} photos"),
            },
            biasa: buka.is_none(),
            lihat: buka.is_some(),
            suka,
            hampa: berkas.is_empty(),
            blok: k.iter().enumerate()
                .map(|(i, k)| PhotosBlok { x: k[0] / lebar, y: k[1] / tinggi, w: k[2] / lebar, h: k[3], i: i as f32 })
                .collect(),
            sisir: batang.into_iter().map(|(x, h, warna)| PhotosSisir { x, h, warna }).collect(),
            angka: angka.into_iter().map(|(x, t)| PhotosAngka { x, t }).collect(),
            pilih: pilih.into_iter().map(|(x, t)| PhotosPilih { x, t }).collect(),
        };
        os.pasang(bb, photos(&data), (0.0, 1.0), Aksi::Photos);
        if let Some(p) = buka {
            let Some(gambar) = os.simpanan::<Galeri>().gambar(&p) else { return };
            let (w, h) = (os.width, os.height - (190.0 * SKALA) as i32);
            if utuh {
                let skala = (w as f32 / gambar.w as f32).min(h as f32 / gambar.h as f32);
                let (gw, gh) = ((gambar.w as f32 * skala) as i32, (gambar.h as f32 * skala) as i32);
                blit_pixels(bb, &gambar.px, gambar.w, gambar.h, Rect::new((w - gw) / 2, (h - gh) / 2, gw, gh), 0, 255);
            } else {
                let c = tutupi(&gambar, w, h);
                blit_pixels(bb, &c.px, c.w, c.h, Rect::new(0, 0, w, h), 0, 255);
            }
            return;
        }
        for (p, k) in berkas.iter().zip(&k) {
            let px = |v: f32| (v * SKALA).round() as i32;
            let (x, y, w, h) = (px(12.0 + k[0]), px(96.0 + k[1]), px(k[2]), px(k[3]));
            let key = (p.clone(), w, h);
            let cached = os.simpanan::<ThumbCache>().0.get(&key).cloned();
            if let Some(c) = cached {
                blit_pixels(bb, &c.px, c.w, c.h, Rect::new(x, y, w, h), px(7.0), 255);
            } else if let Some(gambar) = os.simpanan::<Galeri>().gambar(p) {
                let c = std::sync::Arc::new(tutupi(&gambar, w, h));
                blit_pixels(bb, &c.px, c.w, c.h, Rect::new(x, y, w, h), px(7.0), 255);
                os.simpanan::<ThumbCache>().0.insert(key, c);
            }
        }
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, x: i32) {
        if aksi == Some(Aksi::Photos(A::Sisir)) {
            pilih(os, Aksi::Photos(A::Sisir), x);
        }
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, x: i32, dx: i32, _dy: i32) -> bool {
        if aksi == Some(Aksi::Photos(A::Pic)) {
            os.simpanan::<Usap>().0 = dx;
            // selagi masih di tempat, tetap dihitung ketukan
            return dx.abs() > super::BATAS_KETUK;
        }
        if aksi != Some(Aksi::Photos(A::Sisir)) {
            return false;
        }
        pilih(os, Aksi::Photos(A::Sisir), x);
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        let langkah = std::mem::take(&mut os.simpanan::<Usap>().0);
        // seperempat layar sudah cukup untuk pindah foto
        if langkah.abs() * 4 < os.width {
            return false;
        }
        galeri(os).sebelah(-langkah.signum());
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Photos(a) = aksi else { return };
        let buka = os.kadar_foto_buka();
        match (a, buka) {
            (A::Foto(i), _) => {
                let g = galeri(os);
                g.buka = g.pada(g.hari).get(i as usize).cloned();
                g.utuh = false;
            }
            (A::Pic, _) => os.simpanan::<Galeri>().utuh ^= true,
            (A::Tutup, _) => os.simpanan::<Galeri>().buka = None,
            (A::Suka, Some(p)) => logika::ubah_suka(&mut os.prefs.kv, &p),
            (A::Bagi, Some(p)) => os.bagikan("Share photo", p.display().to_string()),
            (A::Edit, Some(p)) => match logika::baca(&p) {
                Some(g) => os.potong_gambar(g, Some(p)),
                None => os.show_toast("This photo cannot be edited"),
            },
            (A::Hapus, Some(p)) => {
                let Some(simpan) = logika::buang(&p) else { return os.show_toast("Could not delete this photo") };
                let hari = galeri(os).hari;
                muat_ulang(os, hari);
                os.urungkan("Photo deleted", move |os| {
                    let _ = std::fs::rename(&simpan, &p);
                    let hari = galeri(os).hari;
                    muat_ulang(os, hari);
                });
            }
            _ => {}
        }
    }
    fn di_dalam(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Galeri>().is_some_and(|g| g.buka.is_some())
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        os.simpanan::<Galeri>().buka.take().is_some()
    }
    fn tutup(&self, os: &mut MiniOs) {
        let g = os.simpanan::<Galeri>();
        g.buka = None;
        g.segarkan();
        os.simpanan::<ThumbCache>().0.clear();
        if os.snack.is_none() {
            logika::bersihkan(&os.photo_dir());
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        // keadaan = "hari;n,n,n,..." : banyak foto tiap tanggal Desember 2026 seperti mockup
        let (keadaan, lihat) = keadaan.split_once('|').unwrap_or((keadaan, ""));
        let (hari, n) = keadaan.split_once(';').unwrap();
        let n: Vec<u32> = n.split(',').map(|x| x.parse().unwrap()).collect();
        os.conf_path = std::env::temp_dir().join(format!("potret-foto-{}", std::process::id())).join("os.conf");
        uji::isi(os.conf_path.parent().unwrap(), &n);
        os.dispatch(crate::mini::state::MiniAction::OpenApp(MiniAppId::Photos));
        let g = galeri(os);
        g.sampai = n.len() as u32;
        g.hari = hari.parse().unwrap();
        if lihat == "lihat" {
            g.buka = g.pada(g.hari).first().cloned();
        }
    }
}

/// Jari yang sedang menggeser foto, px layar.
#[derive(Default)]
struct Usap(i32);

/// Cache hasil crop/resize thumbnail `(path, w, h)` agar `tutupi()` tidak berjalan ulang tiap frame.
#[derive(Default)]
struct ThumbCache(std::collections::HashMap<(std::path::PathBuf, i32, i32), std::sync::Arc<crate::apps::photos::Gambar>>);

/// Baca ulang folder tanpa pindah tanggal.
fn muat_ulang(os: &mut MiniOs, hari: u32) {
    os.simpanan::<Galeri>().segarkan();
    let g = galeri(os);
    g.buka = None;
    if hari <= g.sampai {
        g.hari = hari;
    }
}

fn pilih(os: &mut MiniOs, aksi: Aksi, x: i32) {
    if let Some(b) = os.kadar.as_ref().and_then(|s| s.bagian(aksi, x)) {
        galeri(os).pilih(b);
    }
}

#[cfg(test)]
pub(super) mod uji {
    use super::*;
    use crate::apps::photos::{tulis, Gambar};
    use crate::mini::kadar_tests::Hp;

    /// Tulis `n[i]` foto bertanggal (i+1) Desember 2026 ke `<dir>/photos`.
    pub(in crate::mini) fn isi(dir: &std::path::Path, n: &[u32]) {
        let foto = dir.join("photos");
        let _ = std::fs::remove_dir_all(&foto);
        std::fs::create_dir_all(&foto).unwrap();
        // 1 Desember 2026 = hari ke-20788 sejak epoch
        for (d, &c) in n.iter().enumerate() {
            for i in 0..c {
                let p = foto.join(format!("{d:02}-{i}.png"));
                tulis(&p, &Gambar { w: 8, h: 8, px: vec![0x336699; 64] }).unwrap();
                let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs((20_788 + d as u64) * 86_400 + 43_200);
                std::fs::File::options().write(true).open(&p).unwrap().set_modified(t).unwrap();
            }
        }
    }

    #[test]
    fn sisir_memilih_hari_dan_petak_membuka_foto() {
        let mut hp = Hp::baru("photos");
        hp.os.conf_path = std::env::temp_dir().join(format!("uji-foto-{}", std::process::id())).join("os.conf");
        isi(hp.os.conf_path.parent().unwrap(), &[0, 2, 5]);
        hp.os.dispatch(crate::mini::state::MiniAction::OpenApp(MiniAppId::Photos));
        hp.diam();
        assert_eq!(galeri(&mut hp.os).hari, 3, "hari foto terbaru");
        let (_, y) = hp.os.debug_kadar(Aksi::Photos(A::Sisir)).unwrap();
        // batang kedua: x = 12 + 14 + 5 px CSS
        hp.geser((62, y), (62, y));
        hp.diam();
        assert_eq!(galeri(&mut hp.os).hari, 2);
        let (x, y) = hp.os.debug_kadar(Aksi::Photos(A::Foto(1))).expect("petak kedua");
        hp.geser((x, y), (x, y));
        let kedua = galeri(&mut hp.os).buka.clone().expect("foto terbuka");
        hp.geser((200, 400), (600, 400));
        let pertama = galeri(&mut hp.os).buka.clone().unwrap();
        assert!(pertama < kedua, "geser ke kanan = foto sebelumnya");
        hp.ketuk(Aksi::Photos(A::Suka));
        assert!(logika::suka(&hp.os.prefs.kv, &pertama));
        hp.ketuk(Aksi::Photos(A::Hapus));
        assert!(!pertama.exists() && galeri(&mut hp.os).pada(2).len() == 1);
        hp.os.dispatch(crate::mini::state::MiniAction::Undo);
        assert!(pertama.exists() && galeri(&mut hp.os).pada(2).len() == 2);
        hp.diam();
        let (x, y) = hp.os.debug_kadar(Aksi::Photos(A::Foto(0))).unwrap();
        hp.geser((x, y), (x, y));
        hp.ketuk(Aksi::Photos(A::Edit));
        assert!(hp.os.di_atas("potong"));
    }
}
