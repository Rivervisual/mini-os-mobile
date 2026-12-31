//! Probe read-only ringan untuk seluruh pintu hardware tambahan (0 thread, 0 polling).
//! Setiap fungsi mengembalikan `DoorStatus::Absent` bila chip/node tidak ada di HP fisik.

use std::fs;
use std::path::Path;

use crate::board::DoorStatus;
use crate::device::Device;

pub fn probe_rtc() -> DoorStatus {
    if Path::new("/dev/rtc0").exists() || Path::new("/sys/class/rtc/rtc0").exists() {
        DoorStatus::Ready("linux-rtc")
    } else {
        DoorStatus::Absent
    }
}

pub fn probe_watchdog() -> DoorStatus {
    if Path::new("/dev/watchdog").exists() || Path::new("/dev/watchdog0").exists() {
        DoorStatus::Ready("linux-watchdog")
    } else {
        DoorStatus::Absent
    }
}

pub fn probe_display(device: &Device) -> DoorStatus {
    if !device.has_feature("display") {
        return DoorStatus::Absent;
    }
    let has_fb = Path::new("/dev/fb0").exists() || Path::new("/dev/graphics/fb0").exists();
    let has_drm = Path::new("/dev/dri/card0").exists();
    match device.display_backend.as_str() {
        "mdp" if has_fb => DoorStatus::Ready("qcom-mdp5"),
        "hwc" if has_drm => DoorStatus::Ready("drm-hwc"),
        _ if has_drm => DoorStatus::Ready("linux-drm"),
        _ if has_fb => DoorStatus::Ready("linux-fb0"),
        _ => DoorStatus::Absent,
    }
}

pub fn probe_codec() -> DoorStatus {
    if Path::new("/var/lib/dockdroid/overlays/codec-overlay").is_dir() {
        return DoorStatus::Ready("vendor-codec-overlay");
    }
    if Path::new("/dev/video32").exists() || Path::new("/sys/class/video4linux/video32").exists() {
        return DoorStatus::Ready("v4l2-m2m");
    }
    DoorStatus::Absent
}

pub fn probe_ext_display() -> DoorStatus {
    let Ok(rd) = fs::read_dir("/sys/class/drm") else {
        return DoorStatus::Absent;
    };
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        if name.contains("HDMI") || name.contains("DP-") || name.contains("DisplayPort") {
            return DoorStatus::Ready("drm-connector");
        }
    }
    DoorStatus::Absent
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputSlotPresence {
    pub has_touch: bool,
    pub has_keys: bool,
    pub has_pointer_kbd: bool,
}

/// Klasifikasi nama perangkat input linux menjadi slot `touch`, `keys`, atau `pointer_kbd`.
pub fn classify_input_name(name: &str) -> (bool, bool, bool) {
    let n = name.to_ascii_lowercase();
    let is_touch = n.contains("touch") || n.contains("ft5") || n.contains("gt9") || n.contains("synaptics") || n.contains("goodix");
    let is_keys = n.contains("gpio-keys")
        || n.contains("pwrkey")
        || n.contains("button")
        || n.contains("key")
        || crate::soc::qcom::probe::is_keys_input(&n)
        || crate::soc::mtk::probe::is_keys_input(&n);
    let is_ptr_kbd = n.contains("mouse") || n.contains("trackpad") || n.contains("keyboard") || n.contains("hid");
    (is_touch, is_keys, is_ptr_kbd)
}

pub fn probe_input_slots() -> InputSlotPresence {
    let mut out = InputSlotPresence::default();
    let Ok(rd) = fs::read_dir("/sys/class/input") else {
        return out;
    };
    for ent in rd.flatten() {
        let fname = ent.file_name().to_string_lossy().to_string();
        if !fname.starts_with("event") {
            continue;
        }
        let dev_name = fs::read_to_string(ent.path().join("device/name")).unwrap_or_default();
        let (t, k, p) = classify_input_name(&dev_name);
        out.has_touch |= t;
        out.has_keys |= k;
        out.has_pointer_kbd |= p;
    }
    out
}

pub fn is_haptics_input_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.contains("haptic") || n.contains("vibrator") || n.contains("rumble")
}

pub fn probe_haptics() -> DoorStatus {
    if Path::new("/sys/class/leds/vibrator").exists() {
        return DoorStatus::Ready("leds-vibrator");
    }
    if Path::new("/sys/class/timed_output/vibrator").exists() {
        return DoorStatus::Ready("timed-output-vibrator");
    }
    if let Ok(rd) = fs::read_dir("/sys/class/input") {
        for ent in rd.flatten() {
            let fname = ent.file_name().to_string_lossy().to_string();
            if !fname.starts_with("event") {
                continue;
            }
            let dev_name = fs::read_to_string(ent.path().join("device/name")).unwrap_or_default();
            if is_haptics_input_name(&dev_name) {
                return DoorStatus::Ready("evdev-haptics");
            }
        }
    }
    DoorStatus::Absent
}

pub fn probe_suspend() -> DoorStatus {
    if Path::new("/sys/power/state").exists() {
        DoorStatus::Ready("linux-pm-state")
    } else {
        DoorStatus::Absent
    }
}

/// Parse nilai suhu millidegree Celsius (`mC`) dari sysfs `thermal_zone*/temp`.
pub fn parse_thermal_mc(raw: &str) -> Option<i32> {
    raw.trim().parse::<i32>().ok()
}

pub fn max_thermal_mc() -> Option<i32> {
    let rd = fs::read_dir("/sys/class/thermal").ok()?;
    let mut max_v: Option<i32> = None;
    for ent in rd.flatten() {
        let fname = ent.file_name().to_string_lossy().to_string();
        if !fname.starts_with("thermal_zone") {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(ent.path().join("temp")) {
            if let Some(v) = parse_thermal_mc(&raw) {
                max_v = Some(max_v.map_or(v, |cur| cur.max(v)));
            }
        }
    }
    max_v
}

pub fn probe_thermal() -> DoorStatus {
    if has_dir_entry_prefix("/sys/class/thermal", "thermal_zone") {
        DoorStatus::Ready("linux-thermal")
    } else {
        DoorStatus::Absent
    }
}

pub fn probe_gnss() -> DoorStatus {
    if has_dir_entry_prefix("/dev", "gnss") || Path::new("/sys/class/gnss").exists() {
        DoorStatus::Ready("linux-gnss")
    } else if crate::soc::mtk::probe::has_gnss_node() {
        DoorStatus::Ready("mtk-stpgps")
    } else {
        DoorStatus::Absent
    }
}

pub fn probe_nfc() -> DoorStatus {
    if Path::new("/dev/nq-nci").exists()
        || Path::new("/dev/pn544").exists()
        || has_dir_entry_prefix("/sys/class/nfc", "nfc")
    {
        DoorStatus::Ready("nfc-nci")
    } else {
        DoorStatus::Absent
    }
}

/// Cek ConfigFS USB Gadget di kedua path mount umum:
/// `/config/usb_gadget` (dipakai `os-init/src/usb_debug.rs`) dan `/sys/kernel/config/usb_gadget`,
/// atau fallback deteksi controller UDC (`/sys/class/udc/*`).
pub fn probe_usb_gadget() -> DoorStatus {
    if Path::new("/config/usb_gadget").exists() || Path::new("/sys/kernel/config/usb_gadget").exists() {
        DoorStatus::Ready("configfs-usb-gadget")
    } else if has_any_entry("/sys/class/udc") || Path::new("/sys/class/android_usb").exists() {
        DoorStatus::Ready("usb-udc")
    } else {
        DoorStatus::Absent
    }
}

pub fn probe_ir_fm() -> DoorStatus {
    let has_ir = has_dir_entry_prefix("/dev", "lirc") || Path::new("/sys/class/leds/infrared").exists();
    let has_fm = has_dir_entry_prefix("/dev", "radio")
        || has_dir_entry_prefix("/sys/class/video4linux", "radio")
        || crate::soc::mtk::probe::has_fm_node();
    match (has_ir, has_fm) {
        (true, true) => DoorStatus::Ready("ir+fm"),
        (true, false) => DoorStatus::Ready("ir"),
        (false, true) => DoorStatus::Ready("fm"),
        (false, false) => DoorStatus::Absent,
    }
}

fn has_any_entry(dir: &str) -> bool {
    fs::read_dir(dir).map(|mut rd| rd.next().is_some()).unwrap_or(false)
}

fn has_dir_entry_prefix(dir: &str, prefix: &str) -> bool {
    let Ok(rd) = fs::read_dir(dir) else {
        return false;
    };
    rd.flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_input_names_and_thermal() {
        assert_eq!(classify_input_name("ft5x06_ts"), (true, false, false));
        assert_eq!(classify_input_name("qpnp_pon"), (false, true, false));
        assert_eq!(classify_input_name("mtk-kpd"), (false, true, false));
        assert_eq!(classify_input_name("USB Optical Mouse"), (false, false, true));
        assert_eq!(parse_thermal_mc("42500\n"), Some(42500));
        assert_eq!(parse_thermal_mc("bad"), None);
        assert!(is_haptics_input_name("qti-haptics"));
        assert!(!is_haptics_input_name("fts_ts-mi8937"));
    }
}
