//! Waktu layar per app dan batasnya. Waktunya sungguhan (`catat_pakai`); batas baru disimpan, belum menutup app.
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

use super::{Aksi, Jembatan, BATAS_KETUK};
use crate::apps::layar::{batas, BatasAksi as A, BatasApp, BatasData};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId, SettingsPage};
use crate::mini::MiniOs;

const BAWAAN: u32 = 120;

/// Baris yang digeser: (kunci app, batas saat jari turun).
#[derive(Default)]
struct Pegang(Option<(String, u32)>);

pub(in crate::mini) struct Pakai {
    pub kunci: String,
    pub nama: String,
    pub ikon: MiniIcon,
    pub menit: u32,
}

impl MiniOs {
    /// App yang dipakai hari ini, terlama dulu.
    pub(in crate::mini) fn pakai_hari_ini(&self) -> Vec<Pakai> {
        let mut v: Vec<Pakai> = MiniAppId::ALL_SORTED
            .iter()
            .map(|a| (a.title().to_string(), a.title().to_string(), a.icon()))
            .chain(self.android.apps.iter().map(|a| (a.package.clone(), a.name.clone(), crate::mini::apps::ikon_android(&a.package))))
            .map(|(kunci, nama, ikon)| Pakai { menit: self.menit_pakai(&kunci), kunci, nama, ikon })
            .filter(|p| p.menit > 0)
            .collect();
        v.sort_by(|a, b| b.menit.cmp(&a.menit));
        v
    }

    fn batas_app(&self, kunci: &str) -> u32 {
        self.prefs.kv.get(&format!("batas.{kunci}")).and_then(|v| v.parse().ok()).unwrap_or(BAWAAN)
    }
}

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::Limits
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let semua = os.pakai_hari_ini();
        let jumlah: u32 = semua.iter().map(|p| p.menit).sum();
        // yang muat di antara judul dan dek
        let muat = ((os.height as f32 / SKALA - 152.0 - 98.0) / 68.0) as usize;
        let app: Vec<BatasApp> = semua
            .into_iter()
            .take(muat)
            .enumerate()
            .map(|(i, p)| {
                let batas = os.batas_app(&p.kunci);
                let lewat = p.menit >= batas;
                BatasApp {
                    i: i as f32,
                    isi: (p.menit as f32 / batas as f32).min(1.0),
                    lewat,
                    ikon: p.ikon,
                    nama: p.nama,
                    pakai: format!("{} of {batas} min", p.menit),
                    sisa: if lewat { "Tracked only".into() } else { format!("{} min left", batas - p.menit) },
                }
            })
            .collect();
        let data = BatasData { jam: (jumlah / 60).to_string(), menit: (jumlah % 60).to_string(), kosong: app.is_empty(), app };
        os.pasang(bb, batas(&data), (0.0, 1.0), Aksi::Batas);
    }

    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        let pegang = match aksi {
            Some(Aksi::Batas(A::Geser(i))) => os.pakai_hari_ini().into_iter().nth(i as usize).map(|p| (p.kunci.clone(), os.batas_app(&p.kunci))),
            _ => None,
        };
        os.simpanan::<Pegang>().0 = pegang;
    }

    fn geser(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32, dx: i32, _dy: i32) -> bool {
        let Some((kunci, awal)) = os.simpanan::<Pegang>().0.clone() else { return false };
        if dx.abs() > BATAS_KETUK {
            let menit = (awal as f32 + dx as f32 / SKALA / 340.0 * 180.0) / 5.0;
            os.prefs.kv.insert(format!("batas.{kunci}"), ((menit.round() * 5.0) as i32).clamp(15, 180).to_string());
        }
        true
    }

    fn lepas(&self, os: &mut MiniOs) -> bool {
        os.simpanan::<Pegang>().0.take().is_some()
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        if aksi == Aksi::Batas(A::Kembali) {
            os.dispatch(MiniAction::NavBack);
        }
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.potret_halaman("limits");
        for (kunci, menit, batas) in [("com.brave.browser", 52, 60), ("Phone", 41, 120), ("Music", 38, 90), ("Photos", 23, 45), ("Notes", 16, 60)] {
            os.catat_contoh(kunci, menit);
            os.prefs.kv.insert(format!("batas.{kunci}"), batas.to_string());
        }
    }
}
