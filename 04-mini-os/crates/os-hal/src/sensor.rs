//! Pembacaan sensor IIO (Accelerometer, Gyroscope, Light, Proximity) universal.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Portrait,
    PortraitInverted,
    LandscapeLeft,
    LandscapeRight,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SensorSnapshot {
    pub accel: Option<Vec3>,
    pub gyro: Option<Vec3>,
    pub mag: Option<Vec3>,
    pub pressure_hpa: Option<f32>,
    pub light_lux: Option<f32>,
    pub proximity: Option<f32>,
}

/// Baca seluruh sensor IIO yang tersedia di `/sys/bus/iio/devices/*`.
pub fn read_sensors() -> SensorSnapshot {
    let mut snap = SensorSnapshot::default();
    let Ok(entries) = fs::read_dir("/sys/bus/iio/devices") else {
        return crate::sensor_qrtr::read_qrtr_snapshot().unwrap_or(snap);
    };

    for ent in entries.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        if !name.starts_with("iio:device") {
            continue;
        }
        let base = ent.path();
        if snap.accel.is_none() {
            snap.accel = read_vec3(&base, "in_accel");
        }
        if snap.gyro.is_none() {
            snap.gyro = read_vec3(&base, "in_anglvel");
        }
        if snap.mag.is_none() {
            snap.mag = read_vec3(&base, "in_magn");
        }
        if snap.pressure_hpa.is_none() {
            snap.pressure_hpa = read_scaled(&base, "in_pressure_raw", "in_pressure_scale")
                .or_else(|| read_f32(base.join("in_pressure_input")))
                .map(|v| if v < 50.0 { v * 10.0 } else { v });
        }
        if snap.light_lux.is_none() {
            snap.light_lux = read_scaled(&base, "in_illuminance_raw", "in_illuminance_scale")
                .or_else(|| read_f32(base.join("in_illuminance_input")));
        }
        if snap.proximity.is_none() {
            snap.proximity = read_scaled(&base, "in_proximity_raw", "in_proximity_scale")
                .or_else(|| read_f32(base.join("in_proximity_input")));
        }
    }
    if snap == SensorSnapshot::default() {
        if let Some(qrtr_snap) = crate::sensor_qrtr::read_qrtr_snapshot() {
            return qrtr_snap;
        }
    }
    snap
}

/// Tentukan orientasi layar dari pembacaan accelerometer (dalam m/s²).
pub fn orientation_from_accel(a: Vec3) -> Orientation {
    if a.y.abs() >= a.x.abs() {
        if a.y >= 0.0 {
            Orientation::Portrait
        } else {
            Orientation::PortraitInverted
        }
    } else if a.x >= 0.0 {
        Orientation::LandscapeLeft
    } else {
        Orientation::LandscapeRight
    }
}

fn read_vec3(base: &Path, prefix: &str) -> Option<Vec3> {
    let scale = read_f32(base.join(format!("{prefix}_scale"))).unwrap_or(1.0);
    let x = read_f32(base.join(format!("{prefix}_x_raw")))? * scale;
    let y = read_f32(base.join(format!("{prefix}_y_raw")))? * scale;
    let z = read_f32(base.join(format!("{prefix}_z_raw")))? * scale;
    Some(Vec3 { x, y, z })
}

fn read_scaled(base: &Path, raw_name: &str, scale_name: &str) -> Option<f32> {
    let raw = read_f32(base.join(raw_name))?;
    let scale = read_f32(base.join(scale_name)).unwrap_or(1.0);
    Some(raw * scale)
}

fn read_f32(path: impl AsRef<Path>) -> Option<f32> {
    fs::read_to_string(path).ok()?.trim().parse::<f32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_orientation_from_accel() {
        assert_eq!(
            orientation_from_accel(Vec3 { x: 0.2, y: 9.8, z: 0.1 }),
            Orientation::Portrait
        );
        assert_eq!(
            orientation_from_accel(Vec3 { x: 0.0, y: -9.5, z: 0.0 }),
            Orientation::PortraitInverted
        );
        assert_eq!(
            orientation_from_accel(Vec3 { x: 9.7, y: 0.5, z: 0.0 }),
            Orientation::LandscapeLeft
        );
        assert_eq!(
            orientation_from_accel(Vec3 { x: -9.7, y: 0.5, z: 0.0 }),
            Orientation::LandscapeRight
        );
    }
}
