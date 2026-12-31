//! Setup pertama: jam, warna, Wi-Fi, PIN, lalu ringkasan. Bilah di atas = kemajuan.
use mini_ui_kit::{MiniIcon, ThemeMode};

use super::{Aksi, Jembatan};
use crate::apps::layar::{setup, SetupAksi as A, SetupData, SetupFormat, SetupJaringan, SetupRuas, SetupTitik, SetupTuts};
use crate::apps::settings::baris_warna;
use crate::canvas::Backbuffer;
use crate::mini::pin::PinHash;
use crate::mini::state::MiniAction;
use crate::mini::MiniOs;
use mini_view::SKALA;

pub(super) struct L;

const JUDUL: [(&str, &str); 5] = [
    ("Hello", "Set the clock"),
    ("Your colour", "It only ever means an amount"),
    ("Wi-Fi", "You can skip this"),
    ("Lock it", "Six digits, or skip"),
    ("Ready", ""),
];

#[derive(Default, Clone)]
struct Setup {
    langkah: usize,
    pin: String,
    /// Zona waktu saat jari turun.
    zona_awal: i32,
}

fn utc(tz: i32) -> String {
    format!("UTC{}{}", if tz < 0 { '−' } else { '+' }, tz.abs())
}

impl MiniOs {
    pub(in crate::mini) fn mulai_setup(&mut self) {
        *self.simpanan() = Setup::default();
        self.buka_layar("setup");
    }

    fn setup_langkah(&mut self, maju: bool) {
        let s = self.simpanan::<Setup>();
        if !maju {
            s.langkah = s.langkah.saturating_sub(1);
            return;
        }
        if s.langkah == 3 && s.pin.len() < 6 {
            s.pin.clear();
        }
        s.langkah += 1;
        match s.langkah {
            2 => self.dispatch(MiniAction::WifiScan),
            5 => {
                let pin = std::mem::take(&mut self.simpanan::<Setup>().pin);
                if pin.len() == 6 {
                    self.prefs.lock_pin = Some(PinHash::new(&pin));
                }
                self.prefs.setup_done = true;
                self.locked = false;
                self.tutup_layar("setup");
                self.dispatch(MiniAction::GoHome);
            }
            _ => {}
        }
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.di_atas("setup")
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let s = os.simpanan::<Setup>().clone();
        let n = s.langkah.min(4);
        let tz = os.prefs.tz_hours;
        let aksen = os.aksen_ke();
        let [(x0, w0), (x1, w1), (x2, w2), (x3, w3), (x4, w4)] = baris_warna(aksen);
        let gelap = os.prefs.ui.theme == ThemeMode::Dark;
        let sambung = os.hw.wifi_connected_ssid.clone();
        let jaringan: Vec<SetupJaringan> = os
            .hw
            .wifi_networks
            .iter()
            .enumerate()
            .take(5)
            .map(|(i, w)| {
                let kini = sambung.as_ref() == Some(&w.ssid);
                let kuat = crate::apps::settings::sinyal(w.signal_dbm);
                SetupJaringan {
                    i: i as f32,
                    lemah: !kini,
                    isi: kuat as f32 / 100.0,
                    ikon: if kini { MiniIcon::Wifi } else { MiniIcon::WifiLock },
                    nama: w.ssid.clone(),
                    nilai: if kini { "Connected".into() } else { format!("{kuat}%") },
                }
            })
            .collect();
        let tuts = |i: usize| SetupTuts { i: i as f32, angka: i != 9 && i != 11, hapus: i == 11, nama: if i == 10 { 0 } else { i + 1 }.to_string() };
        let jam24 = os.prefs.clock_24h;
        let data = SetupData {
            penuh: 1.0,
            siap: n == 4,
            langkah: n < 4,
            ruas: (0..5).map(|i| SetupRuas { t: if i <= n { 100.0 } else { 18.0 } }).collect(),
            judul: JUDUL[n].0.into(),
            sub: JUDUL[n].1.into(),
            r1: format!("{}-hour, {}", if jam24 { 24 } else { 12 }, utc(tz)),
            r2: sambung.unwrap_or_else(|| "No Wi-Fi".into()),
            r3: if s.pin.len() == 6 { "PIN is on" } else { "No PIN" }.into(),
            jam: n == 0,
            format: ["24-hour, 17:24", "12-hour, 5:24 pm"]
                .into_iter()
                .enumerate()
                .map(|(i, l)| {
                    let pilih = jam24 == (i == 0);
                    SetupFormat { i: i as f32, isi: if pilih { 1.0 } else { 0.0 }, nama: l.into(), pilih }
                })
                .collect(),
            zona_isi: ((tz + 12) as f32 / 26.0).clamp(0.0, 1.0),
            zona: utc(tz),
            warna: n == 1,
            c64: 0.64,
            c40: 0.4,
            t100: 100.0,
            t58: 58.0,
            t34: 34.0,
            t80: 80.0,
            x0, w0, x1, w1, x2, w2, x3, w3, x4, w4,
            pilih0: aksen == Some(0),
            pilih1: aksen == Some(1),
            pilih2: aksen == Some(2),
            pilih3: aksen == Some(3),
            pilih4: aksen == Some(4),
            ikon_tema: if gelap { MiniIcon::Moon } else { MiniIcon::Sun },
            tema: if gelap { "Dark" } else { "Light" }.into(),
            wifi: n == 2,
            cari_wifi: jaringan.is_empty(),
            jaringan,
            kunci: n == 3,
            titik: (0..6).map(|i| SetupTitik { t: if i < s.pin.len() { 100.0 } else { 22.0 } }).collect(),
            tuts: (0..12).map(tuts).collect(),
            bisa_mundur: n > 0,
            tombol: if n == 3 && s.pin.len() < 6 { "Skip" } else { "Next" }.into(),
        };
        os.pasang(bb, setup(&data), (0.0, 1.0), Aksi::Setup);
    }
    fn turun(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32) {
        os.simpanan::<Setup>().zona_awal = os.prefs.tz_hours;
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, dx: i32, _dy: i32) -> bool {
        if aksi != Some(Aksi::Setup(A::Zona)) {
            return false;
        }
        let awal = os.simpanan::<Setup>().zona_awal;
        os.prefs.tz_hours = (awal + (dx as f32 / SKALA / 14.0).round() as i32).clamp(-12, 14);
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Setup(a) = aksi else { return };
        match a {
            A::Format(i) => os.prefs.clock_24h = i == 0,
            A::Aksen(i) => os.pilih_aksen(i),
            A::Tema => os.dispatch(MiniAction::ToggleTheme),
            A::Jaringan(i) => os.dispatch(MiniAction::WifiPick(i as usize)),
            A::Tuts(i) => {
                let pin = &mut os.simpanan::<Setup>().pin;
                match i {
                    9 => {}
                    11 => {
                        pin.pop();
                    }
                    _ if pin.len() >= 6 => {}
                    10 => pin.push('0'),
                    _ => pin.push(char::from(b'1' + i as u8)),
                }
            }
            A::Maju => os.setup_langkah(true),
            A::Mundur => os.setup_langkah(false),
            A::Zona => {}
        }
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        os.setup_langkah(false);
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.mulai_setup();
        let n = keadaan.parse().unwrap_or(0);
        os.simpanan::<Setup>().langkah = n;
        os.debug_hardware(|hw| {
            let w = |ssid: &str, p: i32| os_hal::radio::WifiNetwork { ssid: ssid.into(), signal_dbm: (p * 60 + 99) / 100 - 90, secured: true };
            hw.wifi_networks = vec![w("Rumah", 88), w("Rumah 5G", 71), w("Warkop Sebelah", 46), w("IndoTetangga", 33), w("Printer kantor", 14)];
            hw.wifi_connected_ssid = Some("Rumah".into());
        });
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn setup_lima_langkah_sampai_start() {
        let mut hp = Hp::baru("setup");
        hp.os.prefs.setup_done = false;
        hp.os.locked = true;
        hp.os.mulai_setup();
        hp.os.render(&mut hp.bb);
        hp.ketuk(Aksi::Setup(A::Format(1)));
        hp.os.dispatch(MiniAction::GoHome);
        hp.os.render(&mut hp.bb);
        hp.ketuk(Aksi::Setup(A::Maju));
        hp.ketuk(Aksi::Setup(A::Tema));
        hp.ketuk(Aksi::Setup(A::Maju));
        hp.ketuk(Aksi::Setup(A::Maju));
        for i in [0, 1, 2, 3, 4, 5, 6] {
            hp.ketuk(Aksi::Setup(A::Tuts(i)));
        }
        hp.ketuk(Aksi::Setup(A::Maju));
        hp.ketuk(Aksi::Setup(A::Maju));
        let p = &hp.os.prefs;
        assert!(p.setup_done && !p.clock_24h && p.ui.theme == ThemeMode::Light);
        assert!(p.lock_pin.is_some_and(|h| h.matches("123456")));
        assert!(hp.os.kadar_tumpuk.is_empty() && !hp.os.locked);
    }
}
