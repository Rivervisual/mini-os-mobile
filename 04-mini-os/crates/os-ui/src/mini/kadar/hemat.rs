//! Ruang RAM yang dijaga kosong. Angkanya disimpan di kv `opsi.lega`; belum ada yang menutup app sendiri.
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

use super::{Aksi, Jembatan};
use crate::apps::layar::{hemat, HematAksi as A, HematApp, HematData};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId, SettingsPage};
use crate::mini::MiniOs;

const MAKS: f32 = 1024.0;

#[derive(Default)]
struct Keadaan {
    pegang: Option<u32>,
    /// (ikon, nama, MB) app yang memakai RAM, terlama tidak dibuka dulu.
    app: Vec<(MiniIcon, String, u32)>,
}

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::Saver
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let mb = os.opsi("lega", 512);
        let bebas = os.stats.mem_total_mb.saturating_sub(os.stats.mem_used_mb) as u32;
        let mut nanti = bebas;
        let mut app = Vec::new();
        for (ikon, nama, pakai) in &os.simpanan::<Keadaan>().app {
            if nanti < mb && app.len() < 2 {
                nanti += pakai;
                app.push(HematApp { ikon: *ikon, nama: nama.clone(), sub: format!("{pakai} MB"), isi: (*pakai as f32 / MAKS).min(1.0) });
            }
        }
        let data = HematData {
            isi: (mb as f32 / MAKS).min(1.0),
            mb: mb.to_string(),
            kini: format!("{bebas} MB free right now"),
            ada: !app.is_empty(),
            kosong: app.is_empty(),
            app,
        };
        os.pasang(bb, hemat(&data), (0.0, 1.0), Aksi::Hemat);
    }

    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        let awal = os.opsi("lega", 512);
        os.simpanan::<Keadaan>().pegang = (aksi == Some(Aksi::Hemat(A::Geser))).then_some(awal);
    }

    fn geser(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32, _dx: i32, dy: i32) -> bool {
        let Some(awal) = os.simpanan::<Keadaan>().pegang else { return false };
        let mb = ((awal as f32 - dy as f32 / SKALA * 3.0) / 32.0).round() * 32.0;
        os.dispatch(MiniAction::Opsi("lega", mb.clamp(128.0, MAKS) as u32));
        true
    }

    fn lepas(&self, os: &mut MiniOs) -> bool {
        os.simpanan::<Keadaan>().pegang.take().is_some()
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Hemat(A::Kembali) => os.dispatch(MiniAction::NavBack),
            Aksi::Hemat(A::Bebaskan) => os.belum("Freeing memory"),
            _ => {}
        }
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.potret_halaman("saver");
        os.stats.mem_total_mb = 2048;
        os.stats.mem_used_mb = 2048 - 622;
        os.simpanan::<Keadaan>().app = vec![(MiniIcon::Store, "Aurora Store".into(), 214), (MiniIcon::Globe, "Brave".into(), 618)];
    }
}
