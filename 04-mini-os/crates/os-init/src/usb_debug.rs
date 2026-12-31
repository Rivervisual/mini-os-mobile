//! Pure-Rust USB Gadget RNDIS + TCP Debug Bridge untuk HP fisik.
//!
//! Memungkinkan laptop Windows mengakses shell/log Rust OS & memicu `reboot-bootloader`
//! lewat kabel USB **tanpa tombol fisik** dan tanpa binary `adbd` eksternal.
//!
//! - Interface HP     : `usb0` -> `172.16.42.1/24`
//! - Port TCP debug   : `172.16.42.1:2323`
//! - Perintah         : `help`, `status`, `log`, `mounts`, `mem`, `apk-start`, `apk-stop`,
//!                      `apk-launch <pkg>`, `sh <cmd>`, `reboot-bootloader`, `reboot`, `poweroff`

use std::ffi::CString;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::os::raw::{c_char, c_int, c_ulong, c_void};
use std::os::unix::io::AsRawFd;
use std::path::Path;
use std::process::Command;
use std::thread;

use crate::{dockdroid, perf, sys};

const AF_INET: u16 = 2;
const SOCK_DGRAM: c_int = 2;
const SIOCSIFFLAGS: c_ulong = 0x8914;
const SIOCSIFADDR: c_ulong = 0x8916;
const SIOCSIFNETMASK: c_ulong = 0x891C;
const IFF_UP: i16 = 0x1;
const IFF_RUNNING: i16 = 0x40;
const SOL_SOCKET: c_int = 1;
const SO_BINDTODEVICE: c_int = 25;

#[repr(C)]
struct SockAddrIn {
    sin_family: u16,
    sin_port: u16,
    sin_addr: u32,
    sin_zero: [u8; 8],
}

#[repr(C)]
struct IfReqAddr {
    ifr_name: [u8; 16],
    ifr_addr: SockAddrIn,
}

#[repr(C)]
struct IfReqFlags {
    ifr_name: [u8; 16],
    ifr_flags: i16,
    _pad: [u8; 22],
}

extern "C" {
    fn mount(
        source: *const c_char,
        target: *const c_char,
        filesystemtype: *const c_char,
        mountflags: c_ulong,
        data: *const c_void,
    ) -> c_int;
    fn socket(domain: c_int, ty: c_int, protocol: c_int) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn setsockopt(fd: c_int, level: c_int, name: c_int, val: *const c_void, len: u32) -> c_int;
    fn symlink(target: *const c_char, linkpath: *const c_char) -> c_int;
}

fn write_sys(path: &str, val: &str) {
    let _ = fs::write(path, val);
}

fn find_udc() -> Option<String> {
    let entries = fs::read_dir("/sys/class/udc").ok()?;
    for ent in entries.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        if !name.is_empty() {
            return Some(name);
        }
    }
    None
}

fn setup_configfs_rndis() -> bool {
    let _ = fs::create_dir_all("/config");
    let c_src = CString::new("none").unwrap();
    let c_dst = CString::new("/config").unwrap();
    let c_type = CString::new("configfs").unwrap();
    unsafe {
        mount(c_src.as_ptr(), c_dst.as_ptr(), c_type.as_ptr(), 0, std::ptr::null());
    }

    let g = "/config/usb_gadget/rustos";
    if !Path::new("/config/usb_gadget").exists() {
        return false;
    }
    let _ = fs::create_dir_all(format!("{g}/strings/0x409"));
    let _ = fs::create_dir_all(format!("{g}/configs/c.1/strings/0x409"));
    let _ = fs::create_dir_all(format!("{g}/functions/rndis.usb0"));

    // Reset UDC jika sebelumnya sudah ter-bind
    write_sys(&format!("{g}/UDC"), "");

    write_sys(&format!("{g}/idVendor"), "0x1d6b");
    write_sys(&format!("{g}/idProduct"), "0x0104");
    write_sys(&format!("{g}/bcdDevice"), "0x0100");
    write_sys(&format!("{g}/bcdUSB"), "0x0200");
    write_sys(&format!("{g}/strings/0x409/serialnumber"), &os_hal::device::Device::get().usb_serial);
    write_sys(&format!("{g}/strings/0x409/manufacturer"), "Mini OS");
    write_sys(&format!("{g}/strings/0x409/product"), "Rust OS USB Debug");
    write_sys(&format!("{g}/configs/c.1/strings/0x409/configuration"), "RNDIS");
    write_sys(&format!("{g}/configs/c.1/MaxPower"), "500");
    // Pastikan batas arus SDP USB laptop dibuka penuh ke 500 mA (bukan 250 mA).
    os_hal::power::set_usb_current_limit_ua(500_000);

    // Windows RNDIS OS descriptors agar otomatis dikenali tanpa install driver manual
    write_sys(&format!("{g}/os_desc/use"), "1");
    write_sys(&format!("{g}/os_desc/b_vendor_code"), "0xcd");
    write_sys(&format!("{g}/os_desc/qw_sign"), "MSFT100");
    write_sys(&format!("{g}/functions/rndis.usb0/os_desc/interface.rndis/compatible_id"), "RNDIS");
    write_sys(&format!("{g}/functions/rndis.usb0/os_desc/interface.rndis/sub_compatible_id"), "5162001");

    let target = CString::new(format!("{g}/functions/rndis.usb0")).unwrap();
    let link = CString::new(format!("{g}/configs/c.1/rndis.usb0")).unwrap();
    unsafe {
        symlink(target.as_ptr(), link.as_ptr());
    }
    let cfg_t = CString::new(format!("{g}/configs/c.1")).unwrap();
    let cfg_l = CString::new(format!("{g}/os_desc/c.1")).unwrap();
    unsafe {
        symlink(cfg_t.as_ptr(), cfg_l.as_ptr());
    }

    if let Some(udc) = find_udc() {
        write_sys(&format!("{g}/UDC"), &udc);
        println!("[usb-dbg] RNDIS gadget bound ke UDC={}", udc);
        true
    } else {
        println!("[usb-dbg] /sys/class/udc kosong, gadget belum bisa bind.");
        false
    }
}

fn configure_usb0_ip(ip: [u8; 4], mask: [u8; 4]) -> bool {
    let fd = unsafe { socket(AF_INET as c_int, SOCK_DGRAM, 0) };
    if fd < 0 {
        return false;
    }
    let mut name = [0u8; 16];
    name[..4].copy_from_slice(b"usb0");

    let mut addr = IfReqAddr {
        ifr_name: name,
        ifr_addr: SockAddrIn {
            sin_family: AF_INET,
            sin_port: 0,
            sin_addr: u32::from_ne_bytes(ip),
            sin_zero: [0; 8],
        },
    };
    let mut netmask = IfReqAddr {
        ifr_name: name,
        ifr_addr: SockAddrIn {
            sin_family: AF_INET,
            sin_port: 0,
            sin_addr: u32::from_ne_bytes(mask),
            sin_zero: [0; 8],
        },
    };
    let mut flags = IfReqFlags {
        ifr_name: name,
        ifr_flags: IFF_UP | IFF_RUNNING,
        _pad: [0; 22],
    };

    let r1 = unsafe { ioctl(fd, SIOCSIFADDR, &mut addr) };
    let r2 = unsafe { ioctl(fd, SIOCSIFNETMASK, &mut netmask) };
    let r3 = unsafe { ioctl(fd, SIOCSIFFLAGS, &mut flags) };
    unsafe { close(fd) };
    r1 == 0 && r2 == 0 && r3 == 0
}

fn handle_client(stream: TcpStream) {
    let Ok(mut out) = stream.try_clone() else {
        return;
    };
    let reader = BufReader::new(stream);
    let _ = writeln!(out, "Mini OS USB Debug (172.16.42.1:2323)");
    let _ = writeln!(out, "Ketik 'help' untuk daftar perintah.");
    let _ = write!(out, "dbg> ");
    let _ = out.flush();

    for line in reader.lines().flatten() {
        let cmd = line.trim();
        match cmd {
            "" => {}
            "help" => {
                let _ = writeln!(
                    out,
                    "help | status | log | mounts | mem | parts | ls [path] | cat <path> | boot-os | apk-start | apk-stop | apk-launch <pkg> | sh <cmd> | reboot-bootloader | reboot | poweroff | exit"
                );
            }
            "boot-os" => {
                let _ = fs::write("/run/charger_boot_os", "1");
                let _ = writeln!(out, "Sinyal keluar dari mode charging dikirim.");
            }
            "parts" => {
                if let Ok(entries) = fs::read_dir("/sys/class/block") {
                    for ent in entries.flatten() {
                        let name = ent.file_name().to_string_lossy().to_string();
                        let uev = fs::read_to_string(ent.path().join("uevent")).unwrap_or_default();
                        let part = uev.lines().find(|l| l.starts_with("PARTNAME=")).unwrap_or("");
                        let dev = uev.lines().find(|l| l.starts_with("DEVNAME=")).unwrap_or("");
                        if !part.is_empty() || name.starts_with("mmcblk") {
                            let _ = writeln!(out, "{} {} {}", name, dev, part);
                        }
                    }
                }
            }
            s if s == "ls" || s.starts_with("ls ") => {
                let p = if s == "ls" { "/" } else { s.trim_start_matches("ls ").trim() };
                match fs::read_dir(p) {
                    Ok(entries) => {
                        let mut names: Vec<String> = entries
                            .flatten()
                            .map(|e| {
                                let n = e.file_name().to_string_lossy().to_string();
                                let tag = e.file_type().ok().map(|t| if t.is_dir() { "/" } else if t.is_symlink() { "@" } else { "" }).unwrap_or("");
                                format!("{n}{tag}")
                            })
                            .collect();
                        names.sort();
                        let _ = writeln!(out, "{}", names.join("  "));
                    }
                    Err(e) => {
                        let _ = writeln!(out, "ls {} err: {}", p, e);
                    }
                }
            }
            s if s.starts_with("cat ") => {
                let p = s.trim_start_matches("cat ").trim();
                match fs::read_to_string(p) {
                    Ok(c) => {
                        let _ = write!(out, "{}", c);
                        if !c.ends_with('\n') { let _ = writeln!(out); }
                    }
                    Err(e) => { let _ = writeln!(out, "cat {} err: {}", p, e); }
                }
            }
            "status" => {
                let _ = writeln!(out, "DockDroid: {}", dockdroid::status_summary());
                let _ = writeln!(
                    out,
                    "boot_ok: {}",
                    Path::new("/run/dockdroid/boot_ok").exists()
                );
                let _ = writeln!(
                    out,
                    "dockdroid_bin: root={} usr_local={}",
                    Path::new("/root/dockdroid").exists(),
                    Path::new("/usr/local/bin/dockdroid").exists()
                );
            }
            "log" => {
                for p in ["/run/os-hw-report.txt", "/root/dockdroid_boot.log", "/tmp/dd.log"] {
                    let _ = writeln!(out, "=== {} ===", p);
                    match fs::read_to_string(p) {
                        Ok(c) => {
                            let _ = write!(out, "{}", c);
                            if !c.ends_with('\n') {
                                let _ = writeln!(out);
                            }
                        }
                        Err(e) => {
                            let _ = writeln!(out, "(tidak ada: {})", e);
                        }
                    }
                }
            }
            "mounts" => {
                let m = fs::read_to_string("/proc/mounts").unwrap_or_default();
                let _ = write!(out, "{}", m);
            }
            "mem" => {
                let m = fs::read_to_string("/proc/meminfo").unwrap_or_default();
                for l in m.lines().take(12) {
                    let _ = writeln!(out, "{}", l);
                }
            }
            "apk-start" => {
                dockdroid::spawn_preboot();
                let _ = writeln!(out, "DockDroid pre-boot dimulai.");
            }
            "apk-stop" => {
                dockdroid::stop_container();
                let _ = writeln!(out, "DockDroid dihentikan.");
            }
            s if s.starts_with("apk-launch ") => {
                let pkg = s.trim_start_matches("apk-launch ").trim();
                if !pkg.is_empty() {
                    perf::boost_temporarily(4000);
                    dockdroid::launch_app(pkg.to_string());
                    let _ = writeln!(out, "Launching {}", pkg);
                }
            }
            s if s.starts_with("sh ") => {
                let sh_cmd = s.trim_start_matches("sh ");
                match Command::new("/bin/sh").args(["-c", sh_cmd]).output() {
                    Ok(o) => {
                        let _ = out.write_all(&o.stdout);
                        let _ = out.write_all(&o.stderr);
                        let _ = writeln!(out, "[exit={:?}]", o.status.code());
                    }
                    Err(e) => {
                        let _ = writeln!(out, "sh error: {}", e);
                    }
                }
            }
            "reboot-bootloader" => {
                let _ = writeln!(out, "Rebooting ke fastboot bootloader...");
                let _ = out.flush();
                sys::system_reboot_bootloader();
            }
            "reboot" => {
                let _ = writeln!(out, "Rebooting...");
                let _ = out.flush();
                sys::system_reboot();
            }
            "poweroff" => {
                let _ = writeln!(out, "Powering off...");
                let _ = out.flush();
                sys::system_poweroff();
            }
            "exit" | "quit" => break,
            other => {
                let _ = writeln!(out, "Perintah tidak dikenal: '{}'", other);
            }
        }
        let _ = write!(out, "dbg> ");
        let _ = out.flush();
    }
}

/// Server debug memberi shell root tanpa sandi, jadi hanya boleh dicapai lewat kabel USB.
/// Diikat ke interface, bukan ke alamat: Linux menerima paket ke 172.16.42.1 dari interface
/// mana pun, termasuk Wi-Fi dan container Android.
fn listen_on_usb() -> std::io::Result<TcpListener> {
    let listener = TcpListener::bind("0.0.0.0:2323")?;
    let name = b"usb0\0";
    let rc = unsafe {
        setsockopt(listener.as_raw_fd(), SOL_SOCKET, SO_BINDTODEVICE, name.as_ptr().cast(), name.len() as u32)
    };
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(listener)
}

/// Nyalakan USB RNDIS gadget + server TCP debug non-blocking di background thread.
pub fn start_usb_debug_async() {
    thread::spawn(|| {
        let bound = setup_configfs_rndis();
        if bound {
            for _ in 0..20 {
                if Path::new("/sys/class/net/usb0").exists() {
                    if configure_usb0_ip([172, 16, 42, 1], [255, 255, 255, 0]) {
                        println!("[usb-dbg] usb0 aktif di 172.16.42.1/24");
                    }
                    break;
                }
                thread::sleep(std::time::Duration::from_millis(200));
            }
        }
        let mut told = false;
        let listener = loop {
            match listen_on_usb() {
                Ok(l) => break l,
                Err(e) => {
                    if !told {
                        println!("[usb-dbg] Port 2323 menunggu usb0: {e}");
                        told = true;
                    }
                    thread::sleep(std::time::Duration::from_secs(2));
                }
            }
        };
        println!("[usb-dbg] Debug TCP server aktif di port 2323, hanya lewat usb0.");
        for stream in listener.incoming().flatten() {
            thread::spawn(move || handle_client(stream));
        }
    });
}
