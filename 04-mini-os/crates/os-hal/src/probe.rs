//! Universal hardware auto-discovery untuk OS Rust (tanpa hardcode vendor).
//! Memindai `/sys`, `/dev`, dan `/proc` agar berjalan otomatis di Xiaomi, Samsung,
//! maupun QEMU x86_64/aarch64.

use std::fs;
use std::path::Path;

/// Kategori perangkat keras yang ditemukan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HwKind {
    Display,
    Gpu,
    Backlight,
    Camera,
    Audio,
    Sensor,
    Input,
    Wifi,
    Bluetooth,
    Modem,
    Battery,
}

impl HwKind {
    pub fn label(self) -> &'static str {
        match self {
            HwKind::Display => "Display",
            HwKind::Gpu => "GPU",
            HwKind::Backlight => "Backlight",
            HwKind::Camera => "Camera",
            HwKind::Audio => "Audio",
            HwKind::Sensor => "Sensor",
            HwKind::Input => "Input",
            HwKind::Wifi => "Wi-Fi",
            HwKind::Bluetooth => "Bluetooth",
            HwKind::Modem => "Modem",
            HwKind::Battery => "Battery",
        }
    }
}

/// Satu perangkat keras yang terdeteksi secara dinamis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HwItem {
    pub kind: HwKind,
    pub name: String,
    pub path: String,
    pub detail: String,
}

/// Identitas perangkat / board tempat OS berjalan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceProfile {
    pub model: String,
    pub compatible: String,
    pub arch: &'static str,
}

impl DeviceProfile {
    pub fn detect() -> Self {
        let model = read_trimmed("/proc/device-tree/model")
            .or_else(|| read_trimmed("/sys/class/dmi/id/product_name"))
            .unwrap_or_else(|| "unknown-device".to_string());
        let compatible = read_trimmed("/proc/device-tree/compatible")
            .or_else(|| read_trimmed("/sys/class/dmi/id/sys_vendor"))
            .unwrap_or_else(|| "unknown".to_string());
        Self {
            model,
            compatible,
            arch: std::env::consts::ARCH,
        }
    }
}

/// Inventaris hardware hasil auto-discovery.
#[derive(Debug, Clone)]
pub struct HwInventory {
    pub profile: DeviceProfile,
    pub items: Vec<HwItem>,
}

impl HwInventory {
    /// Pindai seluruh subsystem hardware standar Linux.
    pub fn scan() -> Self {
        let mut items = Vec::new();
        scan_dev_prefix("/dev", "fb", HwKind::Display, &mut items);
        scan_dev_prefix("/dev/dri", "card", HwKind::Gpu, &mut items);
        scan_dev_prefix("/dev/dri", "renderD", HwKind::Gpu, &mut items);
        if Path::new("/dev/kgsl-3d0").exists() {
            items.push(HwItem {
                kind: HwKind::Gpu,
                name: "kgsl-3d0".into(),
                path: "/dev/kgsl-3d0".into(),
                detail: "Qualcomm Adreno vendor node".into(),
            });
        }
        scan_sys_names("/sys/class/backlight", HwKind::Backlight, &mut items);
        scan_dev_prefix("/dev", "video", HwKind::Camera, &mut items);
        scan_dev_prefix("/dev", "media", HwKind::Camera, &mut items);
        scan_audio(&mut items);
        scan_iio_sensors(&mut items);
        scan_input_devices(&mut items);
        scan_net_and_radio(&mut items);
        scan_batteries(&mut items);

        Self {
            profile: DeviceProfile::detect(),
            items,
        }
    }

    pub fn count(&self, kind: HwKind) -> usize {
        self.items.iter().filter(|i| i.kind == kind).count()
    }

    pub fn has(&self, kind: HwKind) -> bool {
        self.items.iter().any(|i| i.kind == kind)
    }

    /// Ringkasan teks rapi untuk log boot / shell CLI.
    pub fn format_report(&self) -> String {
        let mut out = format!(
            "Device: {} ({}) arch={}\nFound {} hardware node(s):\n",
            self.profile.model,
            self.profile.compatible,
            self.profile.arch,
            self.items.len()
        );
        for item in &self.items {
            if item.detail.is_empty() {
                out.push_str(&format!(
                    "  [{:<9}] {} -> {}\n",
                    item.kind.label(),
                    item.name,
                    item.path
                ));
            } else {
                out.push_str(&format!(
                    "  [{:<9}] {} -> {} ({})\n",
                    item.kind.label(),
                    item.name,
                    item.path,
                    item.detail
                ));
            }
        }
        out
    }
}

/// Klasifikasi nama interface jaringan menjadi Wi-Fi / Modem bila sesuai.
pub fn classify_net_iface(iface: &str, has_phy80211: bool) -> Option<HwKind> {
    if has_phy80211 || iface.starts_with("wlan") || iface.starts_with("wlp") {
        Some(HwKind::Wifi)
    } else if iface.starts_with("rmnet")
        || iface.starts_with("wwan")
        || iface.starts_with("ccmni")
        || iface.starts_with("pdp")
    {
        Some(HwKind::Modem)
    } else {
        None
    }
}

/// Parse daftar kartu suara dari `/proc/asound/cards`.
pub fn parse_asound_cards(raw: &str) -> Vec<String> {
    raw.lines()
        .filter_map(|line| {
            let t = line.trim();
            if t.is_empty() || t.contains("no soundcards") || !t.as_bytes()[0].is_ascii_digit() {
                return None;
            }
            Some(t.to_string())
        })
        .collect()
}

fn read_trimmed(path: impl AsRef<Path>) -> Option<String> {
    let raw = fs::read(path).ok()?;
    let cleaned = String::from_utf8_lossy(&raw)
        .replace('\0', " ")
        .trim()
        .to_string();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

fn sorted_dir_entries(dir: impl AsRef<Path>) -> Vec<String> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

fn scan_dev_prefix(dir: &str, prefix: &str, kind: HwKind, out: &mut Vec<HwItem>) {
    for name in sorted_dir_entries(dir) {
        if name.starts_with(prefix) {
            out.push(HwItem {
                kind,
                name: name.clone(),
                path: format!("{dir}/{name}"),
                detail: String::new(),
            });
        }
    }
}

fn scan_sys_names(dir: &str, kind: HwKind, out: &mut Vec<HwItem>) {
    for name in sorted_dir_entries(dir) {
        out.push(HwItem {
            kind,
            name: name.clone(),
            path: format!("{dir}/{name}"),
            detail: String::new(),
        });
    }
}

fn scan_audio(out: &mut Vec<HwItem>) {
    if let Ok(raw) = fs::read_to_string("/proc/asound/cards") {
        for card in parse_asound_cards(&raw) {
            out.push(HwItem {
                kind: HwKind::Audio,
                name: card,
                path: "/proc/asound/cards".into(),
                detail: "ALSA card".into(),
            });
        }
    }
    for name in sorted_dir_entries("/dev/snd") {
        if name.starts_with("pcm") {
            out.push(HwItem {
                kind: HwKind::Audio,
                name: name.clone(),
                path: format!("/dev/snd/{name}"),
                detail: "PCM".into(),
            });
        }
    }
}

fn scan_iio_sensors(out: &mut Vec<HwItem>) {
    for name in sorted_dir_entries("/sys/bus/iio/devices") {
        if !name.starts_with("iio:device") {
            continue;
        }
        let base = format!("/sys/bus/iio/devices/{name}");
        let sensor_name = read_trimmed(format!("{base}/name")).unwrap_or_else(|| name.clone());
        out.push(HwItem {
            kind: HwKind::Sensor,
            name: sensor_name,
            path: base,
            detail: "IIO".into(),
        });
    }
}

fn scan_input_devices(out: &mut Vec<HwItem>) {
    for name in sorted_dir_entries("/sys/class/input") {
        if !name.starts_with("event") {
            continue;
        }
        let dev_name = read_trimmed(format!("/sys/class/input/{name}/device/name"))
            .unwrap_or_else(|| name.clone());
        out.push(HwItem {
            kind: HwKind::Input,
            name: dev_name,
            path: format!("/dev/input/{name}"),
            detail: String::new(),
        });
    }
}

fn scan_net_and_radio(out: &mut Vec<HwItem>) {
    for iface in sorted_dir_entries("/sys/class/net") {
        let has_phy = Path::new(&format!("/sys/class/net/{iface}/phy80211")).exists();
        if let Some(kind) = classify_net_iface(&iface, has_phy) {
            out.push(HwItem {
                kind,
                name: iface.clone(),
                path: format!("/sys/class/net/{iface}"),
                detail: String::new(),
            });
        }
    }
    scan_sys_names("/sys/class/bluetooth", HwKind::Bluetooth, out);
    scan_dev_prefix("/dev", "smd", HwKind::Modem, out);
    scan_dev_prefix("/dev", "cdc-wdm", HwKind::Modem, out);
}

fn scan_batteries(out: &mut Vec<HwItem>) {
    for name in sorted_dir_entries("/sys/class/power_supply") {
        let base = format!("/sys/class/power_supply/{name}");
        let typ = read_trimmed(format!("{base}/type")).unwrap_or_default();
        if !typ.eq_ignore_ascii_case("battery") {
            continue;
        }
        let cap = read_trimmed(format!("{base}/capacity")).unwrap_or_else(|| "?".into());
        let status = read_trimmed(format!("{base}/status")).unwrap_or_else(|| "?".into());
        out.push(HwItem {
            kind: HwKind::Battery,
            name,
            path: base,
            detail: format!("{cap}%, {status}"),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_net_iface() {
        assert_eq!(classify_net_iface("wlan0", false), Some(HwKind::Wifi));
        assert_eq!(classify_net_iface("wlp2s0", false), Some(HwKind::Wifi));
        assert_eq!(classify_net_iface("phy0", true), Some(HwKind::Wifi));
        assert_eq!(classify_net_iface("rmnet_data0", false), Some(HwKind::Modem));
        assert_eq!(classify_net_iface("ccmni0", false), Some(HwKind::Modem));
        assert_eq!(classify_net_iface("wwan0", false), Some(HwKind::Modem));
        assert_eq!(classify_net_iface("eth0", false), None);
        assert_eq!(classify_net_iface("lo", false), None);
    }

    #[test]
    fn test_parse_asound_cards() {
        let sample = " 0 [MSM8952        ]: msm8952-snd-car - msm8952-snd-card\n                      msm8952-snd-card\n";
        let cards = parse_asound_cards(sample);
        assert_eq!(cards.len(), 1);
        assert!(cards[0].contains("MSM8952"));
        assert!(parse_asound_cards("--- no soundcards ---\n").is_empty());
    }
}
