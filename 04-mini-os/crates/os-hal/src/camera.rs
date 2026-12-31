//! Enumerasi kamera universal berbasis V4L2 (`/dev/video*` & `/sys/class/video4linux`).

use std::fs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraDevice {
    pub index: u32,
    pub path: String,
    pub name: String,
}

/// Deteksi semua perangkat kamera V4L2 yang aktif.
pub fn list_cameras() -> Vec<CameraDevice> {
    let Ok(rd) = fs::read_dir("/sys/class/video4linux") else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for ent in rd.flatten() {
        let fname = ent.file_name().to_string_lossy().to_string();
        let Some(idx_str) = fname.strip_prefix("video") else {
            continue;
        };
        let Ok(index) = idx_str.parse::<u32>() else {
            continue;
        };
        let name = fs::read_to_string(ent.path().join("name"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| fname.clone());
        let path = format!("/dev/{fname}");
        items.push(CameraDevice { index, path, name });
    }
    items.sort_by_key(|c| c.index);
    items
}

/// Cek cepat apakah minimal 1 kamera V4L2 tersedia.
pub fn has_camera() -> bool {
    !list_cameras().is_empty()
}
