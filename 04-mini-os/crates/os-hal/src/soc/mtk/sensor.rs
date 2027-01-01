//! Pembacaan sensor MediaTek (`m_*_misc` / `SCP_nanoHub`).
//!
//! Desain single-owner untuk kernel MediaTek 4.14 (`begonia-q-oss`):
//! - `store_batch` meminta 4 parameter koma: `handle,flags,period_ns,max_latency_ns` (`0,0,20000000,0`).
//! - `SCP_nanoHub.c` membuang event jika `data_t->time_stamp <= raw_enable_time`, sehingga
//!   `batch`/`active` hanya boleh ditulis **sekali per boot** (tidak pernah di-`0`kan ulang).
//! - Setiap node (`/dev/m_acc_misc`, `/dev/m_gyro_misc`) hanya dibuka & dibaca oleh **1 thread
//!   background tunggal** menggunakan **blocking `read()`** (bukan busy-loop), sehingga:
//!   1. Tidak ada dua reader berebut fd / mencuri sampel UI.
//!   2. Buffer kernel selalu terkuras (`0` `input buffull` / `0` `dropped currWp`) saat idle.
//!   3. UI (`read_mtk_misc_snapshot` / `stream_mtk_accel_gyro`) hanya membaca cache `LatestState`.
//! - Jangan mengaktifkan `mag`/`als`/`ps`/`baro` tanpa reader kontinu.

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::Path;
#[cfg(unix)]
use std::sync::{Mutex, OnceLock};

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

/// Format payload `store_batch` MediaTek 4.14 (wajib 4 parameter koma).
pub fn format_mtk_batch_param(period_ns: u64) -> String {
    format!("0,0,{period_ns},0")
}

#[cfg(unix)]
#[derive(Default, Clone, Copy)]
struct LatestState {
    accel: Option<Vec3>,
    gyro: Option<Vec3>,
}

#[cfg(unix)]
fn latest_state() -> &'static Mutex<LatestState> {
    static STATE: OnceLock<Mutex<LatestState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(LatestState::default()))
}

#[cfg(unix)]
fn spawn_blocking_reader(dev: &'static str, sys_dir: &'static str, prefix: &'static str, scale: f32, is_accel: bool) {
    use std::io::Read;

    if !Path::new(dev).exists() {
        return;
    }
    let batch_path = format!("{sys_dir}/{prefix}batch");
    let active_path = format!("{sys_dir}/{prefix}active");
    let _ = fs::write(batch_path, format_mtk_batch_param(20_000_000));
    let _ = fs::write(active_path, "1");

    let Ok(mut f) = fs::OpenOptions::new().read(true).open(dev) else {
        return;
    };

    let _ = std::thread::Builder::new()
        .name(format!("mtk-{prefix}-rdr"))
        .spawn(move || {
            let mut buf = [0u8; 36 * 8];
            loop {
                match f.read(&mut buf) {
                    Ok(n) if n >= 24 => {
                        for chunk in buf[..n].chunks(36) {
                            if chunk.len() >= 24 {
                                if let Some([x, y, z]) = parse_mtk_sensor_event(chunk) {
                                    if x != 0 || y != 0 || z != 0 {
                                        let v = Vec3 {
                                            x: x as f32 / scale,
                                            y: y as f32 / scale,
                                            z: z as f32 / scale,
                                        };
                                        if let Ok(mut st) = latest_state().lock() {
                                            if is_accel {
                                                st.accel = Some(v);
                                            } else {
                                                st.gyro = Some(v);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Ok(_) => {
                        std::thread::sleep(std::time::Duration::from_millis(50));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => {
                        // Hindari busy-loop jika driver mengembalikan error berulang.
                        std::thread::sleep(std::time::Duration::from_millis(100));
                    }
                }
            }
        });
}

/// Pastikan single-owner reader untuk `acc` dan `gyro` aktif tepat **sekali per boot**.
#[cfg(unix)]
fn ensure_mtk_readers_started() -> bool {
    static STARTED: OnceLock<bool> = OnceLock::new();
    *STARTED.get_or_init(|| {
        let has_acc = Path::new("/dev/m_acc_misc").exists();
        let has_gyro = Path::new("/dev/m_gyro_misc").exists();
        if !has_acc && !has_gyro {
            return false;
        }
        if has_acc {
            spawn_blocking_reader(
                "/dev/m_acc_misc",
                "/sys/class/sensor/m_acc_misc",
                "acc",
                1000.0,
                true,
            );
        }
        if has_gyro {
            spawn_blocking_reader(
                "/dev/m_gyro_misc",
                "/sys/class/sensor/m_gyro_misc",
                "gyro",
                1_000_000.0,
                false,
            );
        }
        true
    })
}

#[cfg(unix)]
pub fn read_mtk_misc_snapshot() -> Option<SensorSnapshot> {
    if !ensure_mtk_readers_started() {
        return None;
    }
    let st = *latest_state().lock().ok()?;
    if st.accel.is_none() && st.gyro.is_none() {
        return None;
    }
    Some(SensorSnapshot {
        accel: st.accel,
        gyro: st.gyro,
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

/// Stream kontinu accelerometer & gyroscope MediaTek dari cache single-owner reader.
/// Mengembalikan `false` jika node tidak ada.
#[cfg(unix)]
pub fn stream_mtk_accel_gyro(
    rate_hz: u32,
    mut on_sample: impl FnMut(Option<Vec3>, Option<Vec3>) -> bool,
) -> bool {
    use std::time::Duration;

    if !ensure_mtk_readers_started() {
        return false;
    }

    let hz = rate_hz.clamp(10, 100);
    let sleep_dur = Duration::from_millis((1000 / hz).clamp(10, 50) as u64);
    loop {
        let st = latest_state().lock().map(|g| *g).unwrap_or_default();
        if !on_sample(st.accel, st.gyro) {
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

    #[test]
    fn test_format_mtk_batch_param() {
        assert_eq!(format_mtk_batch_param(20_000_000), "0,0,20000000,0");
    }
}
