//! Pembacaan sensor MediaTek (`m_*_misc` / `SCP_nanoHub`).
//!
//! Catatan penting kernel MediaTek 4.14 (`begonia-q-oss`):
//! - `store_batch` meminta 4 parameter koma: `handle,flags,period_ns,max_latency_ns` (`0,0,20000000,0`).
//! - `SCP_nanoHub.c` membuang event jika `data_t->time_stamp <= raw_enable_time`, sehingga
//!   `batch`/`active` hanya boleh ditulis sekali per boot via `ensure_mtk_sensor_enabled()`.
//! - Jangan mengaktifkan `mag`/`als`/`ps`/`baro` tanpa reader kontinu karena buffer penuh
//!   (`input buffull`) akan menjatuhkan `currWp` di antrean `SCP_nanoHub` bersama.

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::Path;

use crate::sensor::{SensorSnapshot, Vec3};

/// Parse satu paket `struct sensor_event` (36 byte, packed) dari driver MediaTek `m_*_misc`.
pub fn parse_mtk_sensor_event(buf: &[u8]) -> Option<[i32; 3]> {
    if buf.len() < 24 || buf[9] != 0 {
        return None;
    }
    let x = i32::from_ne_bytes([buf[12], buf[13], buf[14], buf[15]]);
    let y = i32::from_ne_bytes([buf[16], buf[17], buf[18], buf[19]]);
    let z = i32::from_ne_bytes([buf[20], buf[21], buf[22], buf[23]]);
    Some([x, y, z])
}

#[cfg(unix)]
fn ensure_mtk_sensor_enabled(sys_dir: &str, prefix: &str, period_ns: u64) {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};

    static ENABLED: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    let set = ENABLED.get_or_init(|| Mutex::new(HashSet::new()));
    if let Ok(mut guard) = set.lock() {
        if guard.contains(prefix) {
            return;
        }
        let batch_path = format!("{sys_dir}/{prefix}batch");
        let active_path = format!("{sys_dir}/{prefix}active");
        let _ = fs::write(batch_path, format!("0,0,{period_ns},0"));
        let _ = fs::write(active_path, "1");
        guard.insert(prefix.to_string());
    }
}

#[cfg(unix)]
fn read_mtk_misc_vec3(dev: &str, sys_dir: &str, prefix: &str, scale: f32) -> Option<Vec3> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;

    if !Path::new(dev).exists() {
        return None;
    }
    ensure_mtk_sensor_enabled(sys_dir, prefix, 20_000_000);

    let mut f = fs::OpenOptions::new()
        .read(true)
        .custom_flags(0o4000 /* O_NONBLOCK */)
        .open(dev)
        .ok()?;
    let mut buf = [0u8; 36];
    for _ in 0..8 {
        match f.read(&mut buf) {
            Ok(n) if n >= 24 => {
                if let Some([x, y, z]) = parse_mtk_sensor_event(&buf[..n]) {
                    if x != 0 || y != 0 || z != 0 {
                        return Some(Vec3 {
                            x: x as f32 / scale,
                            y: y as f32 / scale,
                            z: z as f32 / scale,
                        });
                    }
                }
            }
            _ => break,
        }
    }
    None
}

#[cfg(unix)]
pub fn read_mtk_misc_snapshot() -> Option<SensorSnapshot> {
    let accel = read_mtk_misc_vec3("/dev/m_acc_misc", "/sys/class/sensor/m_acc_misc", "acc", 1000.0);
    let gyro = read_mtk_misc_vec3(
        "/dev/m_gyro_misc",
        "/sys/class/sensor/m_gyro_misc",
        "gyro",
        1_000_000.0,
    );
    if accel.is_none() && gyro.is_none() {
        return None;
    }
    Some(SensorSnapshot {
        accel,
        gyro,
        mag: None,
        light_lux: None,
        proximity: None,
        pressure_hpa: None,
    })
}

#[cfg(not(unix))]
pub fn read_mtk_misc_snapshot() -> Option<SensorSnapshot> {
    None
}

#[cfg(unix)]
fn drain_mtk_misc(file: &mut std::fs::File, scale: f32) -> Option<Vec3> {
    use std::io::Read;
    let mut buf = [0u8; 36 * 8];
    let mut latest = None;
    for _ in 0..8 {
        match file.read(&mut buf) {
            Ok(n) if n >= 24 => {
                for chunk in buf[..n].chunks(36) {
                    if chunk.len() >= 24 {
                        if let Some([x, y, z]) = parse_mtk_sensor_event(chunk) {
                            latest = Some(Vec3 {
                                x: x as f32 / scale,
                                y: y as f32 / scale,
                                z: z as f32 / scale,
                            });
                        }
                    }
                }
            }
            _ => break,
        }
    }
    latest
}

/// Stream kontinu accelerometer & gyroscope MediaTek dari `/dev/m_acc_misc` dan `/dev/m_gyro_misc`.
/// Mengembalikan `false` jika node tidak ada atau tidak dapat dibuka.
#[cfg(unix)]
pub fn stream_mtk_accel_gyro(
    rate_hz: u32,
    mut on_sample: impl FnMut(Option<Vec3>, Option<Vec3>) -> bool,
) -> bool {
    use std::os::unix::fs::OpenOptionsExt;
    use std::time::Duration;

    let has_acc = Path::new("/dev/m_acc_misc").exists();
    let has_gyro = Path::new("/dev/m_gyro_misc").exists();
    if !has_acc && !has_gyro {
        return false;
    }

    let hz = rate_hz.clamp(10, 100);
    let period_ns = 1_000_000_000u64 / hz as u64;

    let mut acc_f = if has_acc {
        ensure_mtk_sensor_enabled("/sys/class/sensor/m_acc_misc", "acc", period_ns);
        fs::OpenOptions::new()
            .read(true)
            .custom_flags(0o4000 /* O_NONBLOCK */)
            .open("/dev/m_acc_misc")
            .ok()
    } else {
        None
    };

    let mut gyro_f = if has_gyro {
        ensure_mtk_sensor_enabled("/sys/class/sensor/m_gyro_misc", "gyro", period_ns);
        fs::OpenOptions::new()
            .read(true)
            .custom_flags(0o4000 /* O_NONBLOCK */)
            .open("/dev/m_gyro_misc")
            .ok()
    } else {
        None
    };

    if acc_f.is_none() && gyro_f.is_none() {
        return false;
    }

    let sleep_dur = Duration::from_millis((1000 / hz).clamp(10, 50) as u64);
    loop {
        let accel = acc_f.as_mut().and_then(|f| drain_mtk_misc(f, 1000.0));
        let gyro = gyro_f.as_mut().and_then(|f| drain_mtk_misc(f, 1_000_000.0));
        if accel.is_some() || gyro.is_some() {
            if !on_sample(accel, gyro) {
                break;
            }
        } else if !on_sample(None, None) {
            break;
        }
        std::thread::sleep(sleep_dur);
    }
    true
}

#[cfg(not(unix))]
pub fn stream_mtk_accel_gyro(
    _rate_hz: u32,
    _on_sample: impl FnMut(Option<Vec3>, Option<Vec3>) -> bool,
) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_mtk_sensor_event() {
        let mut buf = [0u8; 36];
        buf[9] = 0; // DATA_ACTION
        buf[12..16].copy_from_slice(&541i32.to_ne_bytes());
        buf[16..20].copy_from_slice(&(-596i32).to_ne_bytes());
        buf[20..24].copy_from_slice(&10190i32.to_ne_bytes());
        assert_eq!(parse_mtk_sensor_event(&buf), Some([541, -596, 10190]));
        buf[9] = 1; // FLUSH_ACTION
        assert_eq!(parse_mtk_sensor_event(&buf), None);
    }
}
