//! Status dan kontrol ringan Wi-Fi, Bluetooth, dan Modem seluler universal.

pub mod bt;
mod config;
pub mod drivers;
mod net;
mod scan;
pub mod wpa_ctrl;
#[cfg(test)]
mod tests;

pub use bt::{
    bt_cli_available, bt_connect, bt_disconnect, bt_is_powered, bt_list_devices, bt_pair,
    bt_power, bt_remove, bt_scan, bt_trust, is_valid_mac, BtDevice,
};

pub use config::{
    allow_auto_connect, connect_wifi, disconnect_wifi, forget_wifi, maintain_wifi,
    saved_wifi_ssids, wifi_enabled,
};
pub use drivers::{start_bt_driver, start_wifi_driver};
pub use net::ensure_wifi_network_ready;
pub use scan::{
    is_valid_ssid, parse_iw_scan, parse_wpa_scan_results, scan_wifi_networks, scan_wifi_ssids,
};

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use crate::probe::{classify_net_iface, HwKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal_dbm: i32,
    pub secured: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioStatus {
    pub wifi_ifaces: Vec<(String, String)>, // (iface, operstate)
    pub bt_adapters: Vec<String>,
    pub modem_nodes: Vec<String>,
}

impl RadioStatus {
    pub fn has_wifi(&self) -> bool {
        !self.wifi_ifaces.is_empty()
    }

    pub fn has_bluetooth(&self) -> bool {
        self.bt_adapters.iter().any(|a| a != "stpbt")
    }

    /// True bila hanya node raw `/dev/stpbt` yang ada (bridge `stpbt_vhci` belum memunculkan `hci0`).
    pub fn has_bt_raw_node(&self) -> bool {
        self.bt_adapters.iter().any(|a| a == "stpbt")
    }

    pub fn has_modem(&self) -> bool {
        !self.modem_nodes.is_empty()
    }
}

/// Pindai status Wi-Fi, Bluetooth, dan Modem dari sysfs/devfs.
pub fn probe_radio() -> RadioStatus {
    let mut wifi_ifaces = Vec::new();
    let mut modem_nodes = Vec::new();

    if let Ok(rd) = fs::read_dir("/sys/class/net") {
        let mut ifaces: Vec<String> = rd
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        ifaces.sort();
        for iface in ifaces {
            let base = Path::new("/sys/class/net").join(&iface);
            let has_phy = base.join("phy80211").exists();
            match classify_net_iface(&iface, has_phy) {
                Some(HwKind::Wifi) if !iface.starts_with("p2p") => {
                    let state = fs::read_to_string(base.join("operstate"))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|_| "unknown".into());
                    wifi_ifaces.push((iface, state));
                }
                Some(HwKind::Modem) => modem_nodes.push(format!("/sys/class/net/{iface}")),
                _ => {}
            }
        }
    }

    let mut bt_adapters = Vec::new();
    if let Ok(rd) = fs::read_dir("/sys/class/bluetooth") {
        for ent in rd.flatten() {
            if let Ok(name) = ent.file_name().into_string() {
                bt_adapters.push(name);
            }
        }
        bt_adapters.sort();
    }
    if bt_adapters.is_empty() && crate::soc::mtk::probe::has_bt_node() {
        bt_adapters.push("stpbt".to_string());
    }

    if let Ok(rd) = fs::read_dir("/dev") {
        for ent in rd.flatten() {
            let Ok(name) = ent.file_name().into_string() else {
                continue;
            };
            if crate::soc::qcom::probe::is_modem_dev(&name)
                || name.starts_with("cdc-wdm")
                || crate::soc::mtk::probe::is_modem_dev(&name)
            {
                modem_nodes.push(format!("/dev/{name}"));
            }
        }
        modem_nodes.sort();
    }

    RadioStatus {
        wifi_ifaces,
        bt_adapters,
        modem_nodes,
    }
}

/// Pilih path absolut biner (karena PID 1 `os-init` kadang tidak membawa `PATH` penuh `/usr/sbin`).
pub(super) fn resolve_bin(abs: &str, fallback: &str) -> String {
    if Path::new(abs).exists() {
        abs.to_string()
    } else {
        fallback.to_string()
    }
}

/// Nyalakan/matikan interface Wi-Fi lewat `ip link set <iface> up|down`.
pub fn set_wifi_power(iface: &str, enabled: bool) -> Result<(), String> {
    let state = if enabled { "up" } else { "down" };
    let ip_bin = resolve_bin("/sbin/ip", "ip");
    let ok = Command::new(&ip_bin)
        .args(["link", "set", iface, state])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err(format!("gagal ubah status Wi-Fi {iface} -> {state}"))
    }
}

/// Scan SSID Wi-Fi menggunakan `nmcli` atau `iw` bila tersedia.

pub(super) fn output_with_timeout(cmd: &mut Command, secs: u64) -> std::io::Result<std::process::Output> {
    use std::io::Read;
    let mut child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    let mut pipe = child.stdout.take().expect("stdout piped");
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = pipe.read_to_end(&mut buf);
        buf
    });
    let deadline = Instant::now() + std::time::Duration::from_secs(secs);
    loop {
        if let Some(status) = child.try_wait()? {
            let stdout = reader.join().unwrap_or_default();
            return Ok(std::process::Output { status, stdout, stderr: Vec::new() });
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// Scan jaringan Wi-Fi lengkap (SSID, kekuatan sinyal dBm, status keamanan).
/// Pada driver Pronto WCNSS, `wpa_supplicant` yang terus looping di `SCANNING`
/// membuat hasil scan kosong/hanya 1 AP atau `-16 Resource busy`.
/// Solusi: jika tidak sedang `COMPLETED`, jeda sebentar dengan `wpa_cli disconnect`,
/// gabungkan hasil `iw scan passive` + `iw scan` (fallback `iw scan dump` / `wpa_cli scan_results`),
/// lalu panggil `wpa_cli reconnect` kembali.

/// Baca status koneksi Wi-Fi aktif (SSID & IPv4) via `/sbin/wpa_cli` atau fallback `wpa_ctrl`.
pub fn current_wifi_status(iface: &str) -> (Option<String>, Option<String>) {
    let wpa_cli = resolve_bin("/sbin/wpa_cli", "wpa_cli");
    let text = match Command::new(&wpa_cli)
        .args(["-p", "/run/wpa_supplicant", "-i", iface, "status"])
        .output()
    {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).to_string(),
        _ => {
            let Some(sock) = wpa_ctrl::find_ctrl_socket(iface) else {
                return (None, None);
            };
            let Ok(resp) = wpa_ctrl::request(&sock, "STATUS", 1000) else {
                return (None, None);
            };
            resp
        }
    };
    let mut completed = false;
    let mut ssid = None;
    let mut ip = None;
    for line in text.lines() {
        // Jangan .trim() agar spasi di akhir SSID (mis. "Rivervisual ") tetap cocok saat cek koneksi!
        let t = line.trim_end_matches('\r');
        if t == "wpa_state=COMPLETED" {
            completed = true;
        } else if let Some(v) = t.strip_prefix("ssid=") {
            if !v.is_empty() {
                ssid = Some(v.to_string());
            }
        } else if let Some(v) = t.strip_prefix("ip_address=") {
            if !v.is_empty() {
                ip = Some(v.to_string());
            }
        }
    }
    if completed {
        (ssid, ip)
    } else {
        (None, None)
    }
}


fn parse_nonempty_unique(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let t = line.trim();
        if !t.is_empty() && !out.iter().any(|x: &String| x == t) {
            out.push(t.to_string());
        }
    }
    out
}

