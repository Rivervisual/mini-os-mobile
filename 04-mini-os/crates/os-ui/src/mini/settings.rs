//! Isi semua subhalaman Settings (digambar `kadar/halaman.rs`), pencarian pengaturan, dan
//! baris kartu gaya lama yang masih dipakai Terminal, Memory, dan daftar app Android.
use std::time::Duration;

use mini_ui_kit::components::text_top;
use mini_ui_kit::{MiniIcon, ThemeMode, WallpaperStyle};
use os_hal::radio::WifiNetwork;
use os_hal::service::HwCommand;

use super::kadar::formulir::{Formulir, Jenis, Kolom};
use super::kadar::halaman::{Baris, Halaman, Nilai, Tombol};
use super::modal::pilihan;
use super::state::{MiniAction, MiniAppId, SettingsPage};
use super::ui::Ui;
use super::MiniOs;
use crate::apps::settings::sinyal;

pub(super) enum Tail {
    None,
    Chevron,
}

pub(super) const ROW_H: i32 = 108;

/// Satu baris kartu. Mengembalikan posisi Y baris berikutnya.
#[allow(clippy::too_many_arguments)]
pub(super) fn row(ui: &mut Ui<'_>, x: i32, y: i32, w: i32, icon: Option<MiniIcon>, title: &str, sub: &str, tail: Tail, action: Option<MiniAction>) -> i32 {
    let t = ui.t;
    ui.card(x, y, w, ROW_H - 10);
    let mut tx = x + 24;
    if let Some(ic) = icon {
        ui.icon(ic, x + 48, y + 49, 40, t.accent);
        tx = x + 92;
    }
    let tail_w = match &tail {
        Tail::None => 20,
        Tail::Chevron => 56,
    };
    let max = x + w - tail_w - tx;
    if sub.is_empty() {
        ui.text_fit(tx, text_top(y + 49, 28), max, title, 28, t.fg);
    } else {
        ui.text_fit(tx, y + 15, max, title, 28, t.fg);
        ui.text_fit(tx, y + 58, max, sub, 24, t.fg_sec);
    }
    match tail {
        Tail::None => {}
        Tail::Chevron => ui.icon(MiniIcon::Right, x + w - 36, y + 49, 30, t.fg_ter),
    }
    if let Some(a) = action {
        ui.hit(x, y, w, ROW_H - 10, a);
    }
    y + ROW_H
}

/// Deretan pilihan; yang aktif diberi warna aksen.
pub(super) fn segmented(ui: &mut Ui<'_>, x: i32, y: i32, w: i32, items: &[(&str, bool, MiniAction)]) -> i32 {
    let gap = 12;
    let n = items.len().max(1) as i32;
    let bw = (w - gap * (n - 1)) / n;
    for (i, (label, on, action)) in items.iter().enumerate() {
        ui.button(x + i as i32 * (bw + gap), y, bw, 76, label, *on, *action);
    }
    y + 92
}

/// Pemakaian penyimpanan dari `df` (di-cache 10 detik agar tidak memblokir frame UI).
pub(super) fn read_storage() -> Vec<(String, String, i32)> {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    static CACHE: OnceLock<Mutex<(Instant, Vec<(String, String, i32)>)>> = OnceLock::new();
    let lock = CACHE.get_or_init(|| Mutex::new((Instant::now() - Duration::from_secs(60), Vec::new())));
    if let Ok(mut guard) = lock.lock() {
        if guard.0.elapsed() < Duration::from_secs(10) {
            return guard.1.clone();
        }
        let rows = read_storage_uncached();
        *guard = (Instant::now(), rows.clone());
        return rows;
    }
    read_storage_uncached()
}

/// Snapshot ringkas status konektivitas (di-cache 5 detik agar bebas I/O di jalur render).
#[derive(Clone, Default)]
struct ConnSnapshot {
    wifi_ifaces: Vec<String>,
    bt_present: bool,
    modem_present: bool,
    wifi_ip: Option<String>,
    rndis_up: bool,
    dock0_up: bool,
    hotspot_ready: bool,
    gps_present: bool,
    fm_present: bool,
}

fn conn_cache() -> &'static std::sync::Mutex<(std::time::Instant, ConnSnapshot)> {
    use std::sync::{Mutex, OnceLock};
    use std::time::Instant;
    static CACHE: OnceLock<Mutex<(Instant, ConnSnapshot)>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new((Instant::now() - Duration::from_secs(60), ConnSnapshot::default())))
}

pub(super) fn invalidate_conn_snapshot() {
    use std::time::Instant;
    if let Ok(mut guard) = conn_cache().lock() {
        guard.0 = Instant::now() - Duration::from_secs(60);
    }
}

fn read_conn_snapshot() -> ConnSnapshot {
    use std::time::Instant;
    if let Ok(mut guard) = conn_cache().lock() {
        if guard.0.elapsed() < Duration::from_secs(5) {
            return guard.1.clone();
        }
        let r = os_hal::radio::probe_radio();
        let (_, wifi_ip) = os_hal::radio::current_wifi_status("wlan0");
        let is_up = |name: &str| {
            std::fs::read_to_string(format!("/sys/class/net/{name}/operstate"))
                .map(|s| s.trim().eq_ignore_ascii_case("up"))
                .unwrap_or(false)
        };
        let snap = ConnSnapshot {
            wifi_ifaces: r.wifi_ifaces.iter().map(|(n, _)| n.clone()).collect(),
            bt_present: r.has_bluetooth(),
            modem_present: r.has_modem(),
            wifi_ip,
            rndis_up: is_up("rndis0"),
            dock0_up: is_up("dock0"),
            hotspot_ready: std::path::Path::new("/sys/class/net/wlan1").exists()
                || std::path::Path::new("/gpuroot-real/vendor/bin/hw/hostapd").exists(),
            gps_present: os_hal::doors::probe_gnss().is_ready(),
            fm_present: os_hal::doors::probe_ir_fm().is_ready(),
        };
        *guard = (Instant::now(), snap.clone());
        return snap;
    }
    ConnSnapshot::default()
}

fn read_storage_uncached() -> Vec<(String, String, i32)> {
    let Ok(out) = std::process::Command::new("df").args(["-k", "/", "/var/lib"]).output() else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    let mut seen = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines().skip(1) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 6 || seen.contains(&f[0].to_string()) {
            continue;
        }
        let (Ok(total), Ok(used)) = (f[1].parse::<u64>(), f[2].parse::<u64>()) else { continue };
        if total == 0 {
            continue;
        }
        seen.push(f[0].to_string());
        let gb = |kb: u64| kb as f64 / (1024.0 * 1024.0);
        rows.push((f[5].to_string(), format!("{:.2} GB of {:.2} GB used", gb(used), gb(total)), (used * 100 / total) as i32));
    }
    rows
}

use MiniAction as A;
use SettingsPage as P;

/// Yang bisa dicari di Settings: (ikon, nama, tujuan, kata kunci). Sama dengan `SETS` di mockup.
pub(super) const DAFTAR: &[(MiniIcon, &str, MiniAction, &str)] = &[
    (MiniIcon::Sun, "Brightness", A::Settings(P::Display), "screen light kecerahan"),
    (MiniIcon::Moon, "Dark theme", A::Settings(P::WallpaperStyle), "light tema"),
    (MiniIcon::Sun, "Accent colour", A::Settings(P::WallpaperStyle), "warna"),
    (MiniIcon::Layers, "Wallpaper & style", A::Settings(P::WallpaperStyle), "wallpaper theme accent style tile"),
    (MiniIcon::Layers, "Upscaler (FSR / FastCAS)", A::Settings(P::Developer), "fsr cas sharpen upscale fps game"),
    (MiniIcon::Layers, "Android render scale", A::Settings(P::Android), "fsr render scale fps game dockdroid"),
    (MiniIcon::Volume, "Volume", A::Settings(P::Sound), "loud suara"),
    (MiniIcon::Volume, "Vibrate", A::Settings(P::Sound), "getar"),
    (MiniIcon::Volume, "Ringtone", A::Settings(P::Sound), "nada dering"),
    (MiniIcon::Clock, "Alarm sound", A::Settings(P::Sound), ""),
    (MiniIcon::Globe, "Network & internet", A::Settings(P::Network), "wifi connectivity speed test network internet"),
    (MiniIcon::Wifi, "Wi-Fi", A::Settings(P::Wifi), "network internet password jaringan"),
    (MiniIcon::Signal, "Mobile network & hotspot", A::Settings(P::MobileNetwork), "sim cellular modem hotspot tethering data"),
    (MiniIcon::Shield, "VPN & Private DNS", A::Settings(P::VpnDns), "vpn dns private proxy diagnostics"),
    (MiniIcon::Globe, "Speed test", A::Settings(P::SpeedTest), "speed test download upload ping jitter bandwidth internet"),
    (MiniIcon::Bluetooth, "Connected devices", A::Settings(P::ConnectedDevices), "bluetooth usb pair headphones speaker"),
    (MiniIcon::Bluetooth, "Bluetooth", A::Settings(P::Bluetooth), "headphones speaker pair"),
    (MiniIcon::Usb, "USB & pairing", A::Settings(P::UsbDevices), "usb rndis mtp charging pair"),
    (MiniIcon::Globe, "Connectivity", A::Settings(P::Connectivity), "hotspot tethering modem usb rndis gps fm dock0"),
    (MiniIcon::Bell, "Notifications", A::Settings(P::Notifications), "focus quiet hours"),
    (MiniIcon::Shield, "Security & privacy", A::Settings(P::SecurityPrivacy), "security privacy lock pin permissions"),
    (MiniIcon::Shield, "Lock and PIN", A::Settings(P::Security), "password security kunci unlock"),
    (MiniIcon::Key, "Change PIN", A::Settings(P::Security), ""),
    (MiniIcon::Camera, "Permissions", A::Settings(P::Permissions), "camera location microphone izin"),
    (MiniIcon::Hand, "Gestures", A::Settings(P::Gestures), "back start home"),
    (MiniIcon::Keyboard, "Languages & keyboard", A::Settings(P::Languages), "language bahasa keyboard input"),
    (MiniIcon::Clock, "Date and time", A::Settings(P::DateTime), "time zone jam 24-hour"),
    (MiniIcon::AppsSwitcher, "Apps", A::Settings(P::AppsHub), "all apps default apps android dockdroid"),
    (MiniIcon::AppsSwitcher, "All apps", A::Settings(P::AllApps), "installed apps list app info"),
    (MiniIcon::Sliders, "Default apps", A::Settings(P::DefaultApps), "default browser phone messages launcher"),
    (MiniIcon::Android, "Android apps", A::Settings(P::Android), "dockdroid brave aurora"),
    (MiniIcon::Battery, "Battery", A::Settings(P::Battery), "charge power baterai"),
    (MiniIcon::Drive, "Storage", A::Settings(P::Storage), "space memory card disk"),
    (MiniIcon::Memory, "Memory", A::Settings(P::Memory), "ram"),
    (MiniIcon::Timer, "Screen time", A::Settings(P::Limits), "limit"),
    (MiniIcon::Memory, "Keep memory free", A::Settings(P::Saver), "saver"),
    (MiniIcon::Clipboard, "Clipboard", A::Settings(P::Clip), "copy paste"),
    (MiniIcon::Update, "System update", A::Settings(P::Update), "version upgrade"),
    (MiniIcon::CloudUpload, "Backup", A::Settings(P::Backup), "restore microsd"),
    (MiniIcon::Restart, "Reset options", A::Settings(P::ResetOptions), "reset factory setup default"),
    (MiniIcon::Settings, "System", A::Settings(P::System), "date time gestures backup update reset developer language"),
    (MiniIcon::Cpu, "Developer & hardware", A::Settings(P::Developer), "dev developer hal fsr upscaler diagnostics"),
    (MiniIcon::Cpu, "Hardware", A::Settings(P::Hardware), "diagnostics doors sensors wifi modem camera hardware"),
    (MiniIcon::Rotate, "Gyro Live", A::Settings(P::Gyro), "gyro accel sensor imu live"),
    (MiniIcon::Info, "About", A::Settings(P::About), "version"),
];

/// GB kosong dari teks `read_storage`: "{terpakai} GB of {total} GB used".
pub(super) fn bebas(teks: &str) -> Option<f64> {
    let mut angka = teks.split_whitespace().filter_map(|k| k.parse::<f64>().ok());
    let terpakai = angka.next()?;
    Some(angka.next()? - terpakai)
}

fn nama_perangkat() -> &'static str {
    os_hal::device::Device::get().name.as_str()
}

/// "0.1"
pub(super) fn versi() -> &'static str {
    env!("CARGO_PKG_VERSION").rsplit_once('.').map_or("", |v| v.0)
}

/// "UTC+7"
pub(super) fn zona(jam: i32) -> String {
    format!("UTC{}{}", if jam < 0 { '−' } else { '+' }, jam.abs())
}

impl MiniOs {
    pub(super) fn halaman_settings(&self) -> bool {
        self.active_app == Some(MiniAppId::Settings) && !self.settings_page.sendiri()
    }

    pub(super) fn memindai(&self) -> bool {
        self.settings_page == P::Wifi && self.content.scan_at.is_some_and(|at| at.elapsed() < Duration::from_millis(1400))
    }

    /// Saklar yang diingat di kv `opsi.<kunci>`.
    fn saklar_opsi(&self, kunci: &'static str, bawaan: u32, nama: &str, sub: &str) -> Baris {
        let on = self.opsi(kunci, bawaan) != 0;
        Baris::saklar(nama, sub, on, A::Opsi(kunci, u32::from(!on)))
    }

    pub(super) fn fsr_mode(&self) -> &str {
        match self.prefs.kv.get("fsr.mode").map(String::as_str) {
            Some("3tap") => "3tap",
            Some("ultra") => "ultra",
            _ => "off",
        }
    }

    pub(super) fn set_fsr_mode(&mut self, mode: &str) {
        let m = match mode {
            "3tap" => "3tap",
            "ultra" => "ultra",
            _ => "off",
        };
        self.prefs.kv.insert("fsr.mode".into(), m.into());
        let _ = std::fs::write("/run/gpuroot/mnt/fsr_mode", format!("{m}\n"));
        self.show_toast(match m {
            "3tap" => "FSR: FastCAS 3-tap",
            "ultra" => "FSR: FastCAS Ultra",
            _ => "FSR: Off",
        });
    }

    pub(super) fn fsr_sharp(&self) -> i32 {
        self.prefs.kv.get("fsr.sharp").and_then(|s| s.parse::<i32>().ok()).unwrap_or(70).clamp(0, 100)
    }

    pub(super) fn sync_fsr(&self) {
        let m = self.fsr_mode();
        let s = self.fsr_sharp();
        let _ = std::fs::write("/run/gpuroot/mnt/fsr_mode", format!("{m}\n"));
        let _ = std::fs::write("/run/gpuroot/mnt/fsr_sharp", format!("{s}\n"));
    }

    pub(super) fn set_fsr_sharp(&mut self, pct: i32) {
        let v = pct.clamp(0, 100);
        self.prefs.kv.insert("fsr.sharp".into(), v.to_string());
        let _ = std::fs::write("/run/gpuroot/mnt/fsr_sharp", format!("{v}\n"));
    }

    pub(super) fn render_scale(&self) -> u32 {
        self.prefs.kv.get("fsr.scale").and_then(|s| s.parse::<u32>().ok()).unwrap_or(100).clamp(50, 100)
    }

    pub(super) fn set_render_scale(&mut self, pct: u32) {
        let v = pct.clamp(50, 100);
        self.prefs.kv.insert("fsr.scale".into(), v.to_string());
        self.android.pending_render_scale = Some(v);
        self.show_toast(if v >= 100 { "Render scale: 100% Native".into() } else { format!("Render scale: {v}%") });
    }

    fn satu_opsi(&self, kunci: &'static str, nama: &[&str]) -> Vec<Baris> {
        let kini = self.opsi(kunci, 0);
        (0..).zip(nama).map(|(i, n)| Baris::satu(n, kini == i, A::Opsi(kunci, i))).collect()
    }

    pub(super) fn susun_halaman(&mut self) -> Halaman {
        let mut h = Halaman { judul: self.settings_page.title().into(), ..Default::default() };
        let b = &mut h.baris;
        match self.settings_page {
            P::Root | P::Battery | P::Limits | P::Saver | P::Clip | P::Backup | P::Update | P::Hardware | P::Gyro | P::SpeedTest => {}
            P::Network => {
                let wifi_tail = match (self.wifi, self.hw.wifi_connected_ssid.as_deref()) {
                    (true, Some(s)) => s.to_string(),
                    (true, None) => "Not connected".into(),
                    (false, _) => "Off".into(),
                };
                h.sub = "Wi-Fi, mobile network, VPN & diagnostics".into();
                b.push(Baris::polos(MiniIcon::Wifi, "Wi-Fi", A::Settings(P::Wifi)).ekor(wifi_tail));
                b.push(Baris::polos(MiniIcon::Signal, "Mobile network & hotspot", A::Settings(P::MobileNetwork)).sub("SIM, cellular & tethering"));
                b.push(Baris::polos(MiniIcon::Shield, "VPN & Private DNS", A::Settings(P::VpnDns)).sub("Private DNS & diagnostics"));
                b.push(Baris::cap("Diagnostics"));
                b.push(Baris::polos(MiniIcon::Globe, "Connectivity", A::Settings(P::Connectivity)).sub("Radios & bridges"));
                b.push(Baris::polos(MiniIcon::Globe, "Speed Test", A::Settings(P::SpeedTest)).sub("Download, upload & ping"));
            }
            P::MobileNetwork => {
                let conn = read_conn_snapshot();
                h.sub = "Cellular radio & Wi-Fi hotspot".into();
                b.push(Baris::cap("Mobile network"));
                b.push(
                    Baris::polos(MiniIcon::Signal, "SIM & modem", A::Diam)
                        .sub(if conn.modem_present { "Modem node detected (RIL not active yet)" } else { "No modem detected" })
                        .ekor(if conn.modem_present { "Standby" } else { "Absent" }),
                );
                b.push(Baris::cap("Hotspot & tethering"));
                b.push(
                    Baris::polos(MiniIcon::Wifi, "Wi-Fi hotspot", A::Diam)
                        .sub(if conn.hotspot_ready { "hostapd found (DHCP/NAT not ready yet)" } else { "Unavailable on this device" })
                        .ekor(if conn.hotspot_ready { "Pending" } else { "Off" }),
                );
                b.push(
                    Baris::polos(MiniIcon::Usb, "USB tethering (RNDIS)", A::Diam)
                        .sub("rndis0 (192.168.7.2)")
                        .ekor(if conn.rndis_up { "Active" } else { "Down" }),
                );
            }
            P::VpnDns => {
                h.sub = "Network privacy & diagnostics".into();
                b.push(Baris::cap("Private DNS (planned)"));
                b.extend(self.satu_opsi("private_dns", &["Off", "Automatic (DoT)"]));
                b.push(Baris::cap("VPN"));
                b.push(Baris::polos(MiniIcon::Shield, "VPN profiles", A::Diam).sub("No VPN client configured yet").ekor("None"));
                b.push(Baris::cap("Tools"));
                b.push(Baris::polos(MiniIcon::Globe, "Connectivity status", A::Settings(P::Connectivity)));
                b.push(Baris::polos(MiniIcon::Globe, "Speed Test", A::Settings(P::SpeedTest)));
            }
            P::ConnectedDevices => {
                let conn = read_conn_snapshot();
                h.sub = "Bluetooth, USB & bridges".into();
                b.push(
                    Baris::polos(MiniIcon::Bluetooth, "Bluetooth", A::Settings(P::Bluetooth))
                        .sub(if conn.bt_present || self.hw.radio.has_bluetooth() { "BlueZ ready (hci0)" } else { "Not detected" })
                        .ekor(if self.bt { "On" } else { "Off" }),
                );
                b.push(
                    Baris::polos(MiniIcon::Usb, "USB & pairing", A::Settings(P::UsbDevices))
                        .sub("USB RNDIS & file transfer")
                        .ekor(if conn.rndis_up { "RNDIS" } else { "Idle" }),
                );
                b.push(Baris::cap("More"));
                b.push(Baris::polos(MiniIcon::Globe, "All connectivity", A::Settings(P::Connectivity)));
            }
            P::UsbDevices => {
                let conn = read_conn_snapshot();
                h.sub = "USB gadget mode & host connection".into();
                b.push(
                    Baris::polos(MiniIcon::Usb, "USB RNDIS network", A::Diam)
                        .sub("rndis0 (192.168.7.2)")
                        .ekor(if conn.rndis_up { "Active" } else { "Down" }),
                );
                b.push(Baris::cap("Use USB for (planned)"));
                b.extend(self.satu_opsi("usb_mode", &["USB RNDIS (dev/network)", "Charging only", "File transfer (MTP)"]));
                b.push(Baris::cap("MTP file transfer is not implemented yet."));
            }
            P::AppsHub => {
                let total = MiniAppId::ALL_SORTED.len() + self.android.apps.len();
                h.sub = format!("{total} apps installed");
                b.push(
                    Baris::polos(MiniIcon::AppsSwitcher, "All apps", A::Settings(P::AllApps))
                        .sub("Native Mini OS & Android apps")
                        .ekor(format!("{total}")),
                );
                b.push(Baris::polos(MiniIcon::Sliders, "Default apps", A::Settings(P::DefaultApps)).sub("Browser, phone, launcher"));
                b.push(Baris::cap("Android compatibility"));
                b.push(
                    Baris::polos(MiniIcon::Android, "Android runtime (DockDroid)", A::Settings(P::Android))
                        .sub("Container toggle & render scale")
                        .ekor(if self.android.running { "Running" } else { "Stopped" }),
                );
                b.push(Baris::polos(MiniIcon::Timer, "Screen time", A::Settings(P::Limits)).sub("Daily app usage"));
            }
            P::AllApps => {
                let total = MiniAppId::ALL_SORTED.len() + self.android.apps.len();
                h.sub = format!("{total} apps — tap for App info");
                b.push(Baris::cap("Mini OS apps"));
                for (i, &app) in MiniAppId::ALL_SORTED.iter().enumerate() {
                    b.push(
                        Baris::polos(app.icon(), app.title(), A::Fungsi(|os, idx| os.buka_app_info(false, idx as usize), i as u32))
                            .sub(app.subtitle())
                            .ekor("Native"),
                    );
                }
                b.push(Baris::cap("Android apps (DockDroid)"));
                if self.android.apps.is_empty() {
                    b.push(Baris::cap(if self.android.running { "No Android apps found." } else { "Start DockDroid to list Android apps." }));
                }
                for (i, app) in self.android.apps.iter().enumerate() {
                    b.push(
                        Baris::polos(
                            super::apps::ikon_android(&app.package),
                            app.name.clone(),
                            A::Fungsi(|os, idx| os.buka_app_info(true, idx as usize), i as u32),
                        )
                        .sub(app.package.clone())
                        .ekor("Android"),
                    );
                }
            }
            P::AppInfo => {
                let info = match self.app_info_target {
                    Some((false, idx)) => MiniAppId::ALL_SORTED.get(idx).map(|&a| (a.title().to_string(), a.title().to_string(), "Native Mini OS app".to_string(), a.icon())),
                    Some((true, idx)) => self.android.apps.get(idx).map(|a| (a.name.clone(), a.package.clone(), "Android app (DockDroid)".to_string(), super::apps::ikon_android(&a.package))),
                    None => None,
                };
                if let Some((nama, kunci, tipe, ikon)) = info {
                    let menit = self.menit_pakai(&kunci);
                    h.judul = nama;
                    h.sub = tipe;
                    b.push(Baris::polos(ikon, "Identifier", A::Diam).ekor(kunci));
                    b.push(Baris::polos(MiniIcon::Timer, "Screen time today", A::Settings(P::Limits)).ekor(format!("{menit} min")));
                    b.push(Baris::polos(MiniIcon::Camera, "Permissions", A::Settings(P::Permissions)).sub("Manage device permissions"));
                    b.push(Baris::polos(MiniIcon::Drive, "Storage & cache", A::Settings(P::Storage)).sub("Per-app breakdown not ready yet"));
                    b.push(Baris::cap("Actions (planned)"));
                    b.push(Baris::cap("Force stop & Clear cache are not wired yet."));
                } else {
                    h.sub = "No app selected".into();
                    b.push(Baris::cap("Pick an app from All apps."));
                }
            }
            P::DefaultApps => {
                let browser = self
                    .android
                    .apps
                    .iter()
                    .find(|a| a.package.contains("browser") || a.package.contains("firefox") || a.package.contains("chrome") || a.package.contains("jelly"))
                    .map_or("None installed".to_string(), |a| a.name.clone());
                h.sub = "System handlers (planned)".into();
                b.push(Baris::polos(MiniIcon::Browser, "Browser app", A::Diam).ekor(browser));
                b.push(Baris::polos(MiniIcon::Phone, "Phone app", A::Diam).ekor("Mini OS Phone"));
                b.push(Baris::polos(MiniIcon::Messages, "SMS / Messages", A::Diam).ekor("Mini OS Messages"));
                b.push(Baris::polos(MiniIcon::Home, "Home app", A::Diam).ekor("Mini OS Start"));
                b.push(Baris::cap("Custom default handlers are not configurable yet."));
            }
            P::Storage => {
                if self.storage_info.is_empty() {
                    self.storage_info = read_storage();
                }
                let utama = self.storage_info.first().and_then(|s| bebas(&s.1)).map_or("Unavailable".into(), |gb| format!("{gb:.1} GB free"));
                h.sub = utama;
                if self.storage_info.is_empty() {
                    b.push(Baris::cap("No storage readings available."));
                }
                for (mount, teks, pct) in &self.storage_info {
                    b.push(Baris::lacak(mount.clone(), *pct as f32 / 100.0, A::Diam).sub(teks.clone()).ekor(format!("{pct}%")));
                }
                b.push(Baris::cap("Related"));
                b.push(Baris::polos(MiniIcon::Memory, "Memory (RAM)", A::Settings(P::Memory)).sub("RAM usage & Keep memory free"));
                h.dek.push(Tombol {
                    ikon: MiniIcon::Refresh,
                    nama: "Refresh".into(),
                    utama: false,
                    tindakan: A::Fungsi(|os, _| {
                        os.storage_info = read_storage();
                        os.dirty = true;
                    }, 0),
                });
            }
            P::WallpaperStyle => {
                let gelap = self.prefs.ui.theme == ThemeMode::Dark;
                h.sub = format!("{} theme · {}", if gelap { "Dark" } else { "Light" }, self.prefs.ui.wallpaper.label());
                b.push(Baris::saklar("Dark theme", "", gelap, A::ToggleTheme));
                b.push(Baris::cap("Accent colour"));
                b.push(Baris::warna());
                b.push(Baris::cap("Wallpaper"));
                for wp in WallpaperStyle::ALL {
                    b.push(Baris::satu(wp.label(), self.prefs.ui.wallpaper == wp, A::SetWallpaper(wp)));
                }
                b.push(Baris::cap("Home tiles"));
                b.push(Baris::polos(MiniIcon::Layers, "Toggle tile style", A::ToggleTileStyle).sub("Switch Start tile appearance"));
            }
            P::SecurityPrivacy => {
                let pin = self.prefs.lock_pin.is_some();
                h.sub = if pin { "Device lock PIN is on" } else { "No screen lock PIN" }.into();
                b.push(Baris::polos(MiniIcon::Lock, "Device unlock", A::Settings(P::Security)).sub("Screen lock & PIN").ekor(if pin { "PIN" } else { "None" }));
                b.push(Baris::polos(MiniIcon::Camera, "Permissions", A::Settings(P::Permissions)).sub("Camera, location & sensors"));
                b.push(Baris::polos(MiniIcon::Clipboard, "Clipboard", A::Settings(P::Clip)).sub("History & pinned clips"));
            }
            P::Permissions => {
                let cam_txt = match self.prefs.camera {
                    Some(true) => "Allowed",
                    Some(false) => "Denied",
                    None => "Ask",
                };
                h.sub = "App access to hardware & data".into();
                b.push(Baris::saklar(
                    "Camera",
                    "Allow built-in Camera app",
                    self.prefs.camera == Some(true),
                    A::Fungsi(|os, _| {
                        os.prefs.camera = Some(os.prefs.camera != Some(true));
                    }, 0),
                ).ekor(cam_txt));
                b.push(Baris::polos(MiniIcon::Bell, "Notifications", A::Settings(P::Notifications)).sub("Per-app notification switches"));
                b.push(Baris::cap("Planned permissions"));
                b.push(Baris::polos(MiniIcon::Location, "Location (GNSS)", A::Diam).sub("GNSS daemon not ready yet").ekor("Standby"));
                b.push(Baris::polos(MiniIcon::Volume, "Microphone", A::Diam).sub("Per-app mic control not ready yet").ekor("System"));
            }
            P::Languages => {
                h.sub = "System language & on-screen keyboard".into();
                b.push(Baris::cap("Language (planned)"));
                b.extend(self.satu_opsi("bahasa", &["English", "Bahasa Indonesia"]));
                b.push(Baris::cap("Keyboard"));
                b.push(Baris::polos(MiniIcon::Keyboard, "On-screen keyboard", A::Diam).sub("Mini OS built-in keyboard").ekor("Active"));
            }
            P::ResetOptions => {
                h.sub = "Reset preferences or re-run setup".into();
                b.push(Baris::polos(MiniIcon::Restart, "Reset settings to default", A::ResetSettings).sub("Keeps your files and PIN"));
                b.push(Baris::polos(MiniIcon::Restart, "Run first setup again", A::Fungsi(|os, _| os.tanya_setup(), 0)).sub("Leaves Settings"));
                b.push(Baris::cap("Planned"));
                b.push(Baris::cap("Reset Wi-Fi & Bluetooth — not wired yet."));
            }
            P::Memory => {
                let (used, total) = (self.stats.mem_used_mb, self.stats.mem_total_mb);
                let free = total.saturating_sub(used);
                let pct = if total == 0 { 0.0 } else { used as f32 / total as f32 };
                h.sub = format!("{free} MB free of {total} MB");
                b.push(Baris::lacak("RAM usage", pct, A::Diam).sub(format!("{used} MB used")).ekor(format!("{}%", (pct * 100.0).round() as i32)));
                b.push(Baris::cap("Management"));
                b.push(Baris::polos(MiniIcon::Memory, "Keep memory free", A::Settings(P::Saver)).sub("Set target free RAM"));
                h.dek.push(Tombol {
                    ikon: MiniIcon::Refresh,
                    nama: "Refresh".into(),
                    utama: false,
                    tindakan: A::Fungsi(|os, _| {
                        os.stats.refresh(os.started);
                        os.dirty = true;
                    }, 0),
                });
            }
            P::System => {
                h.sub = "Languages, time, backup, updates & developer".into();
                b.push(Baris::polos(MiniIcon::Keyboard, "Languages & keyboard", A::Settings(P::Languages)).sub("English / Bahasa Indonesia"));
                b.push(Baris::polos(MiniIcon::Clock, "Date and time", A::Settings(P::DateTime)).ekor(if self.prefs.clock_24h { "24-hour" } else { "12-hour" }));
                b.push(Baris::polos(MiniIcon::Hand, "Gestures", A::Settings(P::Gestures)).sub("Navigation & shortcuts"));
                b.push(Baris::polos(MiniIcon::CloudUpload, "Backup", A::Settings(P::Backup)).ekor("MicroSD"));
                b.push(Baris::polos(MiniIcon::Update, "System update", A::Settings(P::Update)).ekor(format!("v{}", versi())));
                b.push(Baris::polos(MiniIcon::Restart, "Reset options", A::Settings(P::ResetOptions)).sub("Reset settings & first setup"));
                b.push(Baris::cap("Advanced"));
                b.push(Baris::polos(MiniIcon::Cpu, "Developer & hardware", A::Settings(P::Developer)).sub("HAL doors, Gyro & FSR"));
            }
            P::Display => {
                h.sub = "Drag brightness, tap the rest".into();
                let terang = self.prefs.brightness;
                b.push(Baris::geser(MiniIcon::Sun, "Brightness", terang as f32 / 100.0, Nilai::Terang).ekor(format!("{terang}%")));
                b.push(Baris::saklar("Dark theme", "", self.prefs.ui.theme == ThemeMode::Dark, A::ToggleTheme));
                b.push(Baris::cap("Accent colour"));
                b.push(Baris::warna());
                b.push(Baris::cap("Screen turns off after"));
                for (nama, detik) in [("15 seconds", 15), ("30 seconds", 30), ("1 minute", 60), ("5 minutes", 300)] {
                    b.push(Baris::satu(nama, self.prefs.timeout_secs == detik, A::SetTimeout(detik)));
                }
                b.push(Baris::cap("Rotation"));
                b.push(self.saklar_opsi("rotasi", 1, "Lock rotation", ""));
            }
            P::Developer => {
                h.sub = "HAL diagnostics & global compositor upscaler".into();
                b.push(Baris::cap("Diagnostics"));
                b.push(Baris::polos(MiniIcon::Cpu, "Hardware (34 HAL doors)", A::Settings(P::Hardware)).sub("Live status & self-test"));
                b.push(Baris::polos(MiniIcon::Rotate, "Gyro Live", A::Settings(P::Gyro)).sub("Realtime accel/gyro stream"));
                b.push(Baris::cap("Compositor upscaler (FSR / FastCAS)"));
                let fm = self.fsr_mode();
                let fs = self.fsr_sharp();
                b.push(Baris::satu("Off (Zero-copy MDP5)", fm == "off", A::Fungsi(|os, _| os.set_fsr_mode("off"), 0)));
                b.push(Baris::satu("FastCAS 3-tap (Fast, 60 FPS)", fm == "3tap", A::Fungsi(|os, _| os.set_fsr_mode("3tap"), 1)));
                b.push(Baris::satu("FastCAS Ultra (5-tap, Balanced)", fm == "ultra", A::Fungsi(|os, _| os.set_fsr_mode("ultra"), 2)));
                b.push(Baris::geser(MiniIcon::Layers, "Sharpness", fs as f32 / 100.0, Nilai::FsrSharp).ekor(format!("{fs}%")));
            }
            P::Sound => {
                h.sub = "Drag the volume".into();
                let suara = self.prefs.volume;
                b.push(Baris::geser(MiniIcon::Volume, "Volume", suara as f32 / 100.0, Nilai::Suara).ekor(format!("{suara}%")));
                b.push(self.saklar_opsi("getar", 1, "Vibrate", "For calls and alarms"));
                b.push(Baris::cap("Ringtone"));
                b.extend(self.satu_opsi("dering", &["Ombak", "Lonceng", "Bambu"]));
                b.push(Baris::cap("Alarm sound"));
                b.extend(self.satu_opsi("alarm", &["Gentle", "Rising", "Loud"]));
            }
            P::Notifications => {
                h.sub = "What is allowed to reach you".into();
                b.push(Baris::saklar("Focus", "Silences everything but alarms", self.focus, A::ToggleFocus));
                let (dari, sampai) = self.prefs.quiet.unwrap_or((22, 6));
                b.push(Baris::saklar("Quiet hours", &format!("{dari:02}:00 to {sampai:02}:00"), self.prefs.quiet.is_some(), A::ToggleQuiet));
                b.push(self.saklar_opsi("notif_kunci", 1, "Show on the lock screen", ""));
                b.push(Baris::cap("Apps"));
                b.push(self.saklar_opsi("notif_phone", 1, "Phone", ""));
                b.push(self.saklar_opsi("notif_messages", 1, "Messages", ""));
                b.push(self.saklar_opsi("notif_tasks", 1, "Tasks", ""));
                b.push(self.saklar_opsi("notif_android", 0, "Android apps", "From DockDroid"));
            }
            P::Security => {
                let pin = self.prefs.lock_pin.is_some();
                h.sub = if pin { "PIN is on" } else { "No PIN" }.into();
                b.push(Baris::saklar("Ask for a PIN", "", pin, if pin { A::PinRemove } else { A::PinSet }));
                b.push(Baris::polos(MiniIcon::Key, "Change PIN", A::PinSet).ekor("Six digits"));
                b.push(Baris::cap("Lock after"));
                b.extend(self.satu_opsi("kunci", &["Right away", "30 seconds", "5 minutes"]));
                b.push(Baris::cap("Now"));
                b.push(Baris::polos(MiniIcon::Lock, "Lock the phone", A::Lock));
            }
            P::Bluetooth => {
                let conn = read_conn_snapshot();
                let bt_ready = conn.bt_present || self.hw.radio.has_bluetooth();
                h.sub = if !bt_ready {
                    "No Bluetooth adapter found".into()
                } else if self.hw.bt_scanning {
                    "Scanning…".into()
                } else if self.bt {
                    if !self.hw.bt_status_msg.trim().is_empty() {
                        self.hw.bt_status_msg.clone()
                    } else {
                        "On, ready to pair".into()
                    }
                } else {
                    "Off".into()
                };
                b.push(Baris::saklar(
                    "Bluetooth",
                    if bt_ready { "BlueZ active (hci0)" } else { "Unavailable" },
                    self.bt,
                    A::ToggleBt,
                ));
                if self.bt && bt_ready {
                    let paired: Vec<(usize, _)> = self
                        .hw
                        .bt_devices
                        .iter()
                        .enumerate()
                        .filter(|(_, d)| d.paired)
                        .collect();
                    let available: Vec<(usize, _)> = self
                        .hw
                        .bt_devices
                        .iter()
                        .enumerate()
                        .filter(|(_, d)| !d.paired)
                        .collect();

                    b.push(Baris::cap("Paired devices"));
                    if paired.is_empty() {
                        b.push(Baris::cap("No paired devices yet."));
                    } else {
                        for (i, d) in paired {
                            let tail = if d.connected { "Connected" } else if d.trusted { "Trusted" } else { "Paired" };
                            let ic = if d.connected { MiniIcon::BluetoothConnected } else { MiniIcon::Bluetooth };
                            b.push(
                                Baris::polos(ic, d.display_name().to_string(), A::BtPick(i))
                                    .sub(d.mac.clone())
                                    .ekor(tail),
                            );
                        }
                    }

                    b.push(Baris::cap("Available devices"));
                    if available.is_empty() {
                        b.push(Baris::cap(if self.hw.bt_scanning {
                            "Searching nearby devices…"
                        } else {
                            "Tap Scan to find nearby devices."
                        }));
                    } else {
                        for (i, d) in available {
                            b.push(
                                Baris::polos(MiniIcon::Bluetooth, d.display_name().to_string(), A::BtPick(i))
                                    .sub(d.mac.clone())
                                    .ekor("Pair"),
                            );
                        }
                    }
                } else if !self.bt {
                    b.push(Baris::cap("Turn Bluetooth on to see and pair devices."));
                }
                b.push(Baris::cap("More"));
                b.push(Baris::polos(MiniIcon::Globe, "All connectivity", A::Settings(P::Connectivity)));
                let scan_lbl = if self.hw.bt_scanning { "Scanning…" } else { "Scan" };
                h.dek.push(Tombol {
                    ikon: MiniIcon::Refresh,
                    nama: scan_lbl.into(),
                    utama: false,
                    tindakan: A::BtScan,
                });
            }
            P::Connectivity => {
                let conn = read_conn_snapshot();
                h.sub = "Live status across radios and bridges".into();
                let wifi_tail = match (self.wifi, self.hw.wifi_connected_ssid.as_deref(), conn.wifi_ip.as_deref()) {
                    (true, Some(ssid), Some(ip)) => format!("{ssid} ({ip})"),
                    (true, Some(ssid), None) => ssid.to_string(),
                    (true, None, _) if !conn.wifi_ifaces.is_empty() => "Ready".into(),
                    (false, _, _) => "Off".into(),
                    _ => "Unavailable".into(),
                };
                b.push(Baris::cap("Wireless"));
                b.push(
                    Baris::polos(MiniIcon::Wifi, "Wi-Fi", A::Settings(P::Wifi))
                        .sub(if conn.wifi_ifaces.is_empty() { "No interface" } else { "wlan0" })
                        .ekor(wifi_tail),
                );
                b.push(
                    Baris::polos(MiniIcon::Bluetooth, "Bluetooth", A::Settings(P::Bluetooth))
                        .sub(if conn.bt_present || self.hw.radio.has_bluetooth() { "BlueZ ready (hci0)" } else { "Not detected" })
                        .ekor(if self.bt { "On" } else { "Off" }),
                );
                b.push(Baris::cap("Bridges"));
                b.push(
                    Baris::polos(MiniIcon::Android, "DockDroid bridge", A::Settings(P::Android))
                        .sub("dock0 (192.168.250.1)")
                        .ekor(if conn.dock0_up { "Active" } else { "Down" }),
                );
                b.push(Baris::cap("Not ready yet"));
                b.push(Baris::cap(format!(
                    "Hotspot & tethering — {}",
                    if conn.hotspot_ready { "hostapd available (needs DHCP/NAT)" } else { "Unavailable" }
                )));
                b.push(Baris::cap(format!(
                    "Mobile data / modem — {}",
                    if conn.modem_present { "Device node ready (RIL pending)" } else { "Not detected" }
                )));
                b.push(Baris::cap(format!(
                    "USB RNDIS (192.168.7.2) — {}",
                    if conn.rndis_up { "Active" } else { "Down" }
                )));
                b.push(Baris::cap(format!(
                    "GPS / GNSS — {}",
                    if conn.gps_present { "Driver ready (no daemon)" } else { "Not detected" }
                )));
                b.push(Baris::cap(format!(
                    "FM Radio — {}",
                    if conn.fm_present { "Driver ready" } else { "Not detected" }
                )));
                h.dek.push(Tombol {
                    ikon: MiniIcon::Refresh,
                    nama: "Refresh".into(),
                    utama: false,
                    tindakan: A::Fungsi(|os, _| {
                        invalidate_conn_snapshot();
                        os.dirty = true;
                    }, 0),
                });
            }
            P::Gestures => {
                h.sub = "There are no Back or Start buttons".into();
                for (ikon, nama, sub) in [
                    (MiniIcon::Back, "Back", "Drag in from the left or right edge"),
                    (MiniIcon::Home, "Start", "Swipe the pill up"),
                    (MiniIcon::AppsSwitcher, "Open apps", "Hold the pill"),
                    (MiniIcon::Down, "Quick panel", "Drag down from the top"),
                    (MiniIcon::Search, "Search", "Swipe the pill right, or pull Start down"),
                    (MiniIcon::Hand, "One hand", "Swipe the pill down"),
                ] {
                    b.push(Baris::polos(ikon, nama, A::Diam).sub(sub));
                }
            }
            P::DateTime => {
                let (jam24, tz) = (self.prefs.clock_24h, self.prefs.tz_hours);
                h.sub = format!("{}-hour, {}", if jam24 { 24 } else { 12 }, zona(tz));
                b.push(self.saklar_opsi("jam_jaringan", 1, "Set from the network", ""));
                b.push(Baris::cap("Clock"));
                for (nama, ini) in [("24-hour, 17:24", true), ("12-hour, 5:24 pm", false)] {
                    b.push(Baris::satu(nama, jam24 == ini, if jam24 == ini { A::Diam } else { A::ToggleClock24 }));
                }
                b.push(Baris::cap("Time zone, drag to change"));
                b.push(Baris::geser(MiniIcon::Globe, zona(tz), (tz + 12) as f32 / 26.0, Nilai::Zona));
            }
            P::Android => {
                let on = self.android.running;
                h.sub = if on { "DockDroid is running" } else { "DockDroid is stopped" }.into();
                b.push(Baris::saklar("DockDroid", "Uses about 600 MB while it runs", on, A::AndroidToggle));
                if on {
                    let count = self.android.apps.len();
                    let note = if count == 1 {
                        "1 app installed. Open it from All Apps.".into()
                    } else {
                        format!("{count} apps installed. Open them from All Apps.")
                    };
                    b.push(Baris::cap(note));
                } else {
                    b.push(Baris::cap("Android apps are closed until you turn it on."));
                }
                b.push(Baris::cap("Performance & rendering"));
                let rs = self.render_scale();
                for (label, pct) in [
                    ("100% Native (Reset)", 100u32),
                    ("77% Ultra Quality", 77),
                    ("67% Quality (Recommended)", 67),
                    ("59% Balanced", 59),
                    ("50% Performance", 50),
                ] {
                    b.push(Baris::satu(label, rs == pct, A::Fungsi(|os, p| os.set_render_scale(p), pct)));
                }
            }
            P::About => {
                if self.storage_info.is_empty() {
                    self.storage_info = read_storage();
                }
                h.sub = format!("Mini OS {} on Alpine Linux", versi());
                let kosong = self.storage_info.first().and_then(|s| bebas(&s.1)).map_or("Unavailable".into(), |gb| format!("{gb:.1} GB free"));
                let ram = format!("{} / {} MB", self.stats.mem_used_mb, self.stats.mem_total_mb);
                b.push(Baris::polos(MiniIcon::Phone, "Device", A::Diam).ekor(nama_perangkat()));
                b.push(Baris::polos(MiniIcon::Info, "OS version", A::Diam).ekor(format!("Mini OS {}", versi())));
                b.push(Baris::polos(MiniIcon::Cpu, "Android runtime", A::Diam).ekor("DockDroid"));
                b.push(Baris::polos(MiniIcon::Storage, "Storage", A::Settings(P::Storage)).ekor(kosong));
                b.push(Baris::polos(MiniIcon::Memory, "Memory", A::Settings(P::Memory)).ekor(ram));
            }
            P::Wifi => {
                h.sub = if self.memindai() {
                    "Scanning…"
                } else if self.wifi {
                    "The fuller the bar, the closer the network"
                } else {
                    "Off"
                }
                .into();
                b.push(Baris::saklar("Wi-Fi", "", self.wifi, A::ToggleWifi));
                let ini = self.hw.wifi_connected_ssid.as_deref();
                if self.wifi && !self.memindai() && self.hw.wifi_networks.is_empty() {
                    let msg = if self.hw.wifi_status_msg.trim().is_empty() {
                        "No Wi-Fi networks found. Tap Scan again."
                    } else {
                        self.hw.wifi_status_msg.as_str()
                    };
                    b.push(Baris::cap(msg));
                }
                for (i, n) in self.hw.wifi_networks.iter().enumerate().filter(|_| self.wifi) {
                    let (kuat, sambung) = (sinyal(n.signal_dbm), ini == Some(n.ssid.as_str()));
                    let baris = Baris::lacak(n.ssid.clone(), kuat as f32 / 100.0, A::WifiPick(i));
                    b.push(if sambung {
                        baris.ikon(MiniIcon::Wifi).ekor("Connected")
                    } else {
                        baris.ikon(if n.secured { MiniIcon::WifiLock } else { MiniIcon::Wifi }).ekor(format!("{kuat}%")).pudar()
                    });
                }
                let nama = if self.memindai() { "Scanning…" } else { "Scan again" };
                h.dek.push(Tombol { ikon: MiniIcon::Refresh, nama: nama.into(), utama: false, tindakan: A::WifiScan });
                h.dek.push(Tombol { ikon: MiniIcon::Globe, nama: "Speed test".into(), utama: false, tindakan: A::Settings(P::SpeedTest) });
            }
            P::Find => {
                h.sub = "Type what you want to change".into();
                h.cari = Some("Search settings");
                let q = self.cmd_query.trim().to_lowercase();
                b.extend(
                    DAFTAR
                        .iter()
                        .filter(|d| format!("{} {}", d.1, d.3).to_lowercase().contains(&q))
                        .map(|&(ikon, nama, aksi, _)| Baris::polos(ikon, nama, aksi)),
                );
                if b.is_empty() {
                    b.push(Baris::cap("No setting has that name."));
                }
            }
        }
        h
    }

    fn buka_app_info(&mut self, android: bool, idx: usize) {
        self.app_info_target = Some((android, idx));
        self.dispatch(A::Settings(P::AppInfo));
    }

    fn tanya_setup(&mut self) {
        let mulai = A::Fungsi(|os, _| os.mulai_setup(), 0);
        self.tanya("Run setup again?", "You will leave Settings. Your files stay. Clock, colour, Wi-Fi and PIN are asked again.", vec![pilihan(MiniIcon::Right, "Start setup", mulai)]);
    }

    /// Jaringan yang sedang tersambung diketuk.
    pub(super) fn lembar_wifi(&mut self, n: &WifiNetwork) {
        let items = vec![pilihan(MiniIcon::WifiOff, "Forget this network", A::WifiForget)];
        self.tanya(n.ssid.clone(), format!("Connected, {}% signal", sinyal(n.signal_dbm)), items);
    }

    /// Perangkat Bluetooth yang sudah dipasangkan diketuk.
    pub(super) fn lembar_bt(&mut self, idx: usize, d: &os_hal::radio::BtDevice) {
        let mut items = Vec::new();
        if d.connected {
            items.push(pilihan(MiniIcon::BluetoothOff, "Disconnect", A::BtDisconnect(idx)));
        } else {
            items.push(pilihan(MiniIcon::BluetoothConnected, "Connect", A::BtConnect(idx)));
        }
        items.push(pilihan(MiniIcon::Trash, "Forget device", A::BtRemove(idx)));
        let sub = if d.connected {
            format!("{} · Connected", d.mac)
        } else {
            format!("{} · Paired", d.mac)
        };
        self.tanya(d.display_name().to_string(), sub, items);
    }

    pub(super) fn minta_sandi_wifi(&mut self, ssid: String) {
        let gagal = self.hw.wifi_failed.as_ref() == Some(&ssid);
        let kolom = vec![Kolom { label: "Password", jenis: Jenis::Sandi, ..Default::default() }];
        self.isi_formulir(Formulir {
            sub: if gagal { "Wrong password, or the network is out of range" } else { "This network needs a password" }.into(),
            selesai: "Connect",
            // WPA2-PSK menolak kata sandi di bawah 8 karakter
            minimal: 8,
            ..Formulir::baru(ssid, kolom, |os, mut f| {
                os.hw.wifi_status_msg = format!("Connecting to {}...", f.judul);
                os.send_hw(HwCommand::ConnectWifi { ssid: f.judul, password: f.kolom.remove(0).isi });
            })
        });
    }

    #[cfg(test)]
    pub(super) fn potret_halaman(&mut self, nama: &str) {
        self.active_app = Some(MiniAppId::Settings);
        self.settings_page = match nama {
            "sound" => P::Sound,
            "notif" => P::Notifications,
            "lock" => P::Security,
            "bt" => P::Bluetooth,
            "gestures" => P::Gestures,
            "date" => P::DateTime,
            "android" => P::Android,
            "about" => P::About,
            "wifi" => P::Wifi,
            "find" => P::Find,
            "limits" => P::Limits,
            "saver" => P::Saver,
            "clip" => P::Clip,
            "backup" => P::Backup,
            "update" => P::Update,
            "battery" => P::Battery,
            "dev" => P::Developer,
            "conn" => P::Connectivity,
            "speedtest" => P::SpeedTest,
            _ => P::Display,
        };
        self.prefs.brightness = 70;
        self.prefs.volume = 55;
        self.prefs.timeout_secs = 30;
        self.prefs.quiet = Some((22, 6));
        self.prefs.lock_pin = Some(super::pin::PinHash::new("123456"));
        self.wifi = true;
        self.bt = false;
        self.android.running = true;
        self.android.apps = [("Brave", "com.brave.browser"), ("Aurora Store", "com.aurora.store")]
            .map(|(n, p)| crate::android::AndroidApp { name: n.into(), package: p.into(), icon: None })
            .into();
        self.storage_info = vec![("/".into(), "11.90 GB of 18.00 GB used".into(), 34)];
        self.debug_hardware(|hw| {
            hw.wifi_connected_ssid = Some("Rumah".into());
            hw.wifi_networks = [("Rumah", -37), ("Rumah 5G", -47), ("Warkop Sebelah", -62), ("IndoTetangga", -70), ("Printer kantor", -81)]
                .map(|(s, d)| WifiNetwork { ssid: s.into(), signal_dbm: d, secured: true })
                .into();
            hw.backlight = Some(os_hal::power::BacklightInfo { name: "uji".into(), path: Default::default(), current: 70, max: 100 });
        });
    }
}
