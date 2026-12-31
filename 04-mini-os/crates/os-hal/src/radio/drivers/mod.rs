//! Dispatcher backend inisialisasi driver Wi-Fi berdasarkan profil `device.toml`.

pub mod wcnss;

use crate::device::Device;

/// Parse string MAC `xx:xx:xx:xx:xx:xx` menjadi 6 byte.
pub fn parse_mac_bytes(s: &str) -> Option<[u8; 6]> {
    let mut bytes = [0u8; 6];
    let mut parts = s.trim().split(':');
    for slot in &mut bytes {
        let part = parts.next()?;
        if part.len() != 2 {
            return None;
        }
        *slot = u8::from_str_radix(part, 16).ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    Some(bytes)
}

/// Format 6 byte MAC menjadi string huruf kecil `xx:xx:xx:xx:xx:xx`.
pub fn format_mac(bytes: [u8; 6]) -> String {
    format!(
        "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5]
    )
}

/// Jalankan inisialisasi driver Wi-Fi sesuai `device.wifi_driver` dan `features`.
pub fn start_wifi_driver(device: &Device) {
    if !device.has_feature("wifi") {
        return;
    }
    match device.wifi_driver.as_str() {
        "wcnss" => wcnss::start_async(&device.wifi_mac_fallback),
        "generic" | "none" => {}
        other => println!("[wifi] wifi_driver '{}' tidak dikenal.", other),
    }
}

/// Dispatcher inisialisasi Bluetooth sesuai `device.bt_driver` dan `features`.
/// Saat ini backend bring-up fisik per SoC (`wcnss`/`hci-uart`) masih bertahap.
pub fn start_bt_driver(device: &Device) {
    if !device.has_feature("bluetooth") || device.bt_driver == "none" || device.bt_driver.is_empty() {
        return;
    }
    match device.bt_driver.as_str() {
        "generic" => {}
        "wcnss" | "hci-uart" => {
            println!("[bt] bt_driver '{}' terdaftar — backend bring-up fisik belum aktif.", device.bt_driver);
        }
        other => println!("[bt] bt_driver '{}' tidak dikenal.", other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_mac() {
        let parsed = parse_mac_bytes("02:0a:f5:89:89:80").unwrap();
        assert_eq!(parsed, [0x02, 0x0a, 0xf5, 0x89, 0x89, 0x80]);
        assert_eq!(format_mac(parsed), "02:0a:f5:89:89:80");
        assert!(parse_mac_bytes("02:0a:f5").is_none());
        assert!(parse_mac_bytes("zz:0a:f5:89:89:80").is_none());
    }
}
