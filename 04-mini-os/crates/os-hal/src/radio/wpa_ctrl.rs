//! Klien socket control `wpa_supplicant` pure-Rust (`AF_UNIX` `SOCK_DGRAM`).
//!
//! Digunakan otomatis sebagai fallback ketika rootfs host tidak memiliki `iw` atau
//! `wpa_cli` (seperti Redmi Note 8 Pro `begonia` yang hanya punya
//! `/gpuroot-real/vendor/bin/hw/wpa_supplicant`).

/// Cari path socket control `wpa_supplicant` yang aktif untuk `iface`.
#[cfg(unix)]
pub fn find_ctrl_socket(iface: &str) -> Option<String> {
    let candidates = [
        format!("/run/wpa_supplicant/{iface}"),
        format!("/gpuroot-real/mnt/wpa_supplicant/{iface}"),
        format!("/data/vendor/wifi/wpa/sockets/{iface}"),
        format!("/gpuroot-real/data/vendor/wifi/wpa/sockets/{iface}"),
    ];
    candidates
        .into_iter()
        .find(|p| std::path::Path::new(p).exists())
}

/// Kirim satu perintah teks ke socket `wpa_supplicant` dan tunggu responsnya.
#[cfg(unix)]
pub fn request(sock_path: &str, cmd: &str, timeout_ms: u64) -> Result<String, String> {
    use std::os::unix::net::UnixDatagram;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    static SEQ: AtomicU64 = AtomicU64::new(0);
    let id = SEQ.fetch_add(1, Ordering::Relaxed);
    let client_path = format!("/tmp/minios-wpa-{}-{id}.sock", std::process::id());
    let _ = std::fs::remove_file(&client_path);

    let sock = UnixDatagram::bind(&client_path).map_err(|e| format!("bind wpa ctrl: {e}"))?;
    let _guard = RemoveOnDrop(client_path);
    let _ = sock.set_read_timeout(Some(Duration::from_millis(timeout_ms)));
    let _ = sock.set_write_timeout(Some(Duration::from_millis(timeout_ms)));
    sock.connect(sock_path)
        .map_err(|e| format!("connect {sock_path}: {e}"))?;
    sock.send(cmd.as_bytes())
        .map_err(|e| format!("send {cmd}: {e}"))?;

    let mut buf = [0u8; 8192];
    let n = sock
        .recv(&mut buf)
        .map_err(|e| format!("recv {cmd}: {e}"))?;
    Ok(String::from_utf8_lossy(&buf[..n]).to_string())
}

#[cfg(unix)]
struct RemoveOnDrop(String);

#[cfg(unix)]
impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Jika socket control `wpa_supplicant` belum ada, coba jalankan
/// `/gpuroot-real/vendor/bin/hw/wpa_supplicant` via `chroot` dengan config scan minimal.
#[cfg(unix)]
pub fn ensure_vendor_supplicant(iface: &str) -> Result<String, String> {
    if let Some(p) = find_ctrl_socket(iface) {
        return Ok(p);
    }
    let vendor_bin = "/gpuroot-real/vendor/bin/hw/wpa_supplicant";
    if !std::path::Path::new(vendor_bin).exists() {
        return Err("wpa_supplicant tidak ditemukan".into());
    }
    let sock_dir_host = "/gpuroot-real/mnt/wpa_supplicant";
    let _ = std::fs::create_dir_all(sock_dir_host);
    let conf_host = "/gpuroot-real/mnt/wpa_scan.conf";
    let conf = "ctrl_interface=/mnt/wpa_supplicant\nupdate_config=1\n";
    std::fs::write(conf_host, conf).map_err(|e| format!("tulis wpa_scan.conf: {e}"))?;

    let _ = std::process::Command::new("chroot")
        .env(
            "LD_LIBRARY_PATH",
            "/vendor/lib64:/system/lib64:/apex/com.android.runtime/lib64/bionic:/apex/com.android.vndk.current/lib64",
        )
        .args([
            "/gpuroot-real",
            "/vendor/bin/hw/wpa_supplicant",
            "-B",
            "-i",
            iface,
            "-c",
            "/mnt/wpa_scan.conf",
        ])
        .status();

    for _ in 0..15 {
        if let Some(p) = find_ctrl_socket(iface) {
            return Ok(p);
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    Err("socket wpa_supplicant belum siap".into())
}

/// Parse respons `STATUS` dari `wpa_supplicant` ke `(ssid, ip_address)`.
pub fn parse_wpa_status(text: &str) -> (Option<String>, Option<String>) {
    let mut ssid = None;
    let mut ip = None;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("ssid=") {
            let t = v.trim();
            if !t.is_empty() {
                ssid = Some(t.to_string());
            }
        } else if let Some(v) = line.strip_prefix("ip_address=") {
            let t = v.trim();
            if !t.is_empty() {
                ip = Some(t.to_string());
            }
        }
    }
    (ssid, ip)
}

#[cfg(not(unix))]
pub fn find_ctrl_socket(_iface: &str) -> Option<String> {
    None
}

#[cfg(not(unix))]
pub fn request(_sock_path: &str, _cmd: &str, _timeout_ms: u64) -> Result<String, String> {
    Err("wpa_ctrl hanya didukung di Unix".into())
}

#[cfg(not(unix))]
pub fn ensure_vendor_supplicant(_iface: &str) -> Result<String, String> {
    Err("wpa_ctrl hanya didukung di Unix".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_wpa_status() {
        let s = "wpa_state=COMPLETED\nssid=Rumah-5G\nip_address=192.168.1.42\n";
        assert_eq!(
            parse_wpa_status(s),
            (Some("Rumah-5G".into()), Some("192.168.1.42".into()))
        );
        assert_eq!(parse_wpa_status("wpa_state=SCANNING\n"), (None, None));
    }
}
