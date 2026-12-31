//! Alarm berdering: tarik ke atas sampai penuh untuk menghentikan, satu ketukan untuk menunda.
use std::time::{Duration, Instant};

use super::{Aksi, Jembatan};
use crate::apps::irama::Tarik;
use crate::apps::layar::{dering, DeringAksi as A, DeringData, DeringDenyut};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;
use mini_view::SKALA;

pub(super) struct L;

const TUNDA: Duration = Duration::from_secs(9 * 60);

#[derive(Default, Clone)]
pub(in crate::mini) struct Dering {
    jam: String,
    menit: String,
    nama: String,
    berhenti: bool,
    mulai: Option<Instant>,
    tarik: Tarik,
}

impl MiniOs {
    /// Alarm berbunyi sekarang: bangunkan layar dan tutupi semuanya.
    pub(in crate::mini) fn ring(&mut self, time: String, nama: String) {
        if self.screen_off {
            self.wake();
        }
        self.last_input = Instant::now();
        self.modal = None;
        self.system.snooze_until = None;
        let (jam, menit) = time.split_once(':').unwrap_or((&time, ""));
        let nama = if nama.is_empty() { "Alarm".into() } else { nama };
        self.notify(MiniAppId::Clock, &nama, "Alarm is ringing");
        *self.simpanan() = Dering { jam: jam.into(), menit: menit.into(), nama, mulai: Some(Instant::now()), ..Default::default() };
        self.buka_layar("dering");
    }

    /// Alarm sedang bersuara (bukan ditunda atau sudah dihentikan).
    pub(in crate::mini) fn alarm_berbunyi(&self) -> bool {
        self.kadar_tumpuk.contains(&"dering")
            && self.system.snooze_until.is_none()
            && self.kadar_simpanan_baca::<Dering>().is_some_and(|d| !d.berhenti)
    }

    fn hentikan_alarm(&mut self) {
        self.system.snooze_until = None;
        self.simpanan::<Dering>().berhenti = true;
        self.notes.list.retain(|n| n.body != "Alarm is ringing");
        self.notes.heads_up = None;
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.di_atas("dering")
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let d = os.simpanan::<Dering>().clone();
        let bunyi = os.alarm_berbunyi();
        let sisa = os.system.snooze_until.map_or(0.0, |t| t.saturating_duration_since(Instant::now()).as_secs_f32());
        let data = DeringData {
            bunyi,
            tunda: !bunyi && !d.berhenti,
            henti: d.berhenti,
            isi: if bunyi { d.tarik.kadar() } else { 1.0 - sisa / TUNDA.as_secs_f32() },
            nama: d.nama,
            tanggal: os.tanggal_panjang(),
            pukul: format!("{}:{}", d.jam, d.menit),
            jam: d.jam,
            menit: d.menit,
            denyut: (0..28)
                .map(|i| DeringDenyut {
                    t: 56.0 * (0.3 + 0.7 * (i as f32 * 0.55).sin().abs()),
                    d: -(((i * 7) % 11) as f32) / 11.0,
                })
                .collect(),
            ajakan: if d.tarik.penuh() { "Release to stop" } else { "Drag up to stop" }.into(),
            sisa: format!("{:02}:{:02}", sisa.ceil() as u32 / 60, sisa.ceil() as u32 % 60),
            lagi: os.alarm_berikut().map_or("No more alarms".into(), |k| format!("Rings again {k}")),
        };
        os.pasang(bb, dering(&data), (0.0, 1.0), Aksi::Dering);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.alarm_berbunyi() || os.system.snooze_until.is_some()
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, _dx: i32, dy: i32) -> bool {
        if aksi.is_some() || !os.alarm_berbunyi() {
            return false;
        }
        os.simpanan::<Dering>().tarik.tarik(dy as f32 / SKALA);
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        if os.simpanan::<Dering>().tarik.lepas() {
            os.hentikan_alarm();
            return true;
        }
        false
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Dering(A::Tunda) => os.system.snooze_until = Some(Instant::now() + TUNDA),
            Aksi::Dering(A::Henti) => os.hentikan_alarm(),
            Aksi::Dering(A::Ulang) => {
                let d = os.simpanan::<Dering>();
                d.berhenti = false;
                d.mulai = Some(Instant::now());
            }
            _ => {}
        }
    }
    /// Kembali tidak mematikan alarm yang sedang berbunyi.
    fn kembali(&self, os: &mut MiniOs) -> bool {
        os.alarm_berbunyi()
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.ring("05:30".into(), String::new());
        os.notes.heads_up = None;
        match keadaan {
            "tunda" => os.system.snooze_until = Some(Instant::now() + TUNDA),
            "henti" => os.hentikan_alarm(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;
    use crate::mini::state::MiniAction;

    #[test]
    fn alarm_ditarik_ditunda_dan_tahan_gestur_home() {
        let mut hp = Hp::baru("dering");
        hp.os.ring("07:00".into(), String::new());
        hp.os.render(&mut hp.bb);
        hp.os.dispatch(MiniAction::GoHome);
        hp.os.dispatch(MiniAction::NavBack);
        assert!(hp.os.alarm_berbunyi(), "Home dan Kembali tidak mematikan alarm");
        hp.os.render(&mut hp.bb);
        hp.geser((360, 900), (360, 700));
        assert!(hp.os.alarm_berbunyi(), "tarikan pendek tidak menghentikan");
        hp.ketuk(Aksi::Dering(A::Tunda));
        assert!(!hp.os.alarm_berbunyi() && hp.os.system.snooze_until.is_some());
        hp.os.system.snooze_until = Some(Instant::now());
        assert!(hp.os.check_alarms() && hp.os.alarm_berbunyi(), "berbunyi lagi sesudah ditunda");
        hp.os.render(&mut hp.bb);
        hp.geser((360, 1000), (360, 300));
        assert!(!hp.os.alarm_berbunyi() && hp.os.di_atas("dering"), "layar Stopped");
        hp.os.dispatch(MiniAction::NavBack);
        assert!(!hp.os.di_atas("dering"));
    }
}
