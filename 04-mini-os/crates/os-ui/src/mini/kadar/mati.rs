//! Layar hitam terakhir sebelum HP mati atau mulai ulang.
use super::{Aksi, Jembatan};
use crate::apps::layar::{mati, MatiData};
use crate::canvas::Backbuffer;
use crate::mini::MiniOs;
use crate::SystemAction;

pub(super) struct L;

#[derive(Default)]
struct Mati {
    ulang: bool,
}

impl MiniOs {
    /// Simpan semuanya, tampilkan layar hitam, lalu matikan atau mulai ulang.
    pub(in crate::mini) fn matikan(&mut self, ulang: bool) {
        self.save_if_changed();
        self.simpanan::<Mati>().ulang = ulang;
        self.kadar_tumpuk.clear();
        self.buka_layar("mati");
        self.sys_action = if ulang { SystemAction::Reboot } else { SystemAction::Poweroff };
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.di_atas("mati")
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let teks = if os.simpanan::<Mati>().ulang { "Restarting…" } else { "Phone is off" };
        os.pasang(bb, mati(&MatiData { teks: teks.into() }), (0.0, 1.0), Aksi::Mati);
    }
    /// Di komputer perintah mati tidak menghentikan apa-apa, jadi ketukan menyalakan lagi seperti di mockup.
    fn ketuk(&self, os: &mut MiniOs, _aksi: Aksi) {
        os.tutup_layar("mati");
        os.lock_now();
        os.mulai_boot();
    }
    fn kembali(&self, _os: &mut MiniOs) -> bool {
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.buka_layar("mati");
    }
}
