use super::{Aksi, Jembatan};
use crate::apps::layar::{lock, LockData};
use crate::canvas::Backbuffer;
use crate::mini::state::Alarm;
use crate::mini::system::now_local;
use crate::apps::riwayat::{self, Jenis};
use crate::mini::MiniOs;

pub(super) struct L;

/// Alarm aktif yang paling dekat sesudah `sekarang` (menit sejak tengah malam).
fn alarm_berikut(alarm: &[Option<Alarm>; 4], sekarang: u32) -> Option<Alarm> {
    alarm.iter().flatten().filter(|a| a.on).copied().min_by_key(|a| (u32::from(a.hour) * 60 + u32::from(a.minute) + 1439 - sekarang) % 1440)
}

/// (siapa, jam) panggilan terakhir bila tidak terjawab.
fn tak_terjawab(os: &MiniOs) -> Option<(String, String)> {
    let p = riwayat::baca(os.prefs.kv.get("phone.riwayat")).into_iter().next().filter(|p| p.jenis == Jenis::TakTerjawab)?;
    if os.opsi("notif_kunci", 1) == 0 {
        return None;
    }
    let menit = (p.waktu as i64 + i64::from(os.prefs.tz_hours) * 3600).rem_euclid(86_400) / 60;
    let siapa = os.nama_nomor(&p.nomor).unwrap_or(p.nomor);
    Some((siapa, format!("Missed call, {:02}:{:02}", menit / 60, menit % 60)))
}

fn data(os: &MiniOs) -> LockData {
    let tak = tak_terjawab(os);
    let now = now_local(os.prefs.tz_hours, os.prefs.clock_24h);
    let (jam, menit) = now.time.split_once(':').unwrap_or((&now.time, ""));
    let sekarang = (os.local_secs().rem_euclid(86_400) / 60) as u32;
    let bat = os.hw.battery.as_ref();
    LockData {
        isi: bat.map_or(0.0, |b| f32::from(b.capacity_pct) / 100.0),
        tanggal: now.date.clone(),
        acara: alarm_berikut(&os.prefs.alarms, sekarang).map_or_else(String::new, |a| format!("Alarm at {:02}:{:02}", a.hour, a.minute)),
        jam: jam.into(),
        // jam 12 memberi "05 PM": cukup angkanya
        menit: menit.split(' ').next().unwrap_or("").into(),
        baterai: bat.map_or_else(|| "Battery unknown".into(), |b| format!("{}% battery", b.capacity_pct)),
        daya: bat.map_or("", |b| if b.charging { "Charging" } else { "On battery" }).into(),
        ada_tak: tak.is_some(),
        tak: tak.as_ref().map_or(String::new(), |t| t.0.clone()),
        tak_jam: tak.map_or(String::new(), |t| t.1),
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.locked
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        #[cfg(test)]
        if let Some(t) = os.simpanan::<uji::Tetap>().0.take() {
            os.pasang(bb, lock(&t), (0.0, 1.0), Aksi::Lock);
            os.simpanan::<uji::Tetap>().0 = Some(t);
            return;
        }
        let d = data(os);
        os.pasang(bb, lock(&d), (0.0, 1.0), Aksi::Lock);
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        // mockup memakai waktu dan baterai tetap
        let b: Vec<&str> = keadaan.split('|').collect();
        os.locked = true;
        os.simpanan::<uji::Tetap>().0 = Some(LockData {
            isi: b[0].parse::<f32>().unwrap() / 100.0,
            tanggal: b[1].into(),
            acara: b[2].into(),
            jam: b[3].into(),
            menit: b[4].into(),
            baterai: b[5].into(),
            daya: b[6].into(),
            ada_tak: true,
            tak: "Ayu Lestari".into(),
            tak_jam: "Missed call, 16:40".into(),
        });
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[derive(Default)]
    pub(super) struct Tetap(pub Option<LockData>);

    #[test]
    fn alarm_terdekat_dan_layar_kunci_dibuka_geser() {
        let a = |hour, on| Some(Alarm { hour, minute: 0, on });
        let semua = [a(6, true), a(22, true), a(13, false), None];
        assert_eq!(alarm_berikut(&semua, 12 * 60).map(|a| a.hour), Some(22));
        assert_eq!(alarm_berikut(&semua, 23 * 60).map(|a| a.hour), Some(6));
        let mut hp = Hp::baru("lock");
        hp.os.lock_now();
        hp.diam();
        assert!(hp.os.locked && hp.os.screen_off);
        hp.geser((360, 640), (360, 640));
        assert!(hp.os.screen_off);
        hp.geser((360, 640), (360, 640));
        assert!(!hp.os.screen_off);
        hp.diam();
        hp.geser((360, 1000), (360, 500));
        assert!(!hp.os.locked);
        hp.os.prefs.contacts = vec![("Ayu Lestari".into(), "555 0142".into())];
        hp.os.prefs.tz_hours = 7;
        let mut r = vec![riwayat::Panggilan { nomor: "5550142".into(), jenis: Jenis::TakTerjawab, menit: 0, waktu: 9 * 3600 + 40 * 60 }];
        hp.os.prefs.kv.insert("phone.riwayat".into(), riwayat::tulis(&r));
        assert_eq!(tak_terjawab(&hp.os), Some(("Ayu Lestari".into(), "Missed call, 16:40".into())));
        r[0].jenis = Jenis::Masuk;
        hp.os.prefs.kv.insert("phone.riwayat".into(), riwayat::tulis(&r));
        assert_eq!(tak_terjawab(&hp.os), None);
    }
}
