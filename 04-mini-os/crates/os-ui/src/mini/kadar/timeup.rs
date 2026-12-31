use super::{Aksi, Jembatan};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;
use crate::apps::layar::{timeup, TimeupAksi as A};
use mini_view::SKALA;

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Clock) && os.app_pivot == 0 && os.timer.selesai.is_some()
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        os.pasang(bb, timeup(&os.timer.data_habis()), (0.0, 1.0), Aksi::Timeup);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.timer.selesai.is_some()
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, _dx: i32, dy: i32) -> bool {
        if aksi.is_some() {
            return false;
        }
        os.timer.tarik_habis(dy as f32 / SKALA);
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        os.timer.lepas_habis();
        false
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Timeup(A::Tambah) => os.timer.semenit(),
            Aksi::Timeup(A::Ulang) => os.timer.mulai_lagi(),
            _ => {}
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        let (lewat, menit) = keadaan.split_once(':').unwrap();
        os.dispatch(crate::mini::state::MiniAction::OpenApp(MiniAppId::Clock));
        os.timer = crate::apps::timer::Timer::baru(menit.parse::<u32>().unwrap() * 60);
        os.timer.selesai = std::time::Instant::now().checked_sub(std::time::Duration::from_secs(lewat.parse().unwrap()));
    }
}
