//! Kadar volume di sisi layar: muncul dari tombol fisik, bisa ditarik, lalu pergi sendiri.
use std::time::{Duration, Instant};

use super::{Aksi, Jembatan};
use crate::apps::layar::{volume, VolumeAksi as A, VolumeData};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAction;
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;
use os_hal::service::HwCommand;

pub(super) struct L;

/// `MO.hud` dan `MO.hudShow` di mockup.
const GESER: f32 = 0.22;
const TAMPIL: Duration = Duration::from_millis(2220);

#[derive(Default)]
struct Hud(Option<Instant>);

impl MiniOs {
    pub(in crate::mini) fn tampilkan_volume(&mut self) {
        if self.vol_flyout_until.is_none() {
            self.simpanan::<Hud>().0 = Some(Instant::now());
        }
        self.vol_flyout_until = Some(Instant::now() + TAMPIL);
        self.dirty = true;
    }

    /// Batang ditarik: 2 px CSS = 1%.
    pub(in crate::mini) fn tarik_volume(&mut self, awal: i32, dy: i32, lepas: bool) {
        self.prefs.volume = (awal - (dy as f32 / SKALA / 2.0).round() as i32).clamp(0, 100);
        self.tampilkan_volume();
        if lepas {
            self.send_hw(HwCommand::SetVolume(self.prefs.volume as u8));
        }
    }
}

impl Jembatan for L {
    /// Melayang: sentuhannya `Owner::Suara`.
    fn aktif(&self, _os: &MiniOs) -> bool {
        false
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let Some(habis) = os.vol_flyout_until else { return };
        let masuk = os.simpanan::<Hud>().0.map_or(1.0, |t| mini_view::kurva((t.elapsed().as_secs_f32() / GESER).min(1.0)));
        let sisa = (habis.saturating_duration_since(Instant::now()).as_secs_f32() / GESER).min(1.0);
        let keluar = (1.0 - sisa) * (1.0 - sisa);
        let lebar = os.width as f32 / SKALA;
        let data = VolumeData {
            x: (lebar - 72.0 + 80.0 * (1.0 - masuk).max(keluar)) / lebar,
            isi: os.prefs.volume as f32 / 100.0,
            angka: os.prefs.volume.to_string(),
            ikon: if os.prefs.muted { MiniIcon::VolumeOff } else { MiniIcon::Volume },
        };
        os.melayang(bb, volume(&data), (0.0, 1.0), A::Tarik, MiniAction::Diam);
    }
    fn ketuk(&self, _os: &mut MiniOs, _aksi: Aksi) {}
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        super::start::L.potret(os, "");
        os.prefs.volume = 55;
        os.tampilkan_volume();
        os.vol_flyout_until = Some(Instant::now() + Duration::from_secs(60));
    }
}

#[cfg(test)]
mod uji {
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn volume_muncul_dan_ditarik_dalam_batas() {
        let mut hp = Hp::baru("volume");
        hp.os.prefs.volume = 50;
        hp.os.tampilkan_volume();
        assert!(hp.os.vol_flyout_until.is_some());
        hp.os.tarik_volume(50, -80, false);
        assert_eq!(hp.os.prefs.volume, 70);
        hp.os.tarik_volume(50, -900, true);
        assert_eq!(hp.os.prefs.volume, 100);
        hp.os.tarik_volume(50, 900, true);
        assert_eq!(hp.os.prefs.volume, 0);
    }
}
