//! Pembaruan OS. Belum ada server: OS hanya menampilkan versinya sendiri.
use mini_ui_kit::MiniIcon;

use super::{Aksi, Jembatan};
use crate::apps::layar::{pembaruan, PembaruanAksi as A, PembaruanBaru, PembaruanData, PembaruanSimpan};
use crate::canvas::Backbuffer;
use crate::mini::settings::versi;
use crate::mini::state::{MiniAction, MiniAppId, SettingsPage};
use crate::mini::MiniOs;

/// Versi yang lebih baru di server.
struct Baru {
    versi: &'static str,
    catatan: &'static str,
    /// Bagian yang sudah terunduh.
    unduh: f32,
}

#[derive(Default)]
struct Pembaruan {
    baru: Option<Baru>,
    /// (nama, keterangan, versi lama?)
    simpan: Vec<(String, String, bool)>,
}

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::Update
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let p = os.simpanan::<Pembaruan>();
        let mut simpan = p.simpan.clone();
        if simpan.is_empty() {
            simpan.push((format!("{}, in use", versi()), "Running now".into(), false));
        }
        let (ikon, tombol) = match &p.baru {
            Some(b) if b.unduh >= 1.0 => (MiniIcon::Restart, "Restart and install"),
            Some(b) if b.unduh > 0.0 => (MiniIcon::Download, "Downloading"),
            Some(_) => (MiniIcon::Download, "Download"),
            None => (MiniIcon::Refresh, "Check for updates"),
        };
        let baru = p.baru.iter().map(|b| {
            let (nama, ket, isi, penuh) = match b.unduh {
                u if u >= 1.0 => ("Downloaded and checked".into(), "Installs on the next restart", 1.0, true),
                u if u > 0.0 => (format!("Downloading, {}%", (u * 100.0) as u32), "Wi-Fi only", u, true),
                _ => ("Ready to download".into(), "Wi-Fi only", 1.0, false),
            };
            PembaruanBaru { nama, ket: ket.into(), isi, penuh }
        });
        let data = PembaruanData {
            sub: if p.baru.is_some() { "A newer version is ready" } else { "This phone runs" }.into(),
            versi: p.baru.as_ref().map_or(versi().to_string(), |b| b.versi.into()),
            catatan: p.baru.as_ref().map_or("No newer version found.", |b| b.catatan).into(),
            baru: baru.collect(),
            simpan: simpan.into_iter().enumerate().map(|(i, (nama, ket, lama))| PembaruanSimpan { i: i as f32, nama, ket, lama, isi: 1.0 }).collect(),
            ikon,
            tombol: tombol.into(),
        };
        os.pasang(bb, pembaruan(&data), (0.0, 1.0), Aksi::Pembaruan);
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Pembaruan(a) = aksi else { return };
        match a {
            A::Kembali => os.dispatch(MiniAction::NavBack),
            A::Unduh => os.belum("System updates"),
            A::Mundur => os.belum("Going back a version"),
            A::Versi(i) => {
                if i > 0 {
                    os.belum("Going back a version");
                }
            }
        }
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.potret_halaman("update");
        *os.simpanan::<Pembaruan>() = Pembaruan {
            baru: Some(Baru { versi: "0.4", catatan: "Kadar screens\nSmoother app switching\n184 MB", unduh: 0.0 }),
            simpan: vec![("0.3, in use".into(), "Installed 12 days ago".into(), false), ("0.2, previous".into(), "Tap to go back to it".into(), true)],
        };
    }
}
