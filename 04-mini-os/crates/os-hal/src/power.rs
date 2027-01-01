//! Kontrol daya, baterai, dan backlight layar lewat sysfs standar Linux.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatteryStatus {
    pub name: String,
    pub capacity_pct: u8,
    pub status: String,
    pub charging: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatteryDetail {
    pub name: String,
    pub capacity_pct: u8,
    pub voltage_mv: i32,
    pub current_ma: i32,
    pub input_ma: i32,
    pub status: String,
    pub charging: bool,
    pub usb_online: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BacklightInfo {
    pub name: String,
    pub path: PathBuf,
    pub current: u32,
    pub max: u32,
}

impl BacklightInfo {
    pub fn percent(&self) -> u8 {
        if self.max == 0 {
            return 0;
        }
        ((self.current as u64 * 100) / self.max as u64).min(100) as u8
    }
}

/// Baca detail lengkap baterai & status USB charger dari `/sys/class/power_supply/*`.
pub fn read_battery_detail() -> Option<BatteryDetail> {
    let entries = fs::read_dir("/sys/class/power_supply").ok()?;
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();

    let usb_online = read_str("/sys/class/power_supply/usb/online")
        .map(|s| s == "1")
        .unwrap_or(false);

    for name in names {
        let base = Path::new("/sys/class/power_supply").join(&name);
        let typ = read_str(base.join("type")).unwrap_or_default();
        if !typ.eq_ignore_ascii_case("battery") {
            continue;
        }
        let raw_cap = read_str(base.join("capacity"))
            .and_then(|s| parse_capacity_pct(&s))
            .unwrap_or(0);
        let capacity_pct = if raw_cap > 0 {
            raw_cap
        } else {
            fallback_capacity_pct(&base)
        };
        let voltage_mv = (read_i64(base.join("voltage_now")) / 1000) as i32;
        let current_ma = (read_i64(base.join("current_now")) / 1000) as i32;
        let input_ma = (read_i64(base.join("input_current_now")) / 1000) as i32;
        let status = read_str(base.join("status")).unwrap_or_else(|| "Unknown".into());
        let charging =
            status.eq_ignore_ascii_case("charging") || status.eq_ignore_ascii_case("full");
        return Some(BatteryDetail {
            name,
            capacity_pct,
            voltage_mv,
            current_ma,
            input_ma,
            status,
            charging,
            usb_online,
        });
    }
    None
}

/// Cek cepat apakah charger/USB sedang menyuplai daya atau baterai berstatus `Charging`.
pub fn is_charger_connected() -> bool {
    let usb_online = read_str("/sys/class/power_supply/usb/online")
        .map(|s| s == "1")
        .unwrap_or(false);
    let bat_charging = read_str("/sys/class/power_supply/battery/status")
        .map(|s| s.eq_ignore_ascii_case("Charging"))
        .unwrap_or(false);
    usb_online || bat_charging
}

/// Atur batas arus USB SDP (`current_max` & `sdp_current_max`) dalam mikroampere.
pub fn set_usb_current_limit_ua(ua: u64) {
    let v = ua.to_string();
    let _ = fs::write("/sys/class/power_supply/usb/current_max", &v);
    let _ = fs::write("/sys/class/power_supply/usb/sdp_current_max", &v);
}

fn read_i64(path: impl AsRef<Path>) -> i64 {
    read_str(path)
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0)
}

/// Baca status baterai pertama yang tersedia di `/sys/class/power_supply/*`.
pub fn read_battery() -> Option<BatteryStatus> {
    let d = read_battery_detail()?;
    Some(BatteryStatus {
        name: d.name,
        capacity_pct: d.capacity_pct,
        status: d.status,
        charging: d.charging,
    })
}

/// Deteksi backlight layar pertama di `/sys/class/backlight/*`,
/// dengan fallback `/sys/class/leds/lcd-backlight` (kernel Android Qualcomm 4.19).
pub fn detect_backlight() -> Option<BacklightInfo> {
    if let Some(info) = detect_backlight_in_dir("/sys/class/backlight", false) {
        return Some(info);
    }
    detect_backlight_in_dir("/sys/class/leds", true)
}

fn detect_backlight_in_dir(dir: &str, filter_backlight_name: bool) -> Option<BacklightInfo> {
    let entries = fs::read_dir(dir).ok()?;
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| !filter_backlight_name || n.to_ascii_lowercase().contains("backlight"))
        .collect();
    names.sort();

    for name in names {
        let path = PathBuf::from(dir).join(&name);
        let Some(current) = read_str(path.join("brightness")).and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let Some(max) = read_str(path.join("max_brightness")).and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        if max > 0 {
            return Some(BacklightInfo {
                name,
                path,
                current,
                max,
            });
        }
    }
    None
}

/// Hitung nilai raw brightness dari persentase `0..=100`.
pub fn pct_to_raw_brightness(pct: u8, max: u32) -> u32 {
    let clamped = pct.min(100) as u64;
    ((clamped * max as u64) / 100) as u32
}

/// Atur kecerahan layar (0–100%) melalui `/sys/class/backlight/*/brightness`.
pub fn set_brightness_pct(pct: u8) -> Result<u32, String> {
    let bl = detect_backlight().ok_or_else(|| "backlight tidak ditemukan".to_string())?;
    let raw = pct_to_raw_brightness(pct, bl.max);
    fs::write(bl.path.join("brightness"), raw.to_string())
        .map_err(|e| format!("gagal set brightness {}: {}", bl.name, e))?;
    Ok(raw)
}

fn fallback_capacity_pct(base: &Path) -> u8 {
    let bms = Path::new("/sys/class/power_supply/bms");
    let raw_bms = read_str(bms.join("capacity_raw"))
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let charge_counter = read_str(base.join("charge_counter"))
        .or_else(|| read_str(bms.join("charge_counter")))
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let charge_full = read_str(base.join("charge_full"))
        .or_else(|| read_str(bms.join("charge_full")))
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let pct = compute_fallback_pct(raw_bms, charge_counter, charge_full);
    if pct > 0 {
        return pct;
    }
    let voltage_mv = (read_i64(base.join("voltage_now")) / 1000) as i32;
    if voltage_mv > 0 {
        return (((voltage_mv - 3400) * 100) / (4350 - 3400)).clamp(0, 100) as u8;
    }
    0
}

/// Parse `/sys/class/power_supply/*/capacity`; nilai negatif (mis. `-1` MTK tanpa `fuelgauged`)
/// atau tidak valid mengembalikan `None` agar pemanggil jatuh ke `fallback_capacity_pct()`.
pub fn parse_capacity_pct(raw: &str) -> Option<u8> {
    let v = raw.trim().parse::<i32>().ok()?;
    if v <= 0 {
        None
    } else {
        Some(v.min(100) as u8)
    }
}

/// Hitung persen baterai dari `bms/capacity_raw` (0.01%) atau rasio `charge_counter / charge_full`.
pub fn compute_fallback_pct(bms_capacity_raw: u64, charge_counter: u64, charge_full: u64) -> u8 {
    if bms_capacity_raw > 0 && bms_capacity_raw <= 10_000 {
        return ((bms_capacity_raw + 50) / 100).min(100) as u8;
    }
    if charge_counter > 0 && charge_full > 0 {
        return ((charge_counter.saturating_mul(100)) / charge_full).min(100) as u8;
    }
    0
}

fn read_str(path: impl AsRef<Path>) -> Option<String> {
    let s = fs::read_to_string(path).ok()?;
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brightness_math() {
        assert_eq!(pct_to_raw_brightness(0, 255), 0);
        assert_eq!(pct_to_raw_brightness(50, 255), 127);
        assert_eq!(pct_to_raw_brightness(100, 255), 255);
        assert_eq!(pct_to_raw_brightness(150, 255), 255);
    }

    #[test]
    fn test_backlight_percent() {
        let bl = BacklightInfo {
            name: "panel0".into(),
            path: PathBuf::from("/sys/class/backlight/panel0"),
            current: 128,
            max: 255,
        };
        assert_eq!(bl.percent(), 50);
    }

    #[test]
    fn test_fallback_capacity_math() {
        assert_eq!(compute_fallback_pct(375, 137_250, 4_197_000), 4);
        assert_eq!(compute_fallback_pct(0, 137_250, 4_197_000), 3);
        assert_eq!(compute_fallback_pct(0, 0, 0), 0);
        assert_eq!(compute_fallback_pct(10_000, 0, 0), 100);
    }

    #[test]
    fn test_parse_capacity_mtk_negative() {
        assert_eq!(parse_capacity_pct("-1"), None);
        assert_eq!(parse_capacity_pct("0"), None);
        assert_eq!(parse_capacity_pct("83\n"), Some(83));
        assert_eq!(parse_capacity_pct("105"), Some(100));
    }
}
