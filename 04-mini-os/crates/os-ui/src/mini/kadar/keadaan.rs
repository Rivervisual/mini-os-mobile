//! Contoh keempat keadaan layar: kosong, memuat, gagal, dan terhalang. Di prototype pun hanya ada di galeri.
use std::time::Instant;

use super::{Aksi, Jembatan};
use crate::apps::irama::kedip;
use crate::apps::layar::{keadaan, KeadaanAksi as A, KeadaanData, KeadaanPetak, KeadaanTab};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon as I;

pub(super) struct L;

struct Pilih {
    tab: usize,
    mulai: Instant,
}

impl Default for Pilih {
    fn default() -> Self {
        Pilih { tab: 0, mulai: Instant::now() }
    }
}

/// (judul, ikon, inti, keterangan, ikon tombol, tombol, utama)
const ISI: [(&str, I, &str, &str, I, &str, bool); 4] = [
    ("Photos", I::Photos, "No photos yet", "Pictures you take show up here.", I::Camera, "Open camera", true),
    ("Weather", I::Weather, "Getting the weather", "This takes a few seconds on a slow network.", I::Close, "Cancel", false),
    ("Weather", I::WifiOff, "Weather could not update", "No internet. The numbers on your tile are from 3 hours ago.", I::Refresh, "Try again", true),
    ("Camera", I::CameraOff, "Camera is blocked", "Mini OS cannot see through the camera until you allow it.", I::Camera, "Allow camera", true),
];

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.di_atas("keadaan")
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let p = os.simpanan::<Pilih>();
        let (judul, ikon, inti, ket, ikon2, tombol, utama) = ISI[p.tab];
        let memuat = p.tab == 1;
        let d = KeadaanData {
            judul: judul.into(),
            ada_ikon: !memuat,
            ikon,
            memuat,
            petak: if memuat { kedip(p.mulai.elapsed().as_secs_f32()).into_iter().map(|a| KeadaanPetak { a }).collect() } else { Vec::new() },
            inti: inti.into(),
            ket: ket.into(),
            tab: ["Empty", "Loading", "Failed", "Blocked"].iter().enumerate().map(|(i, t)| KeadaanTab { i: i as f32, t: t.to_string(), pilih: i == p.tab }).collect(),
            utama,
            ikon2,
            tombol: tombol.into(),
        };
        os.pasang(bb, keadaan(&d), (0.0, 1.0), Aksi::Keadaan);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Pilih>().is_some_and(|p| p.tab == 1)
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let tab = match aksi {
            Aksi::Keadaan(A::Tab(i)) => i as usize,
            // seperti prototype: batal dan izin kembali ke contoh pertama, coba lagi memuat ulang
            Aksi::Keadaan(A::Lanjut) => match os.simpanan::<Pilih>().tab {
                0 => return os.dispatch(MiniAction::OpenApp(MiniAppId::Camera)),
                2 => 1,
                _ => 0,
            },
            _ => return,
        };
        *os.simpanan::<Pilih>() = Pilih { tab, mulai: Instant::now() };
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, isi: &str) {
        os.locked = false;
        os.simpanan::<Pilih>().tab = isi.parse().unwrap_or(0);
        os.buka_layar("keadaan");
    }
}
