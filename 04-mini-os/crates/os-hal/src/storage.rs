//! Helper resolusi perangkat blok (`userdata`, `sdcard`, partisi `firmware`) berbasis sysfs.
//! Dipakai bersama oleh `os-init/src/sys.rs` dan `os-init/src/subsystem.rs`.

use std::fs;
use std::path::Path;

/// Parse pasangan `major:minor` dari file sysfs `/sys/class/.../dev`.
pub fn parse_sys_dev(dev_file: &Path) -> Option<(u64, u64)> {
    let raw = fs::read_to_string(dev_file).ok()?;
    let mut parts = raw.trim().split(':');
    let maj = parts.next()?.parse::<u64>().ok()?;
    let min = parts.next()?.parse::<u64>().ok()?;
    Some((maj, min))
}

/// Cek apakah isi `uevent` memuat `PARTNAME=<part>` (case-insensitive).
pub fn uevent_matches_partname(uevent: &str, part: &str) -> bool {
    uevent.lines().any(|l| {
        l.strip_prefix("PARTNAME=")
            .map(|v| v.trim().eq_ignore_ascii_case(part))
            .unwrap_or(false)
    })
}

/// Cari seluruh nama blok di `/sys/class/block` dengan `PARTNAME=<part>`,
/// mengembalikan `(nama_blok, Option<(major, minor)>)`.
pub fn find_block_devs_by_partname(part: &str) -> Vec<(String, Option<(u64, u64)>)> {
    let Ok(entries) = fs::read_dir("/sys/class/block") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for ent in entries.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let uevent = fs::read_to_string(ent.path().join("uevent")).unwrap_or_default();
        if uevent_matches_partname(&uevent, part) {
            let dev_num = parse_sys_dev(&ent.path().join("dev"));
            out.push((name, dev_num));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Resolusi path node blok dari `by-name/<part>` atau fallback `/dev/block/<nama>`.
/// Pembuatan `mknod` untuk kernel tanpa `devtmpfs` tetap dilakukan pemanggil (PID 1).
pub fn resolve_block_dev_path(src: &str) -> Option<String> {
    if Path::new(src).exists() {
        return Some(src.to_string());
    }
    let part = src.rsplit('/').next()?;
    for (name, _) in find_block_devs_by_partname(part) {
        let block_path = format!("/dev/block/{name}");
        if Path::new(&block_path).exists() {
            return Some(block_path);
        }
        let dev_path = format!("/dev/{name}");
        if Path::new(&dev_path).exists() {
            return Some(dev_path);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_partname_case_insensitive() {
        let uev = "MAJOR=179\nMINOR=49\nDEVNAME=mmcblk0p49\nPARTNAME=userdata\n";
        assert!(uevent_matches_partname(uev, "userdata"));
        assert!(uevent_matches_partname(uev, "USERDATA"));
        assert!(!uevent_matches_partname(uev, "system"));
    }
}
