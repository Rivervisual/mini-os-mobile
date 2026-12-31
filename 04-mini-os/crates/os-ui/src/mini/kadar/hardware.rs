//! Hardware (`Settings → Hardware`): grid ubin visual ala Homescreen untuk seluruh 34 pintu
//! `os-hal::Board::global()`. 100% data aktual lewat 1 pintu `os-hal` (tanpa akses `/sys`/`/dev` langsung).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use mini_ui_kit::MiniIcon;
use mini_view::SKALA;
use os_hal::audio;
use os_hal::board::{Board, DoorStatus};
use os_hal::camera;
use os_hal::doors;
use os_hal::power;
use os_hal::radio;
use os_hal::sensor;
use os_hal::service::HwCommand;

use super::{Aksi, Jembatan};
use crate::apps::layar::{
    hardware, HardwareAksi as A, HardwareData, HardwarePintu, HardwareTabs, HardwareTombol,
};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAppId, SettingsPage};
use crate::mini::MiniOs;

pub(super) struct L;

const KATEGORI: [&str; 7] = ["All", "Core", "Disp", "Input", "Power", "Radio", "Media"];
const HEADER_H: f32 = 216.0;
const DECK_AREA: f32 = 94.0;
const DETAIL_H: f32 = 136.0;

// Kode aksi interaktif di panel detail pintu.
const AKSI_TORCH_ON: u32 = 1;
const AKSI_TORCH_OFF: u32 = 2;
const AKSI_BL_20: u32 = 3;
const AKSI_BL_60: u32 = 4;
const AKSI_BL_100: u32 = 5;
const AKSI_WIFI_SCAN: u32 = 6;
const AKSI_WIFI_ON: u32 = 7;
const AKSI_WIFI_OFF: u32 = 8;
const AKSI_VOL_MUTE: u32 = 9;
const AKSI_VOL_50: u32 = 10;
const AKSI_VOL_100: u32 = 11;
const AKSI_GYRO_LIVE: u32 = 12;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HasilUji {
    Pass,
    Skip,
    Fail,
}

#[derive(Default)]
struct State {
    tab: usize,
    pilih_id: Option<&'static str>,
    diukur: Option<Instant>,
    pintu_cache: Vec<(&'static str, DoorStatus)>,
    bat_cache: Option<power::BatteryDetail>,
    temp_cache: Option<i32>,
    rad_cache: Option<radio::RadioStatus>,
    cams_cache: usize,
    dev_warns: usize,
    uji_map: HashMap<&'static str, HasilUji>,
    pernah_uji_semua: bool,
}

fn kategori_pintu(id: &str) -> &'static str {
    match id {
        "device" | "probe" | "storage" | "memory" | "sysctrl" | "firmware" | "rtc" | "watchdog" => {
            "Core"
        }
        "display" | "backlight" | "gpu" | "codec" | "ext_display" => "Disp",
        "touch" | "keys" | "pointer_kbd" | "haptics" | "flashlight" | "notify_led" => "Input",
        "battery" | "charger" | "suspend" | "cpufreq" | "thermal" => "Power",
        "wifi" | "bluetooth" | "modem" | "gnss" | "nfc" | "usb_gadget" | "ir_fm" => "Radio",
        _ => "Media",
    }
}

fn meta_ubin(id: &str) -> (MiniIcon, &'static str) {
    match id {
        "device" => (MiniIcon::Info, "Device"),
        "probe" => (MiniIcon::Search, "Probe"),
        "storage" => (MiniIcon::Storage, "Storage"),
        "memory" => (MiniIcon::Memory, "Memory"),
        "sysctrl" => (MiniIcon::Power, "SysCtrl"),
        "firmware" => (MiniIcon::Download, "Firmware"),
        "rtc" => (MiniIcon::Clock, "RTC"),
        "watchdog" => (MiniIcon::Shield, "Watchdog"),
        "display" => (MiniIcon::Fullscreen, "Display"),
        "backlight" => (MiniIcon::Sun, "Backlight"),
        "gpu" => (MiniIcon::Cpu, "GPU"),
        "codec" => (MiniIcon::Film, "Codec"),
        "ext_display" => (MiniIcon::Cast, "Ext Disp"),
        "touch" => (MiniIcon::Hand, "Touch"),
        "keys" => (MiniIcon::Sliders, "Keys"),
        "pointer_kbd" => (MiniIcon::Keyboard, "HID/Kbd"),
        "haptics" => (MiniIcon::Vibrate, "Haptics"),
        "flashlight" => (MiniIcon::Flashlight, "Torch"),
        "notify_led" => (MiniIcon::BellRing, "LED"),
        "battery" => (MiniIcon::Battery, "Battery"),
        "charger" => (MiniIcon::Plug, "Charger"),
        "suspend" => (MiniIcon::Moon, "Suspend"),
        "cpufreq" => (MiniIcon::Cpu, "CPUfreq"),
        "thermal" => (MiniIcon::Thermometer, "Thermal"),
        "wifi" => (MiniIcon::Wifi, "Wi-Fi"),
        "bluetooth" => (MiniIcon::Bluetooth, "BT"),
        "modem" => (MiniIcon::Signal, "Modem"),
        "gnss" => (MiniIcon::Location, "GNSS"),
        "nfc" => (MiniIcon::Nfc, "NFC"),
        "usb_gadget" => (MiniIcon::Usb, "USB"),
        "ir_fm" => (MiniIcon::Radio, "IR / FM"),
        "audio" => (MiniIcon::Volume, "Audio"),
        "camera" => (MiniIcon::Camera, "Camera"),
        "sensor" => (MiniIcon::Rotate, "Gyro/Sens"),
        _ => (MiniIcon::Cpu, "Door"),
    }
}

fn nilai_ubin(
    id: &str,
    st: &DoorStatus,
    os: &MiniOs,
    bat: &Option<power::BatteryDetail>,
    temp_mc: Option<i32>,
    rad: &radio::RadioStatus,
    cams_len: usize,
    dev_warns: usize,
) -> String {
    match id {
        "battery" => bat
            .as_ref()
            .map(|b| format!("{}% {}V", b.capacity_pct, format_v(b.voltage_mv)))
            .unwrap_or_else(|| "No data".into()),
        "charger" => bat
            .as_ref()
            .map(|b| if b.usb_online { "USB ON".into() } else { "Unplugged".into() })
            .unwrap_or_else(|| "—".into()),
        "thermal" => temp_mc
            .map(|mc| format!("{:.1} °C", mc as f32 / 1000.0))
            .unwrap_or_else(|| "Absent".into()),
        "backlight" => os
            .hw
            .backlight
            .as_ref()
            .map(|bl| format!("{}%", bl.percent()))
            .unwrap_or_else(|| "Absent".into()),
        "flashlight" => {
            if matches!(st, DoorStatus::Ready(_)) {
                if os.hw.flashlight_on { "ON".into() } else { "OFF".into() }
            } else {
                "Absent".into()
            }
        }
        "wifi" => {
            if let Some(ssid) = &os.hw.wifi_connected_ssid {
                ssid.clone()
            } else if let Some((iface, _)) = rad.wifi_ifaces.first() {
                iface.clone()
            } else {
                ringkas_status(st)
            }
        }
        "modem" => {
            if !rad.modem_nodes.is_empty() {
                format!("{} node", rad.modem_nodes.len())
            } else {
                "Absent".into()
            }
        }
        "camera" => {
            if cams_len > 0 {
                format!("{cams_len} V4L2")
            } else {
                "Absent".into()
            }
        }
        "audio" => {
            if matches!(st, DoorStatus::Ready(_)) {
                if os.hw.muted { "Muted".into() } else { format!("{}%", os.hw.volume_pct) }
            } else {
                "Absent".into()
            }
        }
        "sensor" => {
            if matches!(st, DoorStatus::Ready(_)) {
                "IIO live".into()
            } else {
                "Need ADSP".into()
            }
        }
        "display" => format!("{}p {}", Board::global().device.ui_width, Board::global().device.display_backend),
        "gpu" => {
            let egl = &Board::global().device.egl;
            if !egl.is_empty() { egl.clone() } else { ringkas_status(st) }
        }
        "device" => {
            if dev_warns == 0 { "Valid".into() } else { format!("{dev_warns} warn") }
        }
        _ => ringkas_status(st),
    }
}

fn format_v(mv: i32) -> String {
    format!("{:.1}", mv as f32 / 1000.0)
}

fn ringkas_status(st: &DoorStatus) -> String {
    match st {
        DoorStatus::Ready(b) => (*b).into(),
        DoorStatus::Absent => "Absent".into(),
        DoorStatus::Degraded(m) => m.clone(),
    }
}

fn jalankan_uji(id: &str, st: &DoorStatus) -> HasilUji {
    match st {
        DoorStatus::Absent => HasilUji::Skip,
        DoorStatus::Degraded(_) => HasilUji::Fail,
        DoorStatus::Ready(_) => match id {
            "device" => {
                if Board::global().device.validate().is_empty() {
                    HasilUji::Pass
                } else {
                    HasilUji::Fail
                }
            }
            "battery" => {
                if power::read_battery_detail().is_some() {
                    HasilUji::Pass
                } else {
                    HasilUji::Fail
                }
            }
            "backlight" => {
                if power::detect_backlight().is_some() {
                    HasilUji::Pass
                } else {
                    HasilUji::Fail
                }
            }
            "thermal" => {
                if doors::max_thermal_mc().is_some() {
                    HasilUji::Pass
                } else {
                    HasilUji::Fail
                }
            }
            "flashlight" => {
                if os_hal::led::detect_flashlight().is_some() {
                    HasilUji::Pass
                } else {
                    HasilUji::Fail
                }
            }
            "camera" => {
                if !camera::list_cameras().is_empty() {
                    HasilUji::Pass
                } else {
                    HasilUji::Fail
                }
            }
            "audio" => {
                let a = audio::probe_audio();
                if a.has_speaker() || a.has_mic() || !a.cards.is_empty() {
                    HasilUji::Pass
                } else {
                    HasilUji::Fail
                }
            }
            "wifi" => {
                if radio::probe_radio().has_wifi() {
                    HasilUji::Pass
                } else {
                    HasilUji::Fail
                }
            }
            _ => HasilUji::Pass,
        },
    }
}

fn info_detail(id: &str, os: &MiniOs, status: &DoorStatus) -> (String, Vec<HardwareTombol>) {
    let mut btns = Vec::new();
    let info = match id {
        "device" => {
            let d = Board::global().device;
            let issues = d.validate();
            let v = if issues.is_empty() { "valid".to_string() } else { issues.join("; ") };
            format!("{} | width={} egl={} wifi={} | {}", d.name, d.ui_width, d.egl, d.wifi_driver, v)
        }
        "battery" | "charger" => match power::read_battery_detail() {
            Some(b) => format!(
                "{}% ({}) | {} mV | {} mA | in {} mA | USB={}",
                b.capacity_pct, b.status, b.voltage_mv, b.current_ma, b.input_ma,
                if b.usb_online { "ON" } else { "OFF" }
            ),
            None => "Node power_supply baterai tidak terbaca.".into(),
        },
        "thermal" => match doors::max_thermal_mc() {
            Some(mc) => format!("Suhu zona tertinggi: {:.1} °C", mc as f32 / 1000.0),
            None => "Zona thermal tidak tersedia.".into(),
        },
        "backlight" => {
            if matches!(status, DoorStatus::Ready(_)) {
                btns.push(HardwareTombol { kode: AKSI_BL_20 as f32, label: "20%".into(), aktif: os.prefs.brightness <= 25 });
                btns.push(HardwareTombol { kode: AKSI_BL_60 as f32, label: "60%".into(), aktif: (45..=75).contains(&os.prefs.brightness) });
                btns.push(HardwareTombol { kode: AKSI_BL_100 as f32, label: "100%".into(), aktif: os.prefs.brightness >= 95 });
            }
            match power::detect_backlight() {
                Some(bl) => format!("{} ({} / {}, {}%)", bl.name, bl.current, bl.max, bl.percent()),
                None => "Backlight tidak ditemukan.".into(),
            }
        }
        "flashlight" => {
            if matches!(status, DoorStatus::Ready(_)) {
                btns.push(HardwareTombol { kode: AKSI_TORCH_ON as f32, label: "ON".into(), aktif: os.hw.flashlight_on });
                btns.push(HardwareTombol { kode: AKSI_TORCH_OFF as f32, label: "OFF".into(), aktif: !os.hw.flashlight_on });
            }
            match os_hal::led::detect_flashlight() {
                Some(f) => format!("LED {} (max={})", f.name, f.max_brightness),
                None => "LED flashlight tidak ada.".into(),
            }
        }
        "wifi" => {
            if matches!(status, DoorStatus::Ready(_)) {
                btns.push(HardwareTombol { kode: AKSI_WIFI_SCAN as f32, label: "Scan".into(), aktif: false });
                btns.push(HardwareTombol { kode: AKSI_WIFI_ON as f32, label: "ON".into(), aktif: os.hw.wifi_enabled == Some(true) });
                btns.push(HardwareTombol { kode: AKSI_WIFI_OFF as f32, label: "OFF".into(), aktif: os.hw.wifi_enabled == Some(false) });
            }
            let r = radio::probe_radio();
            let iface = r.wifi_ifaces.first().map(|(n, st)| format!("{n} ({st})")).unwrap_or_else(|| "belum muncul".into());
            let ssid = os.hw.wifi_connected_ssid.as_deref().unwrap_or("-");
            let ip = os.hw.wifi_ip.as_deref().unwrap_or("-");
            format!("iface={iface} | SSID={ssid} | IP={ip} | drv={}", Board::global().device.wifi_driver)
        }
        "modem" => {
            let r = radio::probe_radio();
            if r.modem_nodes.is_empty() {
                "Node modem seluler (2G/3G/4G/5G) tidak ditemukan.".into()
            } else {
                format!("Node: {} | Protokol QMI/CCCI/MBIM belum terpasang.", r.modem_nodes.join(", "))
            }
        }
        "camera" => {
            let cams = camera::list_cameras();
            if cams.is_empty() {
                "Tidak ada node kamera V4L2.".into()
            } else {
                let list: Vec<String> = cams.iter().map(|c| format!("{} ({})", c.name, c.path)).collect();
                format!("{} | Capture ISP/HAL3 belum terpasang.", list.join(", "))
            }
        }
        "audio" => {
            if matches!(status, DoorStatus::Ready(_)) {
                btns.push(HardwareTombol { kode: AKSI_VOL_MUTE as f32, label: "Mute".into(), aktif: os.hw.muted });
                btns.push(HardwareTombol { kode: AKSI_VOL_50 as f32, label: "50%".into(), aktif: !os.hw.muted && (40..=60).contains(&os.hw.volume_pct) });
                btns.push(HardwareTombol { kode: AKSI_VOL_100 as f32, label: "100%".into(), aktif: !os.hw.muted && os.hw.volume_pct >= 90 });
            }
            let a = audio::probe_audio();
            let jack = match audio::headphone_jack_connected() {
                Some(true) => "tercolok",
                Some(false) => "lepas",
                None => "-",
            };
            format!("{} card, {} out, {} mic | Jack={jack}", a.cards.len(), a.playback_nodes.len(), a.capture_nodes.len())
        }
        "sensor" => {
            btns.push(HardwareTombol { kode: AKSI_GYRO_LIVE as f32, label: "Live View".into(), aktif: true });
            let s = sensor::read_sensors();
            let mut parts = Vec::new();
            if let Some(a) = s.accel { parts.push(format!("acc=({:.1},{:.1},{:.1})", a.x, a.y, a.z)); }
            if let Some(g) = s.gyro { parts.push(format!("gyr=({:.1},{:.1},{:.1})", g.x, g.y, g.z)); }
            if let Some(l) = s.light_lux { parts.push(format!("lux={:.0}", l)); }
            if let Some(p) = s.proximity { parts.push(format!("prox={:.1}", p)); }
            if let Some(m) = s.mag { parts.push(format!("mag=({:.1},{:.1},{:.1})", m.x, m.y, m.z)); }
            if let Some(h) = s.pressure_hpa { parts.push(format!("hPa={:.1}", h)); }
            if parts.is_empty() {
                "Gyro/Accel tidak ada di IIO Linux (IIO hanya ADC daya pm8937). Butuh backend ADSP/QMI Qualcomm.".into()
            } else {
                parts.join(" | ")
            }
        }
        "display" => {
            let d = Board::global().device;
            format!("backend={} | ui_width={} | pipes={}/{}", d.display_backend, d.ui_width, d.ui_pipe, d.app_pipe)
        }
        "gpu" => {
            let d = Board::global().device;
            format!("egl={} | nodes={} | sysfs={}", d.egl, d.gpu_nodes, if d.gpu_sysfs.is_empty() { "-" } else { &d.gpu_sysfs })
        }
        _ => match status {
            DoorStatus::Ready(backend) => format!("Aktif dengan backend '{backend}'."),
            DoorStatus::Absent => "Chip tidak hadir di perangkat ini atau dimatikan di device.toml.".into(),
            DoorStatus::Degraded(msg) => format!("Terdegradasi: {msg}"),
        },
    };
    (info, btns)
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::Hardware
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let board = Board::global();
        let need_refresh = {
            let s = os.simpanan::<State>();
            s.diukur.is_none() || s.pintu_cache.is_empty()
        };
        if need_refresh {
            let list = board.summary();
            let bat = power::read_battery_detail();
            let temp_mc = doors::max_thermal_mc();
            let rad = radio::probe_radio();
            let cams_len = camera::list_cameras().len();
            let dev_warns = board.device.validate().len();
            let s = os.simpanan::<State>();
            s.pintu_cache = list;
            s.bat_cache = bat;
            s.temp_cache = temp_mc;
            s.rad_cache = Some(rad);
            s.cams_cache = cams_len;
            s.dev_warns = dev_warns;
            s.diukur = Some(Instant::now());
        }

        let (tab, pilih_id, pintu_all, bat, temp_mc, rad, cams_len, dev_warns, uji_map, pernah_uji_semua) = {
            let s = os.simpanan::<State>();
            let rad = s.rad_cache.clone().unwrap_or_else(radio::probe_radio);
            (
                s.tab,
                s.pilih_id,
                s.pintu_cache.clone(),
                s.bat_cache.clone(),
                s.temp_cache,
                rad,
                s.cams_cache,
                s.dev_warns,
                s.uji_map.clone(),
                s.pernah_uji_semua,
            )
        };

        let (n_ok, n_abs, n_bad, lbl_ok, lbl_abs, lbl_bad) = if !uji_map.is_empty() && pernah_uji_semua {
            let p = pintu_all.iter().filter(|(id, _)| uji_map.get(id) == Some(&HasilUji::Pass)).count();
            let sk = pintu_all.iter().filter(|(id, _)| uji_map.get(id) == Some(&HasilUji::Skip)).count();
            let f = pintu_all.iter().filter(|(id, _)| uji_map.get(id) == Some(&HasilUji::Fail)).count();
            (p, sk, f, "PASS", "SKIP", "FAIL")
        } else {
            let r = pintu_all.iter().filter(|(_, st)| matches!(st, DoorStatus::Ready(_))).count();
            let a = pintu_all.iter().filter(|(_, st)| matches!(st, DoorStatus::Absent)).count();
            let d = pintu_all.iter().filter(|(_, st)| matches!(st, DoorStatus::Degraded(_))).count();
            (r, a, d, "Ready", "Absent", "Degraded")
        };

        let bat_text = match &bat {
            Some(b) => format!("BAT {}% · {} mV{}", b.capacity_pct, b.voltage_mv, if b.usb_online { " · USB" } else { "" }),
            None => "BAT —".into(),
        };
        let suhu_text = match temp_mc {
            Some(mc) => format!("Max {:.1} °C", mc as f32 / 1000.0),
            None => "Temp —".into(),
        };

        let target_kat = KATEGORI[tab.min(KATEGORI.len() - 1)];
        let filtered: Vec<(&'static str, DoorStatus)> = pintu_all
            .iter()
            .filter(|(id, _)| target_kat == "All" || kategori_pintu(id) == target_kat)
            .cloned()
            .collect();

        let pintu_rows: Vec<HardwarePintu> = filtered
            .iter()
            .enumerate()
            .map(|(i, (id, st))| {
                let (ikon, judul) = meta_ubin(id);
                let uji = uji_map.get(id).copied();
                let (ready, absent, degraded, badge) = match uji {
                    Some(HasilUji::Pass) => (true, false, false, "PASS"),
                    Some(HasilUji::Skip) => (false, true, false, "SKIP"),
                    Some(HasilUji::Fail) => (false, false, true, "FAIL"),
                    None => match st {
                        DoorStatus::Ready(_) => (true, false, false, "OK"),
                        DoorStatus::Absent => (false, true, false, "—"),
                        DoorStatus::Degraded(_) => (false, false, true, "!"),
                    },
                };
                HardwarePintu {
                    i: i as f32,
                    ikon,
                    judul: judul.into(),
                    nilai: nilai_ubin(id, st, os, &bat, temp_mc, &rad, cams_len, dev_warns),
                    badge: badge.into(),
                    ready,
                    absent,
                    degraded,
                    pilih: pilih_id == Some(*id),
                }
            })
            .collect();

        let selected = pilih_id.and_then(|pid| pintu_all.iter().find(|(id, _)| *id == pid));
        let (ada_detail, det_judul, det_status, det_info, tombol) = match selected {
            Some((id, st)) => {
                let (_, judul) = meta_ubin(id);
                let (info, btns) = info_detail(id, os, st);
                let st_label = match uji_map.get(id) {
                    Some(HasilUji::Pass) => format!("PASS · {}", st.label()),
                    Some(HasilUji::Skip) => format!("SKIP · {}", st.label()),
                    Some(HasilUji::Fail) => format!("FAIL · {}", st.label()),
                    None => st.label(),
                };
                (true, format!("{judul} ({id})"), st_label, info, btns)
            }
            None => (false, String::new(), String::new(), String::new(), Vec::new()),
        };

        let kaki = if ada_detail { DECK_AREA + DETAIL_H } else { DECK_AREA };
        let tinggi = (os.height as f32 / SKALA - HEADER_H - kaki).max(120.0);

        let data = HardwareData {
            subjudul: format!("{} · {n_ok}/34 {}", board.device.name, lbl_ok.to_lowercase()),
            jml_ready: n_ok.to_string(),
            jml_absent: n_abs.to_string(),
            jml_degraded: n_bad.to_string(),
            lbl_ready: lbl_ok.into(),
            lbl_absent: lbl_abs.into(),
            lbl_degraded: lbl_bad.into(),
            live_baterai: bat_text,
            live_suhu: suhu_text,
            tabs: KATEGORI
                .iter()
                .enumerate()
                .map(|(i, nama)| HardwareTabs { i: i as f32, nama: (*nama).into(), aktif: i == tab })
                .collect(),
            pintu: pintu_rows,
            tinggi,
            kaki,
            ada_detail,
            det_judul,
            det_status,
            det_info,
            tombol,
            label_tutup: if ada_detail { "Close".into() } else { "Back".into() },
        };
        os.pasang(bb, hardware(&data), (0.0, 1.0), Aksi::Hardware);
    }

    /// Data aktual disegarkan otomatis tiap 2 detik selama layar Hardware terbuka.
    fn tahan(&self, os: &mut MiniOs) -> bool {
        let s = os.simpanan::<State>();
        if s.diukur.is_none_or(|t| t.elapsed() < Duration::from_secs(2)) {
            return false;
        }
        s.diukur = None;
        true
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Hardware(a) = aksi else { return };
        match a {
            A::Tab(i) => {
                let s = os.simpanan::<State>();
                s.tab = (i as usize).min(KATEGORI.len() - 1);
                s.pilih_id = None;
            }
            A::Pilih(idx) => {
                let s = os.simpanan::<State>();
                let target_kat = KATEGORI[s.tab.min(KATEGORI.len() - 1)];
                let picked = s
                    .pintu_cache
                    .iter()
                    .filter(|(id, _)| target_kat == "All" || kategori_pintu(id) == target_kat)
                    .nth(idx as usize)
                    .map(|(id, _)| *id);
                s.pilih_id = if s.pilih_id == picked { None } else { picked };
            }
            A::Ujisatu => {
                let list = Board::global().summary();
                let s = os.simpanan::<State>();
                s.pintu_cache = list;
                s.diukur = Some(Instant::now());
                if let Some(pid) = s.pilih_id {
                    if let Some((_, st)) = s.pintu_cache.iter().find(|(id, _)| *id == pid) {
                        let res = jalankan_uji(pid, st);
                        s.uji_map.insert(pid, res);
                    }
                }
            }
            A::Ujisemua => {
                let list = Board::global().summary();
                let s = os.simpanan::<State>();
                s.pintu_cache = list;
                s.diukur = Some(Instant::now());
                s.uji_map.clear();
                for (id, st) in &s.pintu_cache {
                    s.uji_map.insert(id, jalankan_uji(id, st));
                }
                s.pernah_uji_semua = true;
            }
            A::Tutup => {
                if os.simpanan::<State>().pilih_id.is_some() {
                    os.simpanan::<State>().pilih_id = None;
                } else {
                    os.settings_page = SettingsPage::Root;
                }
            }
            A::Aksi(kode) => match kode {
                c if c == AKSI_TORCH_ON => os.send_hw(HwCommand::SetFlashlight(true)),
                c if c == AKSI_TORCH_OFF => os.send_hw(HwCommand::SetFlashlight(false)),
                c if c == AKSI_BL_20 => {
                    os.prefs.brightness = 20;
                    os.send_hw(HwCommand::SetBrightness(20));
                }
                c if c == AKSI_BL_60 => {
                    os.prefs.brightness = 60;
                    os.send_hw(HwCommand::SetBrightness(60));
                }
                c if c == AKSI_BL_100 => {
                    os.prefs.brightness = 100;
                    os.send_hw(HwCommand::SetBrightness(100));
                }
                c if c == AKSI_WIFI_SCAN => os.send_hw(HwCommand::ScanWifi),
                c if c == AKSI_WIFI_ON => os.send_hw(HwCommand::SetWifi(true)),
                c if c == AKSI_WIFI_OFF => os.send_hw(HwCommand::SetWifi(false)),
                c if c == AKSI_VOL_MUTE => os.send_hw(HwCommand::SetMute(true)),
                c if c == AKSI_VOL_50 => {
                    os.send_hw(HwCommand::SetMute(false));
                    os.send_hw(HwCommand::SetVolume(50));
                }
                c if c == AKSI_VOL_100 => {
                    os.send_hw(HwCommand::SetMute(false));
                    os.send_hw(HwCommand::SetVolume(100));
                }
                c if c == AKSI_GYRO_LIVE => {
                    os.settings_page = SettingsPage::Gyro;
                }
                _ => {}
            },
        }
    }

    fn kembali(&self, os: &mut MiniOs) -> bool {
        let s = os.simpanan::<State>();
        if s.pilih_id.is_some() {
            s.pilih_id = None;
        } else {
            os.settings_page = SettingsPage::Root;
        }
        true
    }

    fn di_dalam(&self, _os: &MiniOs) -> bool {
        true
    }

    fn tutup(&self, os: &mut MiniOs) {
        *os.simpanan::<State>() = State::default();
    }
}
