use super::{Aksi, Jembatan};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;
use crate::apps::layar::{stopwatch, StopwatchAksi as A};
use crate::mini::state::MiniAction;

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Clock) && os.app_pivot == 1
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        os.pasang(bb, stopwatch(&os.stopwatch.data()), (0.0, 1.0), Aksi::Stopwatch);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.stopwatch.berjalan()
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Stopwatch(A::Jalan) => os.stopwatch.jalan_berhenti(),
            Aksi::Stopwatch(A::Putaran) => os.stopwatch.putaran_atau_ulang(),
            Aksi::Stopwatch(A::Tab(i)) => os.dispatch(MiniAction::SetPivot(i as usize)),
            _ => {}
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        let (ms, putaran) = keadaan.split_once(';').unwrap();
        let putaran: Vec<u64> = putaran.split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect();
        os.dispatch(MiniAction::OpenApp(MiniAppId::Clock));
        os.app_pivot = 1;
        os.stopwatch = crate::apps::stopwatch::Stopwatch::contoh(ms.parse().unwrap(), &putaran);
    }
}
