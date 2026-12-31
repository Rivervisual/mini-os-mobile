//! Menyala: kotak mengisi dari bawah selama 2,4 detik, lalu layar kunci.
use std::time::{Duration, Instant};

use super::{Aksi, Jembatan};
use crate::apps::layar::{boot, BootData, BootSel};
use crate::canvas::Backbuffer;
use crate::mini::MiniOs;

pub(super) struct L;

/// `MO.boot` di mockup.
const LAMA: Duration = Duration::from_millis(2400);

#[derive(Default)]
struct Boot(Option<Instant>);

impl MiniOs {
    pub(in crate::mini) fn mulai_boot(&mut self) {
        self.simpanan::<Boot>().0 = Some(Instant::now());
        self.buka_layar("boot");
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.di_atas("boot")
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let sel = (0..16)
            .map(|k| BootSel { d: (3 - k / 4) as f32 * 0.45 + (k % 4) as f32 / 4.0 * 0.45 })
            .collect();
        os.pasang(bb, boot(&BootData { sel }), (0.0, 1.0), Aksi::Boot);
    }
    fn bergerak(&self, _os: &MiniOs) -> bool {
        true
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        let selesai = os.simpanan::<Boot>().0.is_some_and(|t| t.elapsed() >= LAMA);
        if selesai {
            os.tutup_layar("boot");
        }
        selesai
    }
    fn kembali(&self, _os: &mut MiniOs) -> bool {
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.buka_layar("boot");
    }
}
