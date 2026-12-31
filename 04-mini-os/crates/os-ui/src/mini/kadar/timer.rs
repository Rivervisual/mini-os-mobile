use super::{Aksi, Jembatan};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;
use crate::apps::layar::{timer, TimerAksi as A};
use crate::mini::state::MiniAction;

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Clock) && os.app_pivot == 0 && os.timer.selesai.is_none()
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let geser = os.timer.geser();
        os.pasang(bb, timer(&os.timer.data()), geser, Aksi::Timer);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.timer.bergerak()
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        if aksi.is_none() {
            os.timer.pegang();
        }
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, _dx: i32, dy: i32) -> bool {
        if aksi.is_some() {
            return false;
        }
        os.timer.tarik(dy as f32 * super::TINGGI_DESAIN / os.height as f32);
        os.prefs.timer_secs = os.timer.lama;
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        os.timer.lepas();
        false
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Timer(a) = aksi else { return };
        match a {
            A::Jalan => os.timer.jalan_berhenti(),
            A::Tambah => os.timer.tambah_menit(),
            A::Ulang => os.timer.ulang(),
            A::Pra(menit) => os.timer.pilih(menit),
            A::Tab(i) => os.dispatch(MiniAction::SetPivot(i as usize)),
        }
        os.prefs.timer_secs = os.timer.lama;
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        let (sisa, lama) = keadaan.split_once(':').unwrap();
        os.dispatch(MiniAction::OpenApp(MiniAppId::Clock));
        os.timer = crate::apps::timer::Timer::contoh(sisa.parse().unwrap(), lama.parse().unwrap());
    }
}
