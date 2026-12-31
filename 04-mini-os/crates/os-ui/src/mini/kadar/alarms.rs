use super::{Aksi, Jembatan};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;
use super::BATAS_KETUK;
use crate::apps::alarm::{self, Form};
use crate::apps::layar::{alarms, AlarmsAksi as A};
use crate::mini::state::MiniAction;
use crate::mini::system::epoch_secs;
use mini_view::SKALA;

/// Tahan selama ini untuk mengubah alarm.
const TAHAN_UBAH: std::time::Duration = std::time::Duration::from_millis(520);

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Clock) && os.app_pivot == 2 && os.alarm_form.is_none()
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let sekarang = (os.local_secs().rem_euclid(86_400) / 60) as u32;
        os.pasang(bb, alarms(&alarm::data_daftar(&os.prefs.alarms, &std::array::from_fn(|i| os.opsi_alarm(i).nama), sekarang)), (0.0, 1.0), Aksi::Alarms);
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        os.alarm_geser = None;
        if let Some(Aksi::Alarms(A::Baris(i))) = aksi {
            let slot = alarm::terisi(&os.prefs.alarms).nth(i as usize);
            os.alarm_geser = slot.and_then(|s| os.prefs.alarms[s].map(|a| (s, u32::from(a.hour) * 60 + u32::from(a.minute), false)));
        }
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, dx: i32, _dy: i32) -> bool {
        if !matches!(aksi, Some(Aksi::Alarms(A::Baris(_)))) {
            return false;
        }
        if let Some((slot, awal, geser)) = &mut os.alarm_geser {
            *geser |= dx.abs() > BATAS_KETUK;
            if *geser {
                if let Some(a) = &mut os.prefs.alarms[*slot] {
                    alarm::geser(a, *awal, dx as f32 / SKALA);
                    os.system.last_rung = epoch_secs() / 60;
                }
            }
        }
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        os.alarm_geser.take().is_some_and(|g| g.2)
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Alarms(A::Baris(i)) => {
                let slot = alarm::terisi(&os.prefs.alarms).nth(i as usize);
                if let Some(a) = slot.and_then(|s| os.prefs.alarms[s].as_mut()) {
                    a.on = !a.on;
                    // yang baru dinyalakan tidak berbunyi untuk menit yang sedang berjalan
                    os.system.last_rung = epoch_secs() / 60;
                }
            }
            Aksi::Alarms(A::Tambah) => os.alarm_form = Some(Form::baru()),
            Aksi::Alarms(A::Tab(i)) => os.dispatch(MiniAction::SetPivot(i as usize)),
            _ => {}
        }
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        let Some((slot, _, false)) = os.alarm_geser else { return false };
        if os.pressed_at.elapsed() < TAHAN_UBAH || os.kadar_tekan.is_none() {
            return false;
        }
        let opsi = os.opsi_alarm(slot);
        os.alarm_form = os.prefs.alarms[slot].map(|a| Form::ubah(slot, a, opsi));
        os.alarm_geser = None;
        os.kadar_tekan = None;
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        let a = |hour, minute, on| Some(crate::mini::state::Alarm { hour, minute, on });
        os.dispatch(MiniAction::OpenApp(MiniAppId::Clock));
        os.app_pivot = 2;
        os.prefs.alarms = [a(5, 30, true), a(21, 30, false), None, None];
    }
}
