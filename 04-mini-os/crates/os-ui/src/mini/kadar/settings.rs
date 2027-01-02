use mini_ui_kit::tokens::ThemeMode;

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
        bt: os.bt,
        pin: os.prefs.lock_pin.is_some(),
        jam24: os.prefs.clock_24h,
        android: os.android.running,
        fokus: os.focus,
        versi: crate::mini::settings::versi().into(),
        gaya: os.prefs.ui.wallpaper.label().into(),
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

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Settings(a) = aksi else { return };
        let halaman = match a {
            A::Cari => SettingsPage::Find,
            A::Jaringan => SettingsPage::Network,
            A::Bt => SettingsPage::ConnectedDevices,
            A::Android => SettingsPage::AppsHub,
            A::Kabar => SettingsPage::Notifications,
            A::Baterai => SettingsPage::Battery,
            A::Simpan => SettingsPage::Storage,
            A::Bunyi => SettingsPage::Sound,
            A::Tampilan => SettingsPage::Display,
            A::Gaya => SettingsPage::WallpaperStyle,
            A::Kunci => SettingsPage::SecurityPrivacy,
            A::Sistem => SettingsPage::System,
            A::Tentang => SettingsPage::About,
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
        hp.ketuk(Aksi::Settings(A::Tampilan));
        assert_eq!(hp.os.settings_page, SettingsPage::Display);
        hp.os.dispatch(MiniAction::NavBack);
        hp.diam();
        assert_eq!(hp.os.settings_page, SettingsPage::Root);
        hp.geser((360, 1100), (360, 200));
        sleep(Duration::from_millis(50));
        hp.ketuk(Aksi::Settings(A::Tentang));
        assert_eq!(hp.os.settings_page, SettingsPage::About);
    }
}
