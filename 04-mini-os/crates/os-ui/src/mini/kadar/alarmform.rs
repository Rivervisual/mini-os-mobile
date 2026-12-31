use super::{Aksi, Jembatan};
#[cfg(test)]
use crate::apps::alarm::Form;
use crate::apps::alarm::{Lintasan, Opsi, MAKS_NAMA};
use crate::apps::layar::{alarmform, AlarmformAksi as A};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAppId;
use crate::mini::system::epoch_secs;
use crate::mini::MiniOs;
use mini_view::SKALA;

pub(super) struct L;

fn lintasan(aksi: Option<Aksi>) -> Option<Lintasan> {
    match aksi? {
        Aksi::Alarmform(A::Jam) => Some(Lintasan::Jam),
        Aksi::Alarmform(A::Menit) => Some(Lintasan::Menit),
        Aksi::Alarmform(A::Suara) => Some(Lintasan::Suara),
        _ => None,
    }
}

impl MiniOs {
    pub(in crate::mini) fn opsi_alarm(&self, slot: usize) -> Opsi {
        Opsi::baca(self.prefs.kv.get(&format!("alarm.{slot}")))
    }

    /// Hari ini, 0 = Senin.
    pub(in crate::mini) fn hari_ini(&self) -> u32 {
        (self.local_secs().div_euclid(86_400) + 3).rem_euclid(7) as u32
    }

    /// Kapan alarm berikutnya berbunyi, dalam kata.
    pub(in crate::mini) fn alarm_berikut(&self) -> Option<String> {
        let kini = self.local_secs().rem_euclid(86_400) / 60;
        let hari = self.hari_ini();
        let nama = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
        let bunyi = |d: u32| {
            self.prefs.alarms.iter().enumerate().any(|(i, a)| {
                a.is_some_and(|a| a.on && (d > 0 || i64::from(a.hour) * 60 + i64::from(a.minute) > kini)) && self.opsi_alarm(i).pada((hari + d) % 7)
            })
        };
        (0..=7).find(|&d| bunyi(d)).map(|d| match d {
            0 => "today".into(),
            1 => "tomorrow".into(),
            _ => format!("on {}", nama[((hari + d) % 7) as usize]),
        })
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Clock) && os.app_pivot == 2 && os.alarm_form.is_some()
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let ketik = os.teks_ketik();
        let tinggi = os.height as f32 / SKALA;
        let Some(f) = &mut os.alarm_form else { return };
        if let Some((a, b)) = &ketik {
            f.opsi.nama = format!("{a}{b}");
        }
        let data = f.data(ketik, tinggi);
        os.pasang(bb, alarmform(&data), (0.0, 1.0), Aksi::Alarmform);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.alarm_form.as_ref().is_some_and(|f| f.tahan.is_some())
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        let Some(f) = &mut os.alarm_form else { return };
        if let Some(l) = lintasan(aksi) {
            f.pegang(l);
        }
        if aksi == Some(Aksi::Alarmform(A::Hapus)) {
            f.tahan = Some(std::time::Instant::now());
        }
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, dx: i32, dy: i32) -> bool {
        // tarikan tegak menggulir halamannya
        let (Some(l), Some(f), true) = (lintasan(aksi), &mut os.alarm_form, dx.abs() >= dy.abs()) else { return false };
        f.tarik(l, dx as f32 / SKALA);
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        if let Some(f) = &mut os.alarm_form {
            f.tahan = None;
        }
        false
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let (Aksi::Alarmform(a), Some(f)) = (aksi, &mut os.alarm_form) else { return };
        match a {
            A::Nama => {
                let isi = f.opsi.nama.clone();
                os.mulai_ketik(isi, MAKS_NAMA, |os| os.close_keyboard());
            }
            A::Kerja => f.hari_kerja(),
            A::Getar => f.opsi.getar ^= true,
            A::Nada(i) => f.opsi.nada = i as u8,
            A::Hari(i) => f.kotak(i),
            A::Simpan => {
                let Some(f) = os.alarm_form.take() else { return };
                if let Some(s) = f.simpan(&mut os.prefs.alarms) {
                    os.prefs.kv.insert(format!("alarm.{s}"), f.opsi.tulis());
                    os.show_toast("Alarm saved");
                }
                os.system.last_rung = epoch_secs() / 60;
            }
            A::Tutup => {
                os.close_keyboard();
                os.alarm_form = None;
            }
            A::Jam | A::Menit | A::Suara | A::Hapus => {}
        }
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        let Some(f) = os.alarm_form.as_ref().filter(|f| f.penuh()) else { return false };
        if let Some(s) = f.slot {
            os.prefs.alarms[s] = None;
            os.prefs.kv.remove(&format!("alarm.{s}"));
        }
        os.alarm_form = None;
        os.kadar_tekan = None;
        os.show_toast("Alarm deleted");
        true
    }
    fn di_dalam(&self, _os: &MiniOs) -> bool {
        true
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        if os.kb_field.is_some() {
            os.close_keyboard();
            return true;
        }
        os.alarm_form.take().is_some()
    }
    fn tutup(&self, os: &mut MiniOs) {
        os.alarm_form = None;
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        let a = crate::mini::state::Alarm { hour: 5, minute: 30, on: true };
        os.dispatch(crate::mini::state::MiniAction::OpenApp(MiniAppId::Clock));
        os.app_pivot = 2;
        os.prefs.alarms = [Some(a), None, None, None];
        let opsi = Opsi { hari: 0b011_1111, nama: "Alarm".into(), ..Default::default() };
        os.alarm_form = Some(Form::ubah(0, a, opsi));
    }
}
