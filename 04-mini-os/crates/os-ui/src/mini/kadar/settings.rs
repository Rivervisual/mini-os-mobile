use mini_ui_kit::tokens::ThemeMode;

use super::halaman::Nilai;
use super::{Aksi, Jembatan};
use crate::apps::layar::{settings, SettingsAksi as A};
use crate::apps::settings::{self as logika, Keadaan};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId, SettingsPage};
use crate::mini::MiniOs;

pub(super) struct L;

fn keadaan(os: &mut MiniOs) -> Keadaan {
    if os.storage_info.is_empty() {
        os.storage_info = crate::mini::settings::read_storage();
    }
    let tersambung = os.hw.wifi_connected_ssid.clone().filter(|_| os.wifi);
    let wifi = match tersambung {
        Some(s) => {
            let kuat = os.hw.wifi_networks.iter().find(|n| n.ssid == s).map_or(100, |n| logika::sinyal(n.signal_dbm));
            (s, kuat)
        }
        None => (if os.wifi { "Not connected" } else { "Off" }.to_string(), 0),
    };
    Keadaan {
        terang: os.prefs.brightness,
        suara: os.prefs.volume,
        wifi,
        baterai: os.hw.battery.as_ref().map(|b| i32::from(b.capacity_pct)),
        simpan: os.storage_info.first().map(|s| (s.2, crate::mini::settings::bebas(&s.1))),
        memori: (os.stats.mem_used_mb, os.stats.mem_total_mb),
        gelap: os.prefs.ui.theme == ThemeMode::Dark,
        aksen: os.aksen_ke(),
        bt: os.bt,
        pin: os.prefs.lock_pin.is_some(),
        jam24: os.prefs.clock_24h,
        android: os.android.running,
        fokus: os.focus,
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::Root
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let data = logika::data(&keadaan(os));
        os.pasang(bb, settings(&data), (0.0, 1.0), Aksi::Settings);
    }

    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        os.pegang_nilai(match aksi {
            Some(Aksi::Settings(A::Terang)) => Some(Nilai::Terang),
            Some(Aksi::Settings(A::Suara)) => Some(Nilai::Suara),
            _ => None,
        });
    }

    fn geser(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32, dx: i32, dy: i32) -> bool {
        os.geser_nilai(dx, dy)
    }

    fn lepas(&self, os: &mut MiniOs) -> bool {
        os.lepas_nilai()
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Settings(a) = aksi else { return };
        let halaman = match a {
            A::Terang | A::Suara => return,
            A::Tema => return os.dispatch(MiniAction::ToggleTheme),
            A::Aksen(i) => return os.pilih_aksen(i),
            A::Simpan => return os.dispatch(MiniAction::OpenApp(MiniAppId::Files)),
            A::Memori => return os.dispatch(MiniAction::OpenApp(MiniAppId::SystemInfo)),
            A::Waktu => SettingsPage::Limits,
            A::Lega => SettingsPage::Saver,
            A::Papan => SettingsPage::Clip,
            A::Cari => SettingsPage::Find,
            A::Wifi => SettingsPage::Wifi,
            A::Baterai => SettingsPage::Battery,
            A::Tentang => SettingsPage::About,
            A::Tampilan => SettingsPage::Display,
            A::Bunyi => SettingsPage::Sound,
            A::Bt => SettingsPage::Bluetooth,
            A::Kabar => SettingsPage::Notifications,
            A::Kunci => SettingsPage::Security,
            A::Gerak => SettingsPage::Gestures,
            A::Tanggal => SettingsPage::DateTime,
            A::Android => SettingsPage::Android,
            A::Hardware => SettingsPage::Hardware,
        };
        os.dispatch(MiniAction::Settings(halaman));
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.dispatch(MiniAction::OpenApp(MiniAppId::Settings));
        os.prefs.brightness = 70;
        os.prefs.volume = 55;
        os.wifi = true;
        os.debug_hardware(|hw| {
            hw.wifi_connected_ssid = Some("Rumah".into());
            hw.wifi_networks = vec![os_hal::radio::WifiNetwork { ssid: "Rumah".into(), signal_dbm: -37, secured: true }];
            hw.battery = Some(os_hal::power::BatteryStatus { name: "uji".into(), capacity_pct: 64, status: "Discharging".into(), charging: false });
            // lampu latar ada: layar tidak diredupkan lewat perangkat lunak saat dipotret
            hw.backlight = Some(os_hal::power::BacklightInfo { name: "uji".into(), path: Default::default(), current: 70, max: 100 });
        });
        os.storage_info = vec![("/".into(), "11.90 GB of 18.00 GB used".into(), 34)];
        os.stats.mem_used_mb = 1600;
        os.stats.mem_total_mb = 2048;
    }
}

#[cfg(test)]
mod uji {
    use std::thread::sleep;
    use std::time::Duration;

    use super::super::Aksi;
    use crate::apps::layar::SettingsAksi as A;
    use crate::mini::kadar_tests::Hp;
    use crate::mini::state::{MiniAction, MiniAppId, SettingsPage};

    #[test]
    fn settings_dari_sentuhan() {
        let mut hp = Hp::baru("settings");
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Settings));
        hp.diam();
        hp.os.prefs.brightness = 50;
        hp.diam();
        // 168 px layar = 84 px CSS = +50
        let (_, y) = hp.os.debug_kadar(Aksi::Settings(A::Terang)).expect("petak terang");
        hp.geser((100, y), (268, y));
        assert_eq!(hp.os.prefs.brightness, 100);
        let gelap = hp.os.prefs.ui.theme;
        hp.ketuk(Aksi::Settings(A::Tema));
        assert_ne!(hp.os.prefs.ui.theme, gelap);
        hp.ketuk(Aksi::Settings(A::Aksen(2)));
        assert_eq!(hp.os.prefs.ui.accent, mini_ui_kit::tokens::FluentAccent::ALL[2]);
        // tarik ke atas menggulir; baris paling bawah jadi bisa diketuk
        hp.geser((360, 1100), (360, 100));
        hp.geser((360, 1100), (360, 100));
        sleep(Duration::from_millis(50));
        hp.ketuk(Aksi::Settings(A::Tentang));
        assert_eq!(hp.os.settings_page, SettingsPage::About);
    }
}
