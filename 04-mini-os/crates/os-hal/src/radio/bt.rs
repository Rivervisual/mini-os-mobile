//! Kontrol Bluetooth berbasis BlueZ (`bluetoothctl` + `rfkill`).
//! Dirancang agar aman (validasi MAC ketat), tahan ANSI escape, dan non-blocking saat dipanggil dari worker.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use super::resolve_bin;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtDevice {
    pub mac: String,
    pub name: String,
    pub paired: bool,
    pub connected: bool,
    pub trusted: bool,
}

impl BtDevice {
    pub fn display_name(&self) -> &str {
        if self.name.trim().is_empty() {
            &self.mac
        } else {
            self.name.trim()
        }
    }
}

/// Validasi format alamat MAC Bluetooth ketat (`XX:XX:XX:XX:XX:XX`).
pub fn is_valid_mac(mac: &str) -> bool {
    let bytes = mac.as_bytes();
    if bytes.len() != 17 {
        return false;
    }
    for (i, &b) in bytes.iter().enumerate() {
        if i % 3 == 2 {
            if b != b':' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

/// Bersihkan kode escape ANSI (`\x1b[...m` atau kontrol terminal) dari output `bluetoothctl`.
pub fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                let _ = chars.next();
                for ch in chars.by_ref() {
                    if ch.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        if c != '\r' {
            out.push(c);
        }
    }
    out
}

/// Parse baris `Device AA:BB:CC:DD:EE:FF Nama Perangkat` dari output `bluetoothctl`.
pub fn parse_bluetoothctl_devices(output: &str) -> Vec<(String, String)> {
    let clean = strip_ansi(output);
    let mut result = Vec::new();
    for line in clean.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("Device ") else {
            continue;
        };
        let mut parts = rest.splitn(2, ' ');
        let Some(mac_raw) = parts.next() else {
            continue;
        };
        if !is_valid_mac(mac_raw) {
            continue;
        }
        let mac = mac_raw.to_ascii_uppercase();
        let name = parts.next().unwrap_or("").trim().to_string();
        if !result.iter().any(|(m, _)| m == &mac) {
            result.push((mac, name));
        }
    }
    result
}

/// Cek apakah biner `bluetoothctl` tersedia di sistem.
pub fn bt_cli_available() -> bool {
    Path::new("/sbin/bluetoothctl").exists()
        || Path::new("/usr/bin/bluetoothctl").exists()
        || Path::new("/mnt/cache/minios/bt/bin/bluetoothctl").exists()
}

fn bt_cmd() -> Command {
    Command::new(resolve_bin("/sbin/bluetoothctl", "bluetoothctl"))
}

fn rfkill_unblock_bt() {
    let bin = resolve_bin("/sbin/rfkill", "rfkill");
    let _ = Command::new(bin).args(["unblock", "bluetooth"]).status();
}

/// Cek status daya adapter `hci0` via `bluetoothctl show`.
pub fn bt_is_powered() -> Option<bool> {
    if !bt_cli_available() {
        return None;
    }
    let out = bt_cmd().arg("show").output().ok()?;
    let text = strip_ansi(&String::from_utf8_lossy(&out.stdout));
    for line in text.lines() {
        let t = line.trim();
        if let Some(val) = t.strip_prefix("Powered:") {
            return Some(val.trim().eq_ignore_ascii_case("yes"));
        }
    }
    None
}

/// Nyalakan atau matikan controller Bluetooth default.
pub fn bt_power(enabled: bool) -> Result<(), String> {
    if enabled {
        rfkill_unblock_bt();
    }
    let arg = if enabled { "on" } else { "off" };
    let out = bt_cmd()
        .args(["power", arg])
        .output()
        .map_err(|e| format!("bluetoothctl power {arg}: {e}"))?;
    let text = strip_ansi(&format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ));
    if out.status.success() || text.contains("succeeded") {
        Ok(())
    } else {
        Err(text.trim().to_string())
    }
}

fn list_macs(args: &[&str]) -> Vec<(String, String)> {
    let Ok(out) = bt_cmd().args(args).output() else {
        return Vec::new();
    };
    parse_bluetoothctl_devices(&String::from_utf8_lossy(&out.stdout))
}

/// Ambil seluruh daftar perangkat BT (gabungan `devices`, `devices Paired`, `devices Connected`).
pub fn bt_list_devices() -> Vec<BtDevice> {
    if !bt_cli_available() {
        return Vec::new();
    }
    let all = list_macs(&["devices"]);
    let paired: BTreeSet<String> = list_macs(&["devices", "Paired"])
        .into_iter()
        .map(|(m, _)| m)
        .collect();
    let connected: BTreeSet<String> = list_macs(&["devices", "Connected"])
        .into_iter()
        .map(|(m, _)| m)
        .collect();
    let trusted: BTreeSet<String> = list_macs(&["devices", "Trusted"])
        .into_iter()
        .map(|(m, _)| m)
        .collect();

    let mut map: BTreeMap<String, BtDevice> = BTreeMap::new();
    for (mac, name) in all {
        map.entry(mac.clone()).or_insert_with(|| BtDevice {
            paired: paired.contains(&mac),
            connected: connected.contains(&mac),
            trusted: trusted.contains(&mac),
            mac,
            name,
        });
    }
    // Pastikan perangkat paired/connected tetap muncul walau cache `devices` sementara kosong.
    for (mac, name) in list_macs(&["devices", "Paired"]) {
        map.entry(mac.clone()).or_insert_with(|| BtDevice {
            paired: true,
            connected: connected.contains(&mac),
            trusted: trusted.contains(&mac),
            mac,
            name,
        });
    }

    let mut devs: Vec<BtDevice> = map.into_values().collect();
    devs.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then_with(|| b.paired.cmp(&a.paired))
            .then_with(|| a.display_name().to_lowercase().cmp(&b.display_name().to_lowercase()))
    });
    devs
}

/// Pindai perangkat Bluetooth (Classic + BLE) selama `timeout_secs` detik.
pub fn bt_scan(timeout_secs: u32) -> Result<Vec<BtDevice>, String> {
    let t = timeout_secs.clamp(3, 30).to_string();
    let out = bt_cmd()
        .args(["--timeout", &t, "scan", "on"])
        .output()
        .map_err(|e| format!("bluetoothctl scan: {e}"))?;
    let devs = bt_list_devices();
    if out.status.success() || !devs.is_empty() {
        Ok(devs)
    } else {
        let err = strip_ansi(&format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ));
        Err(err.trim().to_string())
    }
}

/// Tandai perangkat sebagai `Trusted` (penting agar perangkat HID bisa auto-reconnect).
pub fn bt_trust(mac: &str) -> Result<(), String> {
    if !is_valid_mac(mac) {
        return Err("Invalid MAC address".into());
    }
    let out = bt_cmd()
        .args(["trust", mac])
        .output()
        .map_err(|e| format!("bluetoothctl trust: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(strip_ansi(&String::from_utf8_lossy(&out.stderr)).trim().to_string())
    }
}

/// Pairing dengan perangkat via sesi interaktif `bluetoothctl` + agent aktif (`default-agent`),
/// otomatis membalas `yes` untuk konfirmasi SSP lalu menjalankan `bt_trust(mac)`.
pub fn bt_pair(mac: &str) -> Result<(), String> {
    if !is_valid_mac(mac) {
        return Err("Invalid MAC address".into());
    }
    let mut child = bt_cmd()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn bluetoothctl: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "default-agent");
        let _ = stdin.flush();
        thread::sleep(Duration::from_millis(300));
        let _ = writeln!(stdin, "pair {mac}");
        let _ = stdin.flush();
        thread::sleep(Duration::from_secs(3));
        let _ = writeln!(stdin, "yes");
        let _ = stdin.flush();
        thread::sleep(Duration::from_secs(10));
        let _ = writeln!(stdin, "quit");
        let _ = stdin.flush();
    }

    let out = child
        .wait_with_output()
        .map_err(|e| format!("wait bluetoothctl pair: {e}"))?;
    let text = strip_ansi(&format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ));
    if text.contains("Pairing successful") || text.contains("AlreadyExists") || text.contains("Paired: yes") {
        let _ = bt_trust(mac);
        Ok(())
    } else if text.contains("not available") {
        Err("Device not available. Scan again.".into())
    } else if text.contains("Authentication") || text.contains("Failed") {
        Err("Pairing failed or rejected".into())
    } else {
        Err("Pairing timed out".into())
    }
}

pub fn bt_connect(mac: &str) -> Result<(), String> {
    if !is_valid_mac(mac) {
        return Err("Invalid MAC address".into());
    }
    let out = bt_cmd()
        .args(["connect", mac])
        .output()
        .map_err(|e| format!("bluetoothctl connect: {e}"))?;
    let text = strip_ansi(&format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ));
    if out.status.success() || text.contains("Connection successful") {
        Ok(())
    } else {
        Err(text.trim().to_string())
    }
}

pub fn bt_disconnect(mac: &str) -> Result<(), String> {
    if !is_valid_mac(mac) {
        return Err("Invalid MAC address".into());
    }
    let out = bt_cmd()
        .args(["disconnect", mac])
        .output()
        .map_err(|e| format!("bluetoothctl disconnect: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(strip_ansi(&String::from_utf8_lossy(&out.stderr)).trim().to_string())
    }
}

pub fn bt_remove(mac: &str) -> Result<(), String> {
    if !is_valid_mac(mac) {
        return Err("Invalid MAC address".into());
    }
    let out = bt_cmd()
        .args(["remove", mac])
        .output()
        .map_err(|e| format!("bluetoothctl remove: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(strip_ansi(&String::from_utf8_lossy(&out.stderr)).trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_mac_strictly() {
        assert!(is_valid_mac("FC:02:96:74:BB:48"));
        assert!(is_valid_mac("04:c8:07:90:85:b1"));
        assert!(!is_valid_mac("FC:02:96:74:BB"));
        assert!(!is_valid_mac("FC-02-96-74-BB-48"));
        assert!(!is_valid_mac("FC:02:96:74:BB:48; rm -rf /"));
        assert!(!is_valid_mac("ZZ:02:96:74:BB:48"));
    }

    #[test]
    fn strips_ansi_and_parses_devices() {
        let raw = "\x1b[0;92m[NEW]\x1b[0m Device FC:02:96:74:BB:48 Xiaomi 12\r\n\
                   Device 73:94:D7:D1:5B:4E 73-94-D7-D1-5B-4E\r\n\
                   Device INVALID not-a-mac\r\n\
                   Device FC:02:96:74:BB:48 Duplicate Ignored\r\n";
        let clean = strip_ansi(raw);
        assert!(clean.contains("[NEW] Device FC:02:96:74:BB:48 Xiaomi 12"));
        assert!(!clean.contains('\x1b'));

        let parsed = parse_bluetoothctl_devices(raw);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0], ("73:94:D7:D1:5B:4E".into(), "73-94-D7-D1-5B-4E".into()));
        assert_eq!(parsed[1], ("FC:02:96:74:BB:48".into(), "Duplicate Ignored".into()));
    }

    #[test]
    fn parses_clean_device_list() {
        let raw = "Device fc:02:96:74:bb:48 Xiaomi 12\nDevice 7B:15:C3:19:1C:7D\n";
        let parsed = parse_bluetoothctl_devices(raw);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0], ("FC:02:96:74:BB:48".into(), "Xiaomi 12".into()));
        assert_eq!(parsed[1], ("7B:15:C3:19:1C:7D".into(), String::new()));
    }
}
