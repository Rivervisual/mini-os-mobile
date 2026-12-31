//! Pemeriksaan rute default, DNS fallback, dan kontrol DHCP (`udhcpc`).

use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use super::{current_wifi_status, resolve_bin};

fn has_default_route(iface: &str) -> bool {
    fs::read_to_string("/proc/net/route")
        .map(|t| {
            t.lines().any(|l| {
                let mut f = l.split_whitespace();
                f.next() == Some(iface) && f.next() == Some("00000000")
            })
        })
        .unwrap_or(false)
}

const FALLBACK_DNS: [&str; 2] = ["1.1.1.1", "8.8.8.8"];

/// DNS milik router kadang tidak menjawab; musl menanyai semua server sekaligus,
/// jadi cadangan publik cukup ditambahkan di belakang. `None` bila sudah lengkap.
pub(super) fn with_fallback_dns(conf: &str) -> Option<String> {
    let mut out = conf.trim_end().to_string();
    let mut changed = false;
    for dns in FALLBACK_DNS {
        if !conf.lines().any(|l| l.split_whitespace().eq(["nameserver", dns])) {
            out.push_str(&format!("\nnameserver {dns}"));
            changed = true;
        }
    }
    changed.then(|| format!("{}\n", out.trim_start()))
}

fn add_fallback_dns() {
    let conf = fs::read_to_string("/etc/resolv.conf").unwrap_or_default();
    if let Some(new) = with_fallback_dns(&conf) {
        let _ = fs::write("/etc/resolv.conf", new);
    }
}

/// Pastikan jaringan untuk `iface` (DHCP IPv4, `ip_forward`, NAT `iptables-legacy` untuk `dock0`,
/// dan sinkronisasi jam NTP sekali per boot) aktif & idempoten.
pub fn ensure_wifi_network_ready(iface: &str) -> Option<String> {
    let (ssid, mut ip) = current_wifi_status(iface);

    // wpa_supplicant bisa pindah sendiri ke jaringan tersimpan lain: IP lama harus dibuang.
    static LAST_SSID: Mutex<Option<String>> = Mutex::new(None);
    let changed = match (LAST_SSID.lock(), &ssid) {
        (Ok(mut last), Some(now)) => {
            let changed = last.as_ref().is_some_and(|prev| prev != now);
            *last = Some(now.clone());
            changed
        }
        _ => false,
    };
    if changed {
        reset_dhcp(iface);
        ip = None;
    }

    // udhcpc dibiarkan hidup sebagai daemon supaya lease diperpanjang otomatis.
    let running = dhcp_pid(iface).is_some();
    if !running || (ip.is_some() && !has_default_route(iface)) {
        stop_dhcp(iface);
        // Power save Pronto sering membuat koneksi putus-nyambung.
        let iw_bin = resolve_bin("/usr/sbin/iw", "iw");
        let _ = Command::new(&iw_bin)
            .args(["dev", iface, "set", "power_save", "off"])
            .status();
        let dhcp_bin = resolve_bin("/sbin/udhcpc", "udhcpc");
        let pid_file = dhcp_pid_file(iface);
        let _ = Command::new(&dhcp_bin)
            .args(["-i", iface, "-b", "-t", "5", "-p", &pid_file])
            .status();
        ip = current_wifi_status(iface).1;
    }

    add_fallback_dns();

    let _ = fs::write("/proc/sys/net/ipv4/ip_forward", "1");
    let ipt = resolve_bin("/usr/sbin/iptables-legacy", "iptables");
    let ensure_rule = |check_args: &[&str], add_args: &[&str]| {
        let exists = Command::new(&ipt)
            .args(check_args)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !exists {
            let _ = Command::new(&ipt).args(add_args).status();
        }
    };
    ensure_rule(
        &["-t", "nat", "-C", "POSTROUTING", "-s", "192.168.250.0/24", "-o", iface, "-j", "MASQUERADE"],
        &["-t", "nat", "-A", "POSTROUTING", "-s", "192.168.250.0/24", "-o", iface, "-j", "MASQUERADE"],
    );
    ensure_rule(
        &["-C", "FORWARD", "-i", "dock0", "-o", iface, "-j", "ACCEPT"],
        &["-I", "FORWARD", "1", "-i", "dock0", "-o", iface, "-j", "ACCEPT"],
    );
    ensure_rule(
        &["-C", "FORWARD", "-i", iface, "-o", "dock0", "-m", "state", "--state", "RELATED,ESTABLISHED", "-j", "ACCEPT"],
        &["-I", "FORWARD", "1", "-i", iface, "-o", "dock0", "-m", "state", "--state", "RELATED,ESTABLISHED", "-j", "ACCEPT"],
    );

    // Sync jam sekali per boot (RTC bisa meleset berbulan-bulan, bukan hanya 1970),
    // agar HTTPS/TLS tidak gagal. Kalau gagal, dicoba lagi di poll berikutnya.
    static TIME_SYNCED: AtomicBool = AtomicBool::new(false);
    if !TIME_SYNCED.load(Ordering::SeqCst) && has_default_route(iface) {
        let ntpd_bin = resolve_bin("/usr/sbin/ntpd", "ntpd");
        // `ntpd -q` menunggu tanpa batas kalau server tak terjangkau, jadi dibatasi 10 detik.
        if let Ok(mut child) = Command::new(&ntpd_bin)
            .args(["-q", "-n", "-p", "162.159.200.1"])
            .spawn()
        {
            for _ in 0..20 {
                match child.try_wait() {
                    Ok(None) => std::thread::sleep(std::time::Duration::from_millis(500)),
                    Ok(Some(status)) => {
                        TIME_SYNCED.store(status.success(), Ordering::SeqCst);
                        if status.success() {
                            crate::clock::remember();
                        }
                        break;
                    }
                    Err(_) => break,
                }
            }
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    ip
}


fn dhcp_pid_file(iface: &str) -> String {
    format!("/run/udhcpc.{iface}.pid")
}

fn dhcp_pid(iface: &str) -> Option<u32> {
    let pid: u32 = fs::read_to_string(dhcp_pid_file(iface)).ok()?.trim().parse().ok()?;
    let cmdline = fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    String::from_utf8_lossy(&cmdline).contains("udhcpc").then_some(pid)
}

pub(super) fn stop_dhcp(iface: &str) {
    if let Some(pid) = dhcp_pid(iface) {
        let kill_bin = resolve_bin("/bin/kill", "kill");
        let _ = Command::new(&kill_bin).arg(pid.to_string()).status();
    }
    let _ = fs::remove_file(dhcp_pid_file(iface));
}

/// Hentikan DHCP dan buang IP supaya lease diminta ulang dari awal.
pub(super) fn reset_dhcp(iface: &str) {
    stop_dhcp(iface);
    let ip_bin = resolve_bin("/sbin/ip", "ip");
    let _ = Command::new(&ip_bin)
        .args(["addr", "flush", "dev", iface])
        .status();
}
