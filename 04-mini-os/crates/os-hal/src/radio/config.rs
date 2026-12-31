//! Konfigurasi tersimpan `wpa_supplicant`, koneksi Wi-Fi, dan pemeliharaan otomatis.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use std::time::Instant;

use super::net::{ensure_wifi_network_ready, reset_dhcp};
use super::{current_wifi_status, resolve_bin, set_wifi_power};

const SAVED_CONF: &str = "/etc/wpa_supplicant/minios-wifi.conf";
const RUN_CONF: &str = "/run/wpa_supplicant.conf";
/// Ada selama pengguna menekan "Disconnect"; hilang setelah reboot atau saat menyambung lagi.
const USER_OFF_FLAG: &str = "/run/wifi-user-off";
/// Mencegah boot, UI, dan pemulih otomatis mengatur wpa_supplicant bersamaan.
pub(super) static WIFI_LOCK: Mutex<()> = Mutex::new(());


/// Isi setiap blok `network={...}` beserta SSID-nya.
pub(super) fn parse_saved_blocks(conf: &str) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let mut block: Option<Vec<String>> = None;
    for line in conf.lines() {
        let t = line.trim();
        if t == "network={" {
            block = Some(Vec::new());
        } else if t == "}" {
            if let Some(lines) = block.take() {
                let ssid = lines.iter().find_map(|l| {
                    l.strip_prefix("ssid=\"").and_then(|v| v.strip_suffix('"'))
                });
                if let Some(ssid) = ssid {
                    out.push((ssid.replace("\\\"", "\"").replace("\\\\", "\\"), lines));
                }
            }
        } else if let Some(lines) = block.as_mut() {
            lines.push(t.to_string());
        }
    }
    out
}

pub(super) fn new_network_block_for(ssid: &str, password: &str, is_wcnss: bool) -> Vec<String> {
    let esc = |v: &str| v.replace('\\', "\\\\").replace('"', "\\\"");
    let mut lines = vec![format!("ssid=\"{}\"", esc(ssid)), "scan_ssid=1".to_string()];
    if password.is_empty() {
        lines.push("key_mgmt=NONE".to_string());
    } else {
        lines.push(format!("psk=\"{}\"", esc(password)));
        if is_wcnss {
            // Workaround khusus driver Pronto WCNSS lama agar cocok dengan router WPA2/WPA3.
            lines.push("key_mgmt=WPA-PSK".to_string());
            lines.push("ieee80211w=0".to_string());
        } else {
            lines.push("key_mgmt=WPA-PSK SAE".to_string());
        }
    }
    lines
}

pub(super) fn new_network_block(ssid: &str, password: &str) -> Vec<String> {
    let is_wcnss = crate::device::Device::get().wifi_driver == "wcnss";
    new_network_block_for(ssid, password, is_wcnss)
}

/// Gabungkan jaringan `ssid` ke konfigurasi tersimpan sebagai prioritas tertinggi.
/// Password kosong untuk SSID yang sudah tersimpan berarti pakai password lama.
pub(super) fn merge_saved_conf(saved: &str, ssid: &str, password: &str) -> String {
    let mut blocks = parse_saved_blocks(saved);
    let old = blocks.iter().position(|(s, _)| s == ssid).map(|i| blocks.remove(i));
    let mut lines = match old {
        Some((_, lines)) if password.is_empty() => lines,
        _ => new_network_block(ssid, password),
    };
    let top = blocks
        .iter()
        .flat_map(|(_, l)| l.iter())
        .filter_map(|l| l.strip_prefix("priority=")?.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    lines.retain(|l| !l.starts_with("priority="));
    lines.push(format!("priority={}", top + 1));
    blocks.push((ssid.to_string(), lines));
    render_conf(blocks)
}

pub(super) fn render_conf(blocks: Vec<(String, Vec<String>)>) -> String {
    let mut conf = "ctrl_interface=/run/wpa_supplicant\nupdate_config=1\n".to_string();
    for (_, lines) in blocks {
        conf.push_str("\nnetwork={\n");
        for l in lines {
            conf.push_str(&format!("\t{l}\n"));
        }
        conf.push_str("}\n");
    }
    conf
}

/// Hapus jaringan `ssid` dari konfigurasi tersimpan dan putuskan bila sedang dipakai.
pub fn forget_wifi(iface: &str, ssid: &str) -> Result<(), String> {
    let _guard = WIFI_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let saved = fs::read_to_string(SAVED_CONF).unwrap_or_default();
    let mut blocks = parse_saved_blocks(&saved);
    blocks.retain(|(s, _)| s != ssid);
    let others = !blocks.is_empty();
    let conf = render_conf(blocks);
    save_conf(&conf).map_err(|e| format!("Gagal menyimpan: {e}"))?;
    if current_wifi_status(iface).0.as_deref() == Some(ssid) {
        stop_supplicant();
        reset_dhcp(iface);
        if others {
            start_supplicant(iface, &conf);
        }
    }
    Ok(())
}

/// Daftar SSID yang passwordnya sudah tersimpan.
pub fn saved_wifi_ssids() -> Vec<String> {
    let conf = fs::read_to_string(SAVED_CONF).unwrap_or_default();
    parse_saved_blocks(&conf).into_iter().map(|(s, _)| s).collect()
}

/// Tulis lewat file sementara + fsync agar tidak rusak kalau baterai habis di tengah jalan.
fn save_conf(conf: &str) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = format!("{SAVED_CONF}.tmp");
    fs::create_dir_all("/etc/wpa_supplicant")?;
    let mut file = fs::File::create(&tmp)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(conf.as_bytes())?;
    file.sync_all()?;
    fs::rename(tmp, SAVED_CONF)
}

fn wpa_cli(iface: &str, args: &[&str]) -> bool {
    let bin = resolve_bin("/sbin/wpa_cli", "wpa_cli");
    Command::new(&bin)
        .args(["-p", "/run/wpa_supplicant", "-i", iface])
        .args(args)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn stop_supplicant() {
    let killall_bin = resolve_bin("/usr/bin/killall", "killall");
    let _ = Command::new(&killall_bin).arg("wpa_supplicant").status();
    std::thread::sleep(std::time::Duration::from_millis(500));
}

fn start_supplicant(iface: &str, conf: &str) -> bool {
    stop_supplicant();
    let _ = fs::create_dir_all("/run/wpa_supplicant");
    if fs::write(RUN_CONF, conf).is_err() {
        return false;
    }
    let wpa_bin = resolve_bin("/sbin/wpa_supplicant", "wpa_supplicant");
    Command::new(&wpa_bin)
        .args(["-B", "-i", iface, "-c", RUN_CONF, "-D", "nl80211"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Sambungkan Wi-Fi. Konfigurasi baru disimpan hanya kalau koneksinya berhasil.
pub fn connect_wifi(iface: &str, ssid: &str, password: &str) -> Result<String, String> {
    let _guard = WIFI_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = fs::remove_file(USER_OFF_FLAG);
    let saved = fs::read_to_string(SAVED_CONF).unwrap_or_default();
    let conf = merge_saved_conf(&saved, ssid, password);

    let _ = set_wifi_power(iface, true);
    reset_dhcp(iface);
    if !start_supplicant(iface, &conf) {
        return Err("wpa_supplicant gagal start".into());
    }

    // 30 detik: sinyal lemah butuh beberapa kali percobaan asosiasi.
    for _ in 0..60 {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let (st_ssid, _) = current_wifi_status(iface);
        if st_ssid.as_deref() == Some(ssid) {
            save_conf(&conf).map_err(|e| format!("Tersambung, tapi gagal menyimpan: {e}"))?;
            let ip = ensure_wifi_network_ready(iface);
            return Ok(ip.unwrap_or_else(|| "DHCP pending".into()));
        }
    }

    // Gagal: kembali ke konfigurasi lama agar jaringan sebelumnya tersambung lagi.
    if saved.is_empty() {
        stop_supplicant();
    } else {
        start_supplicant(iface, &saved);
    }
    Err("Gagal tersambung (cek password / sinyal)".into())
}

/// Putus koneksi Wi-Fi aktif sampai pengguna menyambung lagi atau reboot.
pub fn disconnect_wifi(iface: &str) {
    let _guard = WIFI_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = fs::write(USER_OFF_FLAG, "1");
    stop_supplicant();
    reset_dhcp(iface);
}

/// `true` bila interface dalam keadaan up (toggle Wi-Fi menyala).
pub fn wifi_enabled(iface: &str) -> bool {
    fs::read_to_string(format!("/sys/class/net/{iface}/flags"))
        .ok()
        .and_then(|f| u32::from_str_radix(f.trim().trim_start_matches("0x"), 16).ok())
        .is_some_and(|f| f & 1 != 0)
}

/// Menyalakan Wi-Fi lagi membatalkan "Disconnect" sebelumnya.
pub fn allow_auto_connect() {
    let _ = fs::remove_file(USER_OFF_FLAG);
}

/// Dipanggil saat boot dan tiap poll: menjaga Wi-Fi tersimpan tetap tersambung.
pub fn maintain_wifi(iface: &str) {
    let Ok(_guard) = WIFI_LOCK.try_lock() else {
        return;
    };
    // Interface yang down berarti Wi-Fi dimatikan lewat toggle.
    if !wifi_enabled(iface) || Path::new(USER_OFF_FLAG).exists() {
        return;
    }
    if !wpa_cli(iface, &["ping"]) {
        if let Ok(conf) = fs::read_to_string(SAVED_CONF) {
            start_supplicant(iface, &conf);
        }
        return;
    }
    if current_wifi_status(iface).0.is_some() {
        ensure_wifi_network_ready(iface);
        return;
    }
    // Belum tersambung: tiap menit aktifkan lagi jaringan yang sempat diblokir sementara.
    static LAST_RETRY: Mutex<Option<Instant>> = Mutex::new(None);
    if let Ok(mut last) = LAST_RETRY.lock() {
        if last.map_or(true, |t| t.elapsed().as_secs() >= 60) {
            if last.is_some() {
                wpa_cli(iface, &["enable_network", "all"]);
                wpa_cli(iface, &["reassociate"]);
            }
            *last = Some(Instant::now());
        }
    }
}

