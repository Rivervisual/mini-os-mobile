//! Pilih yang dicadangkan ke microSD. Penyalinnya belum ada: `maju` hanya diisi uji.
use mini_ui_kit::MiniIcon;

use super::{Aksi, Jembatan};
use crate::apps::layar::{cadangan, CadanganAksi as A, CadanganData, CadanganIsi};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId, SettingsPage};
use crate::mini::MiniOs;

struct Bagian {
    nama: &'static str,
    ikon: MiniIcon,
    /// `None` = belum diukur.
    mb: Option<u32>,
    ikut: bool,
}

#[derive(Default)]
struct Cadangan {
    isi: Vec<Bagian>,
    maju: Option<f32>,
    kartu: String,
}

fn ukuran(mb: u32) -> String {
    if mb >= 1000 { format!("{:.1} GB", mb as f32 / 1000.0) } else { format!("{mb} MB") }
}

fn mb(jalur: &std::path::Path) -> u32 {
    let berkas = |p: &std::path::Path| std::fs::metadata(p).map_or(0, |m| m.len());
    let jumlah = match std::fs::read_dir(jalur) {
        Ok(isi) => isi.filter_map(Result::ok).map(|b| berkas(&b.path())).sum(),
        Err(_) => berkas(jalur),
    };
    jumlah.div_ceil(1_000_000) as u32
}

impl MiniOs {
    pub(in crate::mini) fn ukur_cadangan(&mut self) {
        let (foto, conf, catatan) = (mb(&self.photo_dir()), mb(&self.conf_path), (self.prefs.kv.get(crate::apps::notes::KUNCI).map_or(0, String::len) as u32).div_ceil(1_000_000));
        *self.simpanan::<Cadangan>() = Cadangan {
            isi: vec![
                Bagian { nama: "Photos", ikon: MiniIcon::Photos, mb: Some(foto), ikut: true },
                Bagian { nama: "Notes", ikon: MiniIcon::Notes, mb: Some(catatan), ikut: true },
                Bagian { nama: "Settings", ikon: MiniIcon::Settings, mb: Some(conf), ikut: true },
                Bagian { nama: "Android apps", ikon: MiniIcon::Android, mb: None, ikut: false },
            ],
            maju: None,
            kartu: "Needs a microSD card.".into(),
        };
    }
}

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::Backup
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let c = os.simpanan::<Cadangan>();
        let jumlah: u32 = c.isi.iter().filter(|b| b.ikut).filter_map(|b| b.mb).sum();
        let besar = ukuran(jumlah);
        let (angka, satuan) = besar.split_once(' ').unwrap_or_default();
        let maju = c.maju.unwrap_or(0.0);
        let selesai = maju >= 1.0;
        let data = CadanganData {
            jalan: c.maju.is_some(),
            pilih: c.maju.is_none(),
            maju,
            persen: format!("{}", (maju * 100.0) as u32),
            status: if selesai { format!("{besar} saved") } else { "Copying, keep the card in".into() },
            ikon: if selesai { MiniIcon::Check } else { MiniIcon::Close },
            tombol: if selesai { "Done" } else { "Cancel" }.into(),
            jumlah: angka.into(),
            satuan: satuan.into(),
            kartu: c.kartu.clone(),
            isi: c
                .isi
                .iter()
                .enumerate()
                .map(|(i, b)| CadanganIsi {
                    i: i as f32,
                    ikut: b.ikut,
                    isi: (b.mb.unwrap_or(0) as f32 / 2100.0).clamp(0.08, 1.0),
                    ikon: b.ikon,
                    nama: b.nama.into(),
                    ukuran: b.mb.map_or("Not measured".into(), ukuran),
                })
                .collect(),
        };
        os.pasang(bb, cadangan(&data), (0.0, 1.0), Aksi::Cadangan);
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Cadangan(a) = aksi else { return };
        match a {
            A::Kembali => os.dispatch(MiniAction::NavBack),
            A::Mulai => os.belum("Backup"),
            A::Selesai => os.simpanan::<Cadangan>().maju = None,
            A::Ikut(i) => {
                if let Some(b) = os.simpanan::<Cadangan>().isi.get_mut(i as usize) {
                    b.ikut = !b.ikut;
                }
            }
        }
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.potret_halaman("backup");
        os.ukur_cadangan();
        let c = os.simpanan::<Cadangan>();
        for (b, mb) in c.isi.iter_mut().zip([520, 2, 1, 2100]) {
            b.mb = Some(mb);
        }
        c.kartu = "microSD card, 11.4 GB free. Last backup 6 days ago.".into();
        c.maju = (keadaan == "jalan").then_some(1.0);
    }
}
