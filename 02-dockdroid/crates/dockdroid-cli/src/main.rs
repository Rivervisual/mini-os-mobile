//! dockdroid: runner container Android ringan.
//! Pemakaian: dockdroid start [--system IMG] [--vendor IMG] [--data DIR] [--run DIR] [--root DIR] [--freeze-delay-ms N] [--ram-cap-mb N] [--cpus LIST]
mod lifecycle;

use dockdroid_core::{Action, Config, FocusEvent, Policy};
use std::time::{Duration, Instant};

const USAGE: &str = "dockdroid <start|up|launch <pkg>|status|stop|exec [--uid N] <pid> <cmd...>|version> [opsi]";

fn main() {
    let mut args = std::env::args().skip(1);
    let code = match args.next().as_deref() {
        Some("start") => match Config::from_args(args).and_then(|c| start(&c)) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("dockdroid: {e}");
                1
            }
        },
        Some("up") => match lifecycle::up() {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("dockdroid up: {e}");
                1
            }
        },
        Some("launch") => match args.next() {
            Some(pkg) => match lifecycle::launch(&pkg) {
                Ok(()) => 0,
                Err(e) => {
                    eprintln!("dockdroid launch: {e}");
                    1
                }
            },
            None => {
                eprintln!("pemakaian: dockdroid launch <pkg>");
                2
            }
        },
        Some("status") => {
            println!("{}", lifecycle::status());
            0
        }
        Some("stop") => match lifecycle::stop() {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("dockdroid stop: {e}");
                1
            }
        },
        Some("exec") => match exec_in_guest(args) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("dockdroid exec: {e}");
                1
            }
        },
        Some("version") => {
            println!("dockdroid {}", env!("CARGO_PKG_VERSION"));
            0
        }
        _ => {
            eprintln!("{USAGE}");
            2
        }
    };
    std::process::exit(code);
}

fn start(cfg: &Config) -> Result<(), String> {
    std::fs::create_dir_all(&cfg.run_dir).map_err(|e| e.to_string())?;
    let cg = dockdroid_power::AppCg::create("android").map_err(|e| format!("cgroup: {e}"))?;
    eprintln!("dockdroid: freezer backend = {:?}, resource_v2 = {}", cg.backend(), cg.resource_is_v2());
    if cfg.ram_cap_mb > 0 {
        let high_mb = (cfg.ram_cap_mb * 3) / 4;
        if let Err(e) = cg.set_memory_limits(high_mb, cfg.ram_cap_mb) {
            eprintln!("dockdroid: memory limit warning: {e}");
        } else {
            eprintln!("dockdroid: cgroup RAM cap = {}M (high={}M)", cfg.ram_cap_mb, high_mb);
        }
    }
    if let Some(cpus) = &cfg.cpus {
        if let Err(e) = cg.pin_cores(cpus) {
            eprintln!("dockdroid: cpuset warning: {e}");
        } else {
            eprintln!("dockdroid: cpuset pinned to {cpus}");
        }
    }

    let mut notif = dockdroid_notify::Bridge::open(&cfg.run_dir.join("notif.sock")).map_err(|e| e.to_string())?;
    let pid = dockdroid_container::spawn(cfg).map_err(|e| format!("spawn: {e}"))?;
    let pid_file = cfg.run_dir.join("guest.pid");
    let _ = std::fs::write(&pid_file, pid.as_raw().to_string());
    eprintln!("dockdroid: guest pid = {}", pid.as_raw());
    if cfg.net {
        let ncfg = dockdroid_net::NetConfig::default();
        match dockdroid_net::setup_veth(&ncfg, pid.as_raw() as u32) {
            Ok(()) => {
                eprintln!("dockdroid: net {} ({}/{}) <-> {} ready", ncfg.host_if, ncfg.host_ip, ncfg.prefix_len, ncfg.guest_if);
                if let Err(e) = configure_guest_net(&ncfg, pid.as_raw() as u32) {
                    eprintln!("dockdroid: guest net config warning: {e}");
                } else {
                    eprintln!("dockdroid: guest {} configured ({}/{}, gw {})", ncfg.guest_if, ncfg.guest_ip, ncfg.prefix_len, ncfg.host_ip);
                }
            }
            Err(e) => eprintln!("dockdroid: net setup failed: {e}"),
        }
    }
    cg.attach(pid.as_raw() as u32).map_err(|e| format!("attach: {e}"))?;

    let ctl = cfg.run_dir.join("ctl");
    let mut br = loop {
        match dockdroid_display::Bridge::connect(&ctl) {
            Ok(b) => break b,
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    };

    let t0 = Instant::now();
    let mut policy = Policy::new(cfg.freeze_delay_ms);
    let mut last_mem_check = 0u64;
    let mut reclaimed_at: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
    loop {
        let now = t0.elapsed().as_millis() as u64;
        let mut acts = Vec::new();
        let mut stop_requested = false;
        while let Some(ev) = br.next_event() {
            match ev {
                FocusEvent::SetRamCap(mb) => {
                    let high_mb = (mb * 3) / 4;
                    match cg.set_memory_limits(high_mb, mb) {
                        Ok(()) => eprintln!("dockdroid: RAM cap updated -> {}M (high={}M)", mb, high_mb),
                        Err(e) => eprintln!("dockdroid: RAM cap {mb}M gagal: {e}"),
                    }
                }
                FocusEvent::Stop => {
                    stop_requested = true;
                    break;
                }
                FocusEvent::Focused(_) => {
                    // Thaw selalu idempoten agar tidak pernah desync dengan fallback sysfs.
                    let _ = policy.on_event(&ev, now);
                    acts.push(Action::Thaw);
                }
                other => acts.extend(policy.on_event(&other, now)),
            }
        }
        if stop_requested {
            eprintln!("dockdroid: stop requested, cleaning up container...");
            let _ = cg.kill_all();
            let _ = std::fs::remove_file(&pid_file);
            return Ok(());
        }

        acts.extend(policy.tick(now));
        // Notifikasi masuk: bangunkan guest agar bisa memproses push berikutnya.
        for n in notif.pump().map_err(|e| e.to_string())? {
            dockdroid_notify::forward(&n);
            if let Some(a) = policy.thaw() {
                acts.push(a);
            }
        }
        for a in acts {
            match a {
                Action::Freeze => {
                    if let Err(e) = cg.freeze() {
                        eprintln!("dockdroid: freeze warning: {e}");
                    } else if dockdroid_power::mem_available_mb().map_or(false, |m| m < 350) {
                        // Hanya reclaim ke ZRAM saat RAM host mulai sempit (<350 MB),
                        // agar launch berikutnya tetap instan saat RAM masih lega.
                        let _ = cg.compress("32M");
                    }
                }
                Action::Thaw => {
                    if let Err(e) = cg.thaw() {
                        eprintln!("dockdroid: thaw warning: {e}");
                    }
                }
            }
        }

        // Pengatur RAM Mini OS: reclaim app beku/cached ke zram dulu, matikan hanya sebagai pilihan terakhir.
        if now.saturating_sub(last_mem_check) >= 2000 {
            last_mem_check = now;
            manage_memory(cg.path(), now, &mut reclaimed_at);
        }

        // Watchdog: cek apakah proses guest mati tak terduga (non-blocking waitpid).
        #[cfg(target_os = "linux")]
        {
            let mut status: libc::c_int = 0;
            let w = unsafe { libc::waitpid(pid.as_raw(), &mut status, libc::WNOHANG) };
            if w == pid.as_raw() {
                eprintln!("dockdroid: guest pid {} exited (status={}), cleaning up", pid.as_raw(), status);
                let _ = std::fs::remove_file(&pid_file);
                return Ok(());
            }
        }

        // Event-driven poll() pada ctl + notif socket (0% CPU saat idle, <1ms thaw latency).
        let now2 = t0.elapsed().as_millis() as u64;
        let timeout_ms: i32 = match policy.next_timeout_ms(now2) {
            Some(ms) => (ms.min(500) as i32).max(1),
            None => 500,
        };
        #[cfg(target_os = "linux")]
        {
            let mut pfds = [
                libc::pollfd { fd: br.as_raw_fd(), events: libc::POLLIN, revents: 0 },
                libc::pollfd { fd: notif.as_raw_fd(), events: libc::POLLIN, revents: 0 },
            ];
            let rc = unsafe { libc::poll(pfds.as_mut_ptr(), pfds.len() as libc::nfds_t, timeout_ms) };
            if rc > 0 && (pfds[0].revents & (libc::POLLHUP | libc::POLLERR)) != 0 {
                // Jika shell reconnect / menutup ctl, coba sambung ulang singkat.
                if let Ok(new_br) = dockdroid_display::Bridge::connect(&ctl) {
                    br = new_br;
                }
            }
        }
        #[cfg(not(target_os = "linux"))]
        std::thread::sleep(Duration::from_millis(timeout_ms as u64));
    }
}

/// Pengatur RAM ringan berbasis `MemAvailable`, `SwapFree`, PSI, dan `oom_score_adj`.
/// 1. Saat RAM mulai sempit (< 450 MB atau PSI >= 1.5), dorong memori app beku/cached ke zram lewat `/proc/<pid>/reclaim`.
/// 2. Hanya saat kritis (< 220 MB dan (SwapFree < 150 MB atau PSI >= 10.0)), matikan satu app latar (`oom_score_adj >= 900`).
#[cfg(target_os = "linux")]
fn manage_memory(
    cg_path: &std::path::Path,
    now_ms: u64,
    reclaimed_at: &mut std::collections::HashMap<u32, u64>,
) {
    let Some(avail_mb) = dockdroid_power::mem_available_mb() else {
        return;
    };
    let swap_free = dockdroid_power::swap_free_mb().unwrap_or(u64::MAX);
    let psi = dockdroid_power::psi_memory_avg10().unwrap_or(0.0);

    let need_reclaim = avail_mb < 450 || psi >= 1.5;
    if !need_reclaim {
        return;
    }

    let procs = dockdroid_power::list_app_candidates(cg_path);
    if procs.is_empty() {
        return;
    }

    // Tahap 1: reclaim app yang sudah beku atau cached ke zram (maks tiap 15 detik per PID).
    for p in &procs {
        if !(p.frozen || p.oom_score_adj >= 900) {
            continue;
        }
        if let Some(&prev) = reclaimed_at.get(&p.pid) {
            if now_ms.saturating_sub(prev) < 15_000 {
                continue;
            }
        }
        if dockdroid_power::reclaim_pid(p.pid, "anon").is_ok() {
            reclaimed_at.insert(p.pid, now_ms);
            eprintln!(
                "dockdroid: mem reclaim pid={} oom={} frozen={} avail={}M swap_free={}M psi={:.2}",
                p.pid, p.oom_score_adj, p.frozen, avail_mb, swap_free, psi
            );
        }
    }

    // Tahap 2: bunuh satu app latar hanya bila RAM & swap benar-benar kritis.
    if avail_mb < 220 && (swap_free < 150 || psi >= 10.0) {
        if let Some(victim) = dockdroid_power::pick_kill_candidate(&procs, 900) {
            eprintln!(
                "dockdroid: mem kill pid={} oom={} avail={}M swap_free={}M psi={:.2}",
                victim.pid, victim.oom_score_adj, avail_mb, swap_free, psi
            );
            unsafe { libc::kill(victim.pid as i32, libc::SIGKILL) };
            reclaimed_at.remove(&victim.pid);
        }
    }

    if reclaimed_at.len() > 256 {
        reclaimed_at.retain(|_, t| now_ms.saturating_sub(*t) < 60_000);
    }
}

#[cfg(not(target_os = "linux"))]
fn manage_memory(
    _cg_path: &std::path::Path,
    _now_ms: u64,
    _reclaimed_at: &mut std::collections::HashMap<u32, u64>,
) {}

/// Masuk ke network namespace guest (lewat fork + setns) lalu jalankan `setup_guest_net`.
#[cfg(target_os = "linux")]
fn configure_guest_net(ncfg: &dockdroid_net::NetConfig, guest_pid: u32) -> Result<(), String> {
    use std::fs::OpenOptions;
    use std::os::unix::io::AsRawFd;

    let net_ns = format!("/proc/{guest_pid}/ns/net");
    let f = OpenOptions::new().read(true).open(&net_ns).map_err(|e| format!("open {net_ns}: {e}"))?;
    let child = unsafe { libc::fork() };
    if child < 0 {
        return Err(format!("fork: {}", std::io::Error::last_os_error()));
    }
    if child == 0 {
        if unsafe { libc::setns(f.as_raw_fd(), 0) } != 0 {
            unsafe { libc::_exit(2) };
        }
        let code = if dockdroid_net::setup_guest_net(ncfg).is_ok() { 0 } else { 1 };
        unsafe { libc::_exit(code) };
    }
    let mut status: libc::c_int = 0;
    unsafe { libc::waitpid(child, &mut status, 0) };
    if libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0 {
        Ok(())
    } else {
        Err(format!("guest net setup exited with status={status}"))
    }
}

#[cfg(not(target_os = "linux"))]
fn configure_guest_net(_ncfg: &dockdroid_net::NetConfig, _guest_pid: u32) -> Result<(), String> {
    Ok(())
}

/// Masuk ke namespace container `pid` dan jalankan perintah (pengganti `lxc-attach` / `nsenter`).
#[cfg(target_os = "linux")]
fn exec_in_guest(mut args: impl Iterator<Item = String>) -> Result<i32, String> {
    use std::ffi::CString;
    use std::fs::OpenOptions;
    use std::os::unix::io::AsRawFd;

    let first = args.next().ok_or("pid diperlukan")?;
    let (uid_opt, pid_str) = if first == "--uid" {
        let uid: u32 = args
            .next()
            .ok_or("nilai --uid diperlukan")?
            .parse()
            .map_err(|_| "uid tidak valid")?;
        let p = args.next().ok_or("pid diperlukan")?;
        (Some(uid), p)
    } else if let Some(rest) = first.strip_prefix("--uid=") {
        let uid: u32 = rest.parse().map_err(|_| "uid tidak valid")?;
        let p = args.next().ok_or("pid diperlukan")?;
        (Some(uid), p)
    } else {
        (None, first)
    };
    let pid: u32 = pid_str.parse().map_err(|_| "pid tidak valid")?;
    let cmd: Vec<CString> = args
        .map(|s| CString::new(s).map_err(|_| "argumen mengandung NUL".to_string()))
        .collect::<Result<_, _>>()?;
    if cmd.is_empty() {
        return Err("perintah diperlukan".into());
    }

    // Urutan penting: user/ipc/uts/net/pid/mnt (mnt terakhir agar path /proc tetap terbaca).
    for ns in ["ipc", "uts", "net", "pid", "mnt"] {
        let p = format!("/proc/{pid}/ns/{ns}");
        let f = OpenOptions::new().read(true).open(&p).map_err(|e| format!("open {p}: {e}"))?;
        if unsafe { libc::setns(f.as_raw_fd(), 0) } != 0 {
            return Err(format!("setns {ns}: {}", std::io::Error::last_os_error()));
        }
    }
    // fork diperlukan agar proses anak benar-benar masuk ke PID namespace baru.
    let child = unsafe { libc::fork() };
    if child < 0 {
        return Err(format!("fork: {}", std::io::Error::last_os_error()));
    }
    if child == 0 {
        let mut ptrs: Vec<*const libc::c_char> = cmd.iter().map(|c| c.as_ptr()).collect();
        ptrs.push(std::ptr::null());
        unsafe {
            libc::chdir(b"/\0".as_ptr() as *const libc::c_char);
            if let Some(uid) = uid_opt {
                if libc::setgid(uid) != 0 || libc::setuid(uid) != 0 {
                    libc::_exit(126);
                }
            }
            libc::setenv(b"PATH\0".as_ptr() as *const libc::c_char, b"/system/bin:/system/xbin:/vendor/bin\0".as_ptr() as *const libc::c_char, 1);
            libc::setenv(b"ANDROID_ROOT\0".as_ptr() as *const libc::c_char, b"/system\0".as_ptr() as *const libc::c_char, 1);
            libc::setenv(b"ANDROID_DATA\0".as_ptr() as *const libc::c_char, b"/data\0".as_ptr() as *const libc::c_char, 1);
            libc::execv(cmd[0].as_ptr(), ptrs.as_ptr());
            libc::_exit(127);
        }
    }
    let mut status: libc::c_int = 0;
    unsafe { libc::waitpid(child, &mut status, 0) };
    if libc::WIFEXITED(status) {
        Ok(libc::WEXITSTATUS(status))
    } else {
        Ok(128)
    }
}

#[cfg(not(target_os = "linux"))]
fn exec_in_guest(_args: impl Iterator<Item = String>) -> Result<i32, String> {
    Err("exec hanya tersedia di Linux".into())
}
