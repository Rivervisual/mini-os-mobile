//! Backend inisialisasi Wi-Fi Qualcomm Pronto (`wcnss` / Prima).
//! Dipindahkan dari `os-init/src/sys.rs` agar kode vendor berada di dalam 1 pintu `os-hal`.

use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use super::{format_mac, parse_mac_bytes};
use crate::radio::{maintain_wifi, resolve_bin};
use crate::storage::parse_sys_dev;

const PERSIST_MAC_PATH: &str = "/var/lib/minios/wifi_mac";

/// Hasilkan atau muat MAC Wi-Fi acak (locally-administered unicast) yang disimpan permanen di rootfs.
/// Dengan begitu tiap HP punya MAC unik tanpa perlu mengisi `wifi_mac_fallback` di `device.toml`.
pub fn load_or_create_mac(path: &Path) -> Option<[u8; 6]> {
    if let Ok(existing) = fs::read_to_string(path) {
        if let Some(m) = parse_mac_bytes(&existing) {
            return Some(m);
        }
    }
    let mut mac = [0u8; 6];
    let ok = fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut mac))
        .is_ok();
    if !ok {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0x02_0a_f5_89_89_80);
        for (i, byte) in mac.iter_mut().enumerate() {
            *byte = ((nanos >> (i * 8)) & 0xFF) as u8;
        }
    }
    // Bit 1 = locally-administered (1), bit 0 = unicast (0).
    mac[0] = (mac[0] & 0b1111_1100) | 0b0000_0010;
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, format_mac(mac));
    Some(mac)
}

#[cfg(target_os = "linux")]
fn ensure_char_node(path: &str, sys_dev: &str) {
    use std::ffi::CString;
    const S_IFCHR: u32 = 0o020000;
    if Path::new(path).exists() {
        return;
    }
    let Some((maj, min)) = parse_sys_dev(Path::new(sys_dev)) else {
        return;
    };
    let dev = ((maj & 0xfff) << 8) | (min & 0xff) | ((min & !0xff) << 12) | ((maj & !0xfff) << 32);
    if let Ok(c_path) = CString::new(path) {
        extern "C" {
            fn mknod(pathname: *const std::os::raw::c_char, mode: u32, dev: u64) -> std::os::raw::c_int;
        }
        unsafe {
            mknod(c_path.as_ptr(), S_IFCHR | 0o666, dev);
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn ensure_char_node(_path: &str, _sys_dev: &str) {
    let _ = parse_sys_dev;
}

/// Nyalakan radio Wi-Fi Qualcomm Pronto di background tanpa memblokir boot UI.
/// `mac_override` opsional (`wifi_mac_fallback` dari `device.toml`).
pub fn start_async(mac_override: &str) {
    if !Path::new("/sys/class/wcnss/wcnss_wlan/dev").exists() {
        return;
    }
    let mac_bytes = parse_mac_bytes(mac_override)
        .or_else(|| load_or_create_mac(Path::new(PERSIST_MAC_PATH)))
        .unwrap_or([0x02, 0x0a, 0xf5, 0x89, 0x89, 0x80]);
    let mac_str = format_mac(mac_bytes);

    std::thread::spawn(move || {
        ensure_char_node("/dev/wcnss_wlan", "/sys/class/wcnss/wcnss_wlan/dev");
        ensure_char_node("/dev/wcnss_ctrl", "/sys/class/wcnss/wcnss_ctrl/dev");

        let mac_path = "/lib/firmware/wlan/prima/wlan_mac.bin";
        if !Path::new(mac_path).exists() {
            let _ = fs::create_dir_all("/lib/firmware/wlan/prima");
            // 6 raw unicast locally-administered bytes.
            let _ = fs::write(mac_path, mac_bytes);
        }

        let ip_bin = resolve_bin("/sbin/ip", "ip");
        let fix_mac_and_up = || {
            let _ = Command::new(&ip_bin)
                .args(["link", "set", "wlan0", "down"])
                .status();
            let _ = Command::new(&ip_bin)
                .args(["link", "set", "wlan0", "address", &mac_str])
                .status();
            let _ = Command::new(&ip_bin)
                .args(["link", "set", "wlan0", "up"])
                .status();
        };

        if Path::new("/sys/class/net/wlan0").exists() {
            fix_mac_and_up();
            maintain_wifi("wlan0");
            return;
        }

        let _ = fs::write("/sys/module/firmware_class/parameters/path", "/lib/firmware");
        let _ = fs::write("/dev/wcnss_wlan", "1");
        std::thread::sleep(Duration::from_millis(3500));
        let _ = fs::write("/sys/module/wlan/parameters/fwpath", "sta");
        for _ in 0..20 {
            if Path::new("/sys/class/net/wlan0").exists() {
                fix_mac_and_up();
                println!("[wifi] Pronto WCNSS wlan0 AKTIF (unicast MAC {})!", mac_str);
                maintain_wifi("wlan0");
                return;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
        println!("[wifi] Warning: wlan0 belum muncul setelah trigger WCNSS.");
    });
}
