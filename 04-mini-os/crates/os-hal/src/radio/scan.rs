//! Pemindaian jaringan Wi-Fi dan parser hasil `wpa_cli` / `iw`.

use std::path::Path;
use std::process::Command;

use super::config::{wifi_enabled, WIFI_LOCK};
use super::{current_wifi_status, output_with_timeout, parse_nonempty_unique, resolve_bin, WifiNetwork};

pub fn scan_wifi_ssids(iface: &str) -> Result<Vec<String>, String> {
    if let Ok(nets) = scan_wifi_networks(iface) {
        return Ok(nets.into_iter().map(|n| n.ssid).collect());
    }
    if let Ok(out) = Command::new("nmcli")
        .args(["-t", "-f", "SSID", "dev", "wifi", "list", "ifname", iface])
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            return Ok(parse_nonempty_unique(&text));
        }
    }
    Err("tidak ada backend scan Wi-Fi (nmcli/iw)".into())
}

/// `Command::output()` dengan batas waktu: `iw scan` pernah menggantung dan membekukan
/// seluruh layanan hardware.

fn iw_command(iw_bin: &str) -> Command {
    if !Path::new(iw_bin).exists() && Path::new("/gpuroot-real/system/bin/iw").exists() {
        let mut cmd = Command::new("chroot");
        // /system/bin/iw di Android 10 (begonia) adalah ELF 32-bit: hapus LD_LIBRARY_PATH 64-bit.
        cmd.env_remove("LD_LIBRARY_PATH")
            .args(["/gpuroot-real", "/system/bin/iw"]);
        return cmd;
    }
    Command::new(iw_bin)
}

pub fn scan_wifi_networks(iface: &str) -> Result<Vec<WifiNetwork>, String> {
    let _guard = WIFI_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // Scan tidak boleh diam-diam menyalakan Wi-Fi yang dimatikan pengguna.
    if Path::new("/sys/class/net").join(iface).exists() && !wifi_enabled(iface) {
        return Err("Wi-Fi mati".into());
    }
    let wpa_cli = resolve_bin("/sbin/wpa_cli", "wpa_cli");
    let iw_bin = resolve_bin("/usr/sbin/iw", "iw");
    let has_wpa = Path::new(&format!("/run/wpa_supplicant/{iface}")).exists();
    let (conn_ssid, _) = if has_wpa {
        current_wifi_status(iface)
    } else {
        (None, None)
    };
    let paused_wpa = has_wpa && conn_ssid.is_none();
    if paused_wpa {
        let _ = output_with_timeout(Command::new(&wpa_cli)
            .args(["-p", "/run/wpa_supplicant", "-i", iface, "disconnect"]), 10);
        std::thread::sleep(std::time::Duration::from_millis(350));
    }

    let mut merged: Vec<WifiNetwork> = Vec::new();
    let merge_into = |dst: &mut Vec<WifiNetwork>, list: Vec<WifiNetwork>| {
        for n in list {
            upsert_network(dst, n.ssid, n.signal_dbm, n.secured);
        }
    };

    // 1. Passive scan menangkap AP 2.4 GHz (termasuk beacon Country ID / trailing space) tanpa bentrok probe.
    let mut passive_cmd = iw_command(&iw_bin);
    if let Ok(out) = output_with_timeout(passive_cmd.args(["dev", iface, "scan", "passive"]), 10) {
        if out.status.success() {
            merge_into(&mut merged, parse_iw_scan(&String::from_utf8_lossy(&out.stdout)));
        }
    }

    // 2. Active scan melengkapi AP yang tidak sering broadcast beacon penuh.
    let mut active_cmd = iw_command(&iw_bin);
    let active_res = output_with_timeout(active_cmd.args(["dev", iface, "scan"]), 10);
    if let Ok(ref out) = active_res {
        if out.status.success() {
            merge_into(&mut merged, parse_iw_scan(&String::from_utf8_lossy(&out.stdout)));
        }
    }

    // 3. Jika radio sempat sibuk, ambil cache terbaru dari `iw scan dump`.
    if merged.is_empty() {
        let mut dump_cmd = iw_command(&iw_bin);
        if let Ok(dump) = output_with_timeout(dump_cmd.args(["dev", iface, "scan", "dump"]), 10) {
            if dump.status.success() {
                merge_into(&mut merged, parse_iw_scan(&String::from_utf8_lossy(&dump.stdout)));
            }
        }
    }

    // 4. Fallback terakhir ke `wpa_cli scan_results` bila `iw` tidak memberi hasil.
    if merged.is_empty() && has_wpa {
        if let Ok(out) = output_with_timeout(Command::new(&wpa_cli)
            .args(["-p", "/run/wpa_supplicant", "-i", iface, "scan_results"]), 10)
        {
            if out.status.success() {
                merge_into(&mut merged, parse_wpa_scan_results(&String::from_utf8_lossy(&out.stdout)));
            }
        }
    }

    // 5. Fallback pure-Rust `wpa_ctrl` socket (untuk begonia / rootfs tanpa `iw` & `wpa_cli`).
    if merged.is_empty() {
        let sock = super::wpa_ctrl::find_ctrl_socket(iface)
            .ok_or_else(|| "socket belum ada".to_string())
            .or_else(|_| super::wpa_ctrl::ensure_vendor_supplicant(iface));
        if let Ok(sock_path) = sock {
            let _ = super::wpa_ctrl::request(&sock_path, "SCAN", 1500);
            std::thread::sleep(std::time::Duration::from_millis(1200));
            if let Ok(res) = super::wpa_ctrl::request(&sock_path, "SCAN_RESULTS", 2000) {
                merge_into(&mut merged, parse_wpa_scan_results(&res));
            }
        }
    }

    if paused_wpa {
        let _ = output_with_timeout(Command::new(&wpa_cli)
            .args(["-p", "/run/wpa_supplicant", "-i", iface, "reconnect"]), 10);
    }

    merged.sort_by(|a, b| b.signal_dbm.cmp(&a.signal_dbm));
    if !merged.is_empty() || active_res.as_ref().map_or(false, |o| o.status.success()) {
        Ok(merged)
    } else if super::wpa_ctrl::find_ctrl_socket(iface).is_some() {
        Ok(merged)
    } else if let Err(e) = active_res {
        Err(format!("Scan unavailable ({e})"))
    } else {
        Ok(merged)
    }
}

pub(super) fn unescape_iw_ssid(raw: &str) -> String {
    let mut out = Vec::with_capacity(raw.len());
    let b = raw.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 3 < b.len() && b[i + 1] == b'x' {
            if let Ok(hex) = std::str::from_utf8(&b[i + 2..i + 4]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 4;
                    continue;
                }
            }
        }
        out.push(b[i]);
        i += 1;
    }
    // Jangan .trim() agar SSID asli yang mengandung spasi di akhir (mis. "Rivervisual ") tetap cocok saat connect!
    match String::from_utf8(out) {
        Ok(s) => s,
        Err(_) => String::new(),
    }
}

/// Validasi SSID hasil scan agar beacon rusak (`<invalid: ...>`), hidden null-byte (`\x00`),
/// atau karakter kontrol tidak tampil sebagai nama aneh di UI.
pub fn is_valid_ssid(ssid: &str) -> bool {
    if ssid.is_empty() || ssid.len() > 32 {
        return false;
    }
    if ssid.starts_with("<invalid:") {
        return false;
    }
    if ssid.chars().all(|c| c == '\0' || c.is_whitespace()) {
        return false;
    }
    if ssid.chars().any(|c| c.is_control()) {
        return false;
    }
    true
}

fn upsert_network(nets: &mut Vec<WifiNetwork>, ssid: String, sig: i32, sec: bool) {
    if !is_valid_ssid(&ssid) {
        return;
    }
    if let Some(ex) = nets.iter_mut().find(|n| n.ssid == ssid) {
        if sig > ex.signal_dbm {
            ex.signal_dbm = sig;
            ex.secured = sec;
        }
    } else {
        nets.push(WifiNetwork {
            ssid,
            signal_dbm: sig,
            secured: sec,
        });
    }
}

pub fn parse_wpa_scan_results(text: &str) -> Vec<WifiNetwork> {
    let mut nets: Vec<WifiNetwork> = Vec::new();
    for line in text.lines() {
        let mut cols = line.split('\t');
        let Some(_bssid) = cols.next() else { continue };
        let Some(_freq) = cols.next() else { continue };
        let Some(sig_s) = cols.next() else { continue };
        let Some(flags) = cols.next() else { continue };
        let Some(raw_ssid) = cols.next() else { continue };
        let Ok(sig) = sig_s.trim().parse::<i32>() else { continue };
        let ssid = unescape_iw_ssid(raw_ssid.trim_end_matches('\r'));
        let sec = flags.contains("WPA") || flags.contains("RSN") || flags.contains("WEP") || flags.contains("SAE");
        upsert_network(&mut nets, ssid, sig, sec);
    }
    nets.sort_by(|a, b| b.signal_dbm.cmp(&a.signal_dbm));
    nets
}

pub fn parse_iw_scan(text: &str) -> Vec<WifiNetwork> {
    let mut nets: Vec<WifiNetwork> = Vec::new();
    let mut cur_ssid: Option<String> = None;
    let mut cur_sig: i32 = -100;
    let mut cur_sec = false;

    let flush = |nets: &mut Vec<WifiNetwork>, ssid: &mut Option<String>, sig: &mut i32, sec: &mut bool| {
        if let Some(s) = ssid.take() {
            upsert_network(nets, s, *sig, *sec);
        }
        *sig = -100;
        *sec = false;
    };

    for line in text.lines() {
        // trim_start saja: spasi di akhir SSID adalah bagian dari nama jaringan.
        let t = line.trim_start().trim_end_matches('\r');
        if t.starts_with("BSS ") && t.contains("(on ") {
            flush(&mut nets, &mut cur_ssid, &mut cur_sig, &mut cur_sec);
        } else if let Some(rest) = t.strip_prefix("SSID:") {
            let raw = rest.strip_prefix(' ').unwrap_or(rest);
            cur_ssid = Some(unescape_iw_ssid(raw));
        } else if let Some(rest) = t.strip_prefix("signal:") {
            if let Some(num) = rest.split_whitespace().next().and_then(|v| v.parse::<f32>().ok()) {
                cur_sig = num.round() as i32;
            }
        } else if t.starts_with("RSN:") || t.starts_with("WPA:") || t.contains("Privacy") {
            cur_sec = true;
        }
    }
    flush(&mut nets, &mut cur_ssid, &mut cur_sig, &mut cur_sec);
    nets.sort_by(|a, b| b.signal_dbm.cmp(&a.signal_dbm));
    nets
}
