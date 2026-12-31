use super::{Aksi, Jembatan};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;
use crate::apps::layar::{calculator, CalculatorAksi as A};

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Calculator)
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        os.pasang(bb, calculator(&os.calc.data()), (0.0, 1.0), Aksi::Calculator);
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Calculator(A::Tombol(i)) => os.calc.tombol(i),
            Aksi::Calculator(A::Pakai(i)) => os.calc.pakai(i),
            _ => {}
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.dispatch(crate::mini::state::MiniAction::OpenApp(MiniAppId::Calculator));
        keadaan.chars().for_each(|c| os.calc.ketik(c));
    }
}
