//! Compass. Belum ada sensor, jadi pitanya diputar jari.
use super::{Aksi, Jembatan};
use crate::apps::kompas::data;
use crate::apps::layar::kompas;
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;
use mini_view::SKALA;

pub(super) struct L;

#[derive(Default)]
struct Hadap {
    kini: f32,
    awal: f32,
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Compass)
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let hadap = os.simpanan::<Hadap>().kini;
        os.pasang(bb, kompas(&data(hadap, os.width as f32 / SKALA)), (0.0, 1.0), Aksi::Kompas);
    }
    fn turun(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32) {
        let h = os.simpanan::<Hadap>();
        h.awal = h.kini;
    }
    fn geser(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32, dx: i32, _dy: i32) -> bool {
        let h = os.simpanan::<Hadap>();
        h.kini = (h.awal - dx as f32 / SKALA / 3.0).rem_euclid(360.0);
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.dispatch(crate::mini::state::MiniAction::OpenApp(MiniAppId::Compass));
        os.simpanan::<Hadap>().kini = 294.0;
    }
}
