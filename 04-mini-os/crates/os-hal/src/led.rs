//! Deteksi dan kontrol LED flashlight / torch melalui `/sys/class/leds/*`.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlashlightInfo {
    pub name: String,
    pub path: PathBuf,
    pub max_brightness: u32,
}

/// Deteksi node LED flashlight / torch pertama yang tersedia secara otomatis.
pub fn detect_flashlight() -> Option<FlashlightInfo> {
    let entries = fs::read_dir("/sys/class/leds").ok()?;
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();

    for name in names {
        let lower = name.to_ascii_lowercase();
        if !(lower.contains("torch") || lower.contains("flash")) {
            continue;
        }
        let path = PathBuf::from("/sys/class/leds").join(&name);
        if !path.join("brightness").exists() {
            continue;
        }
        let max_brightness = read_u32(path.join("max_brightness")).unwrap_or(1).max(1);
        return Some(FlashlightInfo {
            name,
            path,
            max_brightness,
        });
    }
    None
}

/// Nyalakan atau matikan LED flashlight bila node tersedia.
pub fn set_flashlight(enabled: bool) -> Result<(), String> {
    let info = detect_flashlight().ok_or_else(|| "LED flashlight tidak ditemukan".to_string())?;
    let val = if enabled { info.max_brightness } else { 0 };
    fs::write(info.path.join("brightness"), val.to_string())
        .map_err(|e| format!("gagal set flashlight {}: {}", info.name, e))
}

/// Daftar LED notifikasi/status (non-torch, non-flash) di `/sys/class/leds/*`.
pub fn detect_notify_leds() -> Vec<String> {
    let Ok(entries) = fs::read_dir("/sys/class/leds") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for ent in entries.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let lower = name.to_ascii_lowercase();
        if lower.contains("torch") || lower.contains("flash") || lower.contains("vibrator") || lower.contains("backlight") {
            continue;
        }
        if ent.path().join("brightness").exists() {
            out.push(name);
        }
    }
    out.sort();
    out
}

/// Getarkan vibrator perangkat selama `duration_ms` milidetik (via `/sys/class/leds/vibrator`).
pub fn vibrate(duration_ms: u32) -> Result<(), String> {
    let base = Path::new("/sys/class/leds/vibrator");
    let dur = base.join("duration");
    let act = base.join("activate");
    if !dur.exists() || !act.exists() {
        return Err("node vibrator tidak ditemukan".to_string());
    }
    let clamped = duration_ms.clamp(10, 5000);
    fs::write(&dur, clamped.to_string()).map_err(|e| format!("gagal set duration: {e}"))?;
    fs::write(&act, "1").map_err(|e| format!("gagal aktifkan vibrator: {e}"))
}

fn read_u32(path: impl AsRef<Path>) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse::<u32>().ok()
}
