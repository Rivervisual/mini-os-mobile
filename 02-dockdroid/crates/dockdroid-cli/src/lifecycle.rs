//! Orkestrasi lifecycle container DockDroid (`up`, `launch`, `status`, `stop`).
//! Memindahkan logika skrip shell dari `os-init/src/dockdroid.rs` ke satu pintu di CLI `dockdroid`.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const RUN_DIR: &str = "/run/dockdroid";
pub const GUEST_PID_FILE: &str = "/run/dockdroid/guest.pid";
pub const BOOT_OK_FILE: &str = "/run/dockdroid/boot_ok";
pub const CTL_SOCK: &str = "/run/dockdroid/ctl";
pub const CG_ANDROID_DIR: &str = "/sys/fs/cgroup/dockdroid/android";
pub const CG_FREEZER_V1: &str = "/sys/fs/cgroup/freezer/dockdroid/android/freezer.state";
const BOOT_LOG: &str = "/root/dockdroid_boot.log";

fn log_line(msg: &str) {
    let line = format!("[dockdroid-up] {msg}\n");
    eprint!("{line}");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(BOOT_LOG) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn self_exe() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.to_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "/var/lib/dockdroid/dockdroid".to_string())
}

fn guest_pid_alive() -> Option<u32> {
    let s = fs::read_to_string(GUEST_PID_FILE).ok()?;
    let pid: u32 = s.trim().parse().ok()?;
    if pid > 0 && Path::new(&format!("/proc/{pid}")).exists() {
        Some(pid)
    } else {
        None
    }
}

fn exec_guest_status(dd_bin: &str, gpid: u32, uid: Option<u32>, cmd: &[&str]) -> bool {
    let pid_s = gpid.to_string();
    let mut c = Command::new(dd_bin);
    c.arg("exec");
    if let Some(u) = uid {
        c.args(["--uid", &u.to_string()]);
    }
    c.arg(&pid_s).args(cmd);
    c.stdout(Stdio::null()).stderr(Stdio::null());
    c.status().map(|s| s.success()).unwrap_or(false)
}

fn exec_guest_out(dd_bin: &str, gpid: u32, uid: Option<u32>, cmd: &[&str]) -> Option<String> {
    let pid_s = gpid.to_string();
    let mut c = Command::new(dd_bin);
    c.arg("exec");
    if let Some(u) = uid {
        c.args(["--uid", &u.to_string()]);
    }
    c.arg(&pid_s).args(cmd);
    c.stderr(Stdio::null());
    let out = c.output().ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn set_mode(path: &str, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
}

#[cfg(not(target_os = "linux"))]
fn set_mode(_path: &str, _mode: u32) {}

#[cfg(target_os = "linux")]
fn ensure_symlink(target: &str, link: &str) {
    let _ = fs::remove_file(link);
    let _ = std::os::unix::fs::symlink(target, link);
}

#[cfg(not(target_os = "linux"))]
fn ensure_symlink(_target: &str, _link: &str) {}

fn write_prop_file() {
    let base_prop = "/var/lib/dockdroid/dockdroid.prop";
    let dst = "/tmp/dd.prop";
    let mut content = fs::read_to_string(base_prop).unwrap_or_default();
    if content.contains("DockDroid Low-RAM") {
        return;
    }

    content.push_str(
        r#"
# === DockDroid Low-RAM tuning (stabil & cepat untuk perangkat 2 GB RAM) ===
ro.config.low_ram=false
ro.lmk.use_minfree_levels=false
dalvik.vm.heapstartsize=8m
dalvik.vm.heapgrowthlimit=192m
dalvik.vm.heapsize=384m
dalvik.vm.heapminfree=2m
dalvik.vm.heapmaxfree=8m
dalvik.vm.heaptargetutilization=0.75
ro.statsd.enable=false
persist.traced.enable=0
persist.logd.size=64K
persist.waydroid.multi_windows=false
qemu.hw.mainkeys=1
"#,
    );

    let egl = std::env::var("DD_EGL").unwrap_or_default();
    let gpu_nodes = std::env::var("DD_GPU_NODES").unwrap_or_default();
    let gpu_props = std::env::var("DD_GPU_PROPS").unwrap_or_default();
    let lcd_dpi = std::env::var("DD_LCD_DPI").unwrap_or_else(|_| "320".to_string());
    let audio_hal_env = std::env::var("DD_AUDIO_HAL").unwrap_or_default();
    let audio_hal = if audio_hal_env.trim().is_empty() {
        "default"
    } else {
        audio_hal_env.trim()
    };
    let camera_backend = std::env::var("DD_CAMERA_BACKEND").unwrap_or_default();

    // Hapus override lama sebelum menyuntik profil aktif dari os-hal.
    let mut filtered: Vec<String> = content
        .lines()
        .filter(|l| {
            !l.starts_with("ro.hardware.egl=")
                && !l.starts_with("ro.hardware.vulkan=")
                && !l.starts_with("ro.hardware.gralloc=")
                && !l.starts_with("ro.hardware.audio.primary=")
                && !l.starts_with("ro.sf.lcd_density=")
        })
        .map(|s| s.to_string())
        .collect();

    let first_node = gpu_nodes.split_whitespace().next().unwrap_or("");
    let gpu_node_path = format!("/dev/{first_node}");
    set_mode("/dev/ashmem", 0o666);
    set_mode("/dev/ion", 0o666);
    if !first_node.is_empty() {
        set_mode(&gpu_node_path, 0o666);
    }

    let gpu_ovl = if Path::new("/var/lib/dockdroid/overlays/gpu-overlay").is_dir() {
        "/var/lib/dockdroid/overlays/gpu-overlay"
    } else {
        "/var/lib/dockdroid/gpu-overlay"
    };
    let egl_so = format!("{gpu_ovl}/lib64/egl/libEGL_{egl}.so");
    let gles_so = format!("{gpu_ovl}/lib64/egl/libGLES_{egl}.so");
    let has_egl = Path::new(&egl_so).exists() || Path::new(&gles_so).exists();
    if !egl.is_empty() && !first_node.is_empty() && Path::new(&gpu_node_path).exists() && has_egl {
        let _ = fs::write("/sys/module/firmware_class/parameters/path", "/vendor/firmware");
        filtered.push(format!("ro.hardware.egl={egl}"));
        filtered.push(format!("ro.hardware.vulkan={egl}"));
        if let Ok(entries) = fs::read_dir(format!("{gpu_ovl}/lib64/hw")) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if let Some(mid) = name.strip_prefix("gralloc.").and_then(|s| s.strip_suffix(".so")) {
                    if mid.starts_with("msm") || mid.starts_with("mt") || mid.starts_with("exynos") {
                        filtered.push(format!("ro.hardware.gralloc={mid}"));
                        break;
                    }
                }
            }
        }
        for p in gpu_props.split_whitespace() {
            filtered.push(p.to_string());
        }
        log_line(&format!("GPU hardware {egl} aktif -> EGL/Vulkan/gralloc hardware"));
    } else {
        filtered.push("ro.hardware.egl=angle".to_string());
        filtered.push("ro.hardware.vulkan=pastel".to_string());
    }
    log_line(&format!("Audio HAL dari os-hal: {audio_hal}"));
    filtered.push(format!("ro.hardware.audio.primary={audio_hal}"));
    if !camera_backend.trim().is_empty() {
        log_line(&format!("Camera backend dari os-hal: {}", camera_backend.trim()));
    }
    log_line(&format!("LCD density dari os-hal: {lcd_dpi} dpi"));
    filtered.push(format!("ro.sf.lcd_density={lcd_dpi}"));

    let mut out = filtered.join("\n");
    out.push('\n');
    let _ = fs::write(dst, out);
}

fn apply_ram_cap() {
    let cap_mb: u64 = std::env::var("DD_RAM_CAP")
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    if Path::new(CG_ANDROID_DIR).is_dir() {
        let _ = fs::write("/sys/fs/cgroup/cgroup.subtree_control", "+memory +cpuset");
        let _ = fs::write("/sys/fs/cgroup/dockdroid/cgroup.subtree_control", "+memory +cpuset");
        let _ = fs::write(format!("{CG_ANDROID_DIR}/memory.high"), "max");
        if cap_mb > 0 {
            let _ = fs::write(
                format!("{CG_ANDROID_DIR}/memory.max"),
                (cap_mb * 1024 * 1024).to_string(),
            );
        } else {
            let _ = fs::write(format!("{CG_ANDROID_DIR}/memory.max"), "max");
        }
        return;
    }
    // Fallback cgroup v1 (kernel 4.14/4.19 tanpa cgroup v2 memory controller)
    let cg_v1_mem = "/sys/fs/cgroup/memory/dockdroid/android/memory.limit_in_bytes";
    if Path::new(cg_v1_mem).exists() && cap_mb > 0 {
        let _ = fs::write(cg_v1_mem, (cap_mb * 1024 * 1024).to_string());
    }
}

fn bootstrap_host_net() {
    let script = r#"
if [ -d /sys/class/net/eth0 ] && ! ip -4 addr show eth0 2>/dev/null | grep -q "inet "; then
    ip link set eth0 up 2>/dev/null || true
    udhcpc -i eth0 -q -n -t 5 -T 1 >>/root/dockdroid_boot.log 2>&1 || true
fi
echo 1 > /proc/sys/net/ipv4/ip_forward 2>/dev/null || true
if command -v nft >/dev/null 2>&1 && nft list tables >/dev/null 2>&1; then
    nft list table ip dockdroid >/dev/null 2>&1 || {
        nft add table ip dockdroid
        nft 'add chain ip dockdroid postrouting { type nat hook postrouting priority 100 ; }'
        nft add rule ip dockdroid postrouting ip saddr 192.168.250.0/24 oifname "eth0" masquerade
    } >>/root/dockdroid_boot.log 2>&1 || true
elif command -v iptables >/dev/null 2>&1 && iptables -L -n >/dev/null 2>&1; then
    iptables -t nat -C POSTROUTING -s 192.168.250.0/24 -o eth0 -j MASQUERADE 2>/dev/null \
        || iptables -t nat -A POSTROUTING -s 192.168.250.0/24 -o eth0 -j MASQUERADE >>/root/dockdroid_boot.log 2>&1 || true
    iptables -C FORWARD -i dock0 -o eth0 -j ACCEPT 2>/dev/null \
        || iptables -A FORWARD -i dock0 -o eth0 -j ACCEPT >>/root/dockdroid_boot.log 2>&1 || true
    iptables -C FORWARD -i eth0 -o dock0 -m state --state RELATED,ESTABLISHED -j ACCEPT 2>/dev/null \
        || iptables -A FORWARD -i eth0 -o dock0 -m state --state RELATED,ESTABLISHED -j ACCEPT >>/root/dockdroid_boot.log 2>&1 || true
fi
if command -v dnsmasq >/dev/null 2>&1; then
    w=0
    while [ $w -lt 15 ] && [ ! -d /sys/class/net/dock0 ]; do sleep 0.2; w=$((w + 1)); done
    if [ -d /sys/class/net/dock0 ] && { [ ! -f /run/dockdroid/dnsmasq.pid ] || ! kill -0 "$(cat /run/dockdroid/dnsmasq.pid 2>/dev/null)" 2>/dev/null; }; then
        dnsmasq --interface=dock0 --bind-interfaces \
          --dhcp-range=192.168.250.2,192.168.250.20,12h \
          --dhcp-option=option:router,192.168.250.1 \
          --dhcp-option=option:dns-server,1.1.1.1,8.8.8.8 \
          --no-resolv --server=1.1.1.1 --server=8.8.8.8 \
          --dhcp-leasefile=/run/dockdroid/dnsmasq.leases \
          --pid-file=/run/dockdroid/dnsmasq.pid \
          >>/root/dockdroid_boot.log 2>&1 || true
    fi
fi
"#;
    let _ = Command::new("/bin/sh")
        .args(["-c", script])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn spawn_export_apps(dd_bin: String, gpid: u32) {
    let script = format!(
        r#"
for attempt in 1 2 3 4 5 6; do
    PKGS=$('{dd_bin}' exec --uid 2000 '{gpid}' /system/bin/cmd package query-activities -a android.intent.action.MAIN -c android.intent.category.LAUNCHER --brief 2>/dev/null | grep '/' | cut -d/ -f1 | tr -d ' \t\r' | sort -u)
    if [ -n "$PKGS" ]; then
        : > /tmp/dockdroid_apps.txt.tmp
        for pkg in $PKGS; do
            [ -z "$pkg" ] && continue
            echo "packageName: $pkg" >> /tmp/dockdroid_apps.txt.tmp
            ap=$('{dd_bin}' exec --uid 2000 '{gpid}' /system/bin/pm path "$pkg" 2>/dev/null | head -n 1 | cut -d: -f2 | tr -d '\r')
            [ -n "$ap" ] && echo "apkPath: $ap" >> /tmp/dockdroid_apps.txt.tmp
        done
        [ -s /tmp/dockdroid_apps.txt.tmp ] && mv /tmp/dockdroid_apps.txt.tmp /tmp/dockdroid_apps.txt
        break
    fi
    sleep 2
done
"#
    );
    let _ = Command::new("/bin/sh")
        .args(["-c", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn spawn_auto_aot(dd_bin: String, gpid: u32) {
    let script = format!(
        r#"
sleep 5
for pkg in $('{dd_bin}' exec '{gpid}' /system/bin/pm list packages -3 2>/dev/null | sed 's/^package://;s/\r//'); do
    [ -z "$pkg" ] && continue
    if ! '{dd_bin}' exec '{gpid}' /system/bin/dumpsys package "$pkg" 2>/dev/null | grep -q "status=speed\]"; then
        echo "[dockdroid-up] auto-aot: compile -m speed $pkg" >> /root/dockdroid_boot.log
        '{dd_bin}' exec '{gpid}' /system/bin/cmd package compile -m speed "$pkg" >>/root/dockdroid_boot.log 2>&1 || true
    fi
done
"#
    );
    let _ = Command::new("/bin/sh")
        .args(["-c", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub fn up() -> Result<(), String> {
    let t0 = Instant::now();
    let dd_bin = self_exe();
    set_mode("/run/user/0", 0o755);
    set_mode(RUN_DIR, 0o755);
    let _ = fs::create_dir_all(RUN_DIR);
    let _ = fs::create_dir_all("/var/lib/dockdroid/root");
    let _ = fs::create_dir_all("/var/lib/dockdroid/data");
    if !Path::new("/dev/binder").exists() {
        let _ = fs::create_dir_all("/dev/binderfs");
        ensure_symlink("/dev/binderfs/binder", "/dev/binder");
        ensure_symlink("/dev/binderfs/hwbinder", "/dev/hwbinder");
        ensure_symlink("/dev/binderfs/vndbinder", "/dev/vndbinder");
    }
    set_mode("/run/user/0/wayland-1", 0o666);
    set_mode("/run/user/0/pulse/native", 0o666);
    set_mode("/dev/binder", 0o666);
    set_mode("/dev/hwbinder", 0o666);
    set_mode("/dev/vndbinder", 0o666);
    set_mode("/dev/binderfs/binder", 0o666);
    set_mode("/dev/binderfs/hwbinder", 0o666);
    set_mode("/dev/binderfs/vndbinder", 0o666);

    let gpid = match guest_pid_alive() {
        Some(p) => p,
        None => {
            write_prop_file();
            let _ = fs::remove_file(GUEST_PID_FILE);
            let _ = fs::remove_file(BOOT_OK_FILE);

            let egl = std::env::var("DD_EGL").unwrap_or_default();
            let cpus = std::env::var("DD_APP_CORES").unwrap_or_default();
            let nodes_csv = std::env::var("DD_GPU_NODES_CSV").unwrap_or_default();
            let gpu_ovl = if Path::new("/var/lib/dockdroid/overlays/gpu-overlay").is_dir() {
                "/var/lib/dockdroid/overlays/gpu-overlay"
            } else {
                "/var/lib/dockdroid/gpu-overlay"
            };
            let hw_gpu_ready = !egl.is_empty()
                && (Path::new(&format!("{gpu_ovl}/lib64/egl/libEGL_{egl}.so")).exists()
                    || Path::new(&format!("{gpu_ovl}/lib64/egl/libGLES_{egl}.so")).exists());
            let ram_cap = std::env::var("DD_RAM_CAP").unwrap_or_else(|_| "0".to_string());

            log_line(&format!(
                "starting container via {dd_bin} (ram={ram_cap}M, hw_gpu={hw_gpu_ready})..."
            ));
            let mut cmd = Command::new(&dd_bin);
            cmd.args([
                "start",
                "--system",
                "/var/lib/dockdroid/images/system.img",
                "--vendor",
                "/var/lib/dockdroid/images/vendor.img",
                "--data",
                "/var/lib/dockdroid/data",
                "--run",
                RUN_DIR,
                "--root",
                "/var/lib/dockdroid/root",
                "--prop",
                "/tmp/dd.prop",
                "--wayland-sock",
                "/run/user/0/wayland-1",
                "--pulse-sock",
                "/run/user/0/pulse/native",
                "--init",
                "/init",
                "--freeze-delay-ms",
                "1500",
                "--strip-lite",
                "--net",
            ]);
            if hw_gpu_ready {
                cmd.args(["--gpu-egl", &egl]);
            }
            if !cpus.is_empty() {
                cmd.args(["--cpus", &cpus]);
            }
            if hw_gpu_ready && !nodes_csv.is_empty() {
                cmd.args(["--gpu-nodes", &nodes_csv]);
            }
            let log_file = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open("/tmp/dd.log")
                .map(Stdio::from)
                .unwrap_or_else(|_| Stdio::null());
            let err_file = OpenOptions::new()
                .create(true)
                .append(true)
                .open("/tmp/dd.log")
                .map(Stdio::from)
                .unwrap_or_else(|_| Stdio::null());
            cmd.stdin(Stdio::null()).stdout(log_file).stderr(err_file);
            cmd.spawn().map_err(|e| format!("spawn start: {e}"))?;

            let mut found = None;
            for _ in 0..30 {
                if let Some(p) = guest_pid_alive() {
                    found = Some(p);
                    break;
                }
                std::thread::sleep(Duration::from_millis(200));
            }
            let pid = found.ok_or_else(|| "ERR: guest.pid gagal (lihat /tmp/dd.log)".to_string())?;
            apply_ram_cap();
            pid
        }
    };

    bootstrap_host_net();

    // Tunggu service `waydroidplatform` (~12-20s, jauh lebih cepat dari sys.boot_completed).
    // Jika terjadi race cold-boot pada `hwcomposer` (`Could not register service ... -38`),
    // restart `vendor.hwcomposer-2-1` sekali setelah ~15s bila `waydroidplatform` belum muncul.
    let mut ready = false;
    let mut hwc_restarted = false;
    for i in 0..180 {
        if let Some(out) = exec_guest_out(&dd_bin, gpid, None, &["/system/bin/service", "check", "waydroidplatform"]) {
            if out.contains(": found") {
                ready = true;
                break;
            }
        }
        if !hwc_restarted && i == 30 {
            if let Some(out) = exec_guest_out(&dd_bin, gpid, None, &["/system/bin/logcat", "-d"]) {
                if out.contains("Could not register service for Waydroid Display HAL") {
                    hwc_restarted = true;
                    log_line("hwcomposer race (-38) terdeteksi -> restart vendor.hwcomposer-2-1");
                    let _ = exec_guest_status(&dd_bin, gpid, None, &["/system/bin/setprop", "ctl.restart", "vendor.hwcomposer-2-1"]);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    if !ready {
        return Err("timeout menunggu waydroidplatform".to_string());
    }

    let _ = exec_guest_status(&dd_bin, gpid, None, &["/system/bin/setprop", "ctl.stop", "media.swcodec"]);
    let route_cmd = "mkdir -p /data/media/0/Android/data /data/media/0/Download 2>/dev/null || true; NET_TBL=$(ip rule | awk '/lookup 1[0-9]+/{print $NF; exit}'); [ -z \"$NET_TBL\" ] && NET_TBL=1003; ip route replace 192.168.250.0/24 dev eth0 table $NET_TBL; ip route replace default via 192.168.250.1 dev eth0 table $NET_TBL; ip route replace default via 192.168.250.1 dev eth0 onlink; ip rule add from all lookup main pref 32000 2>/dev/null || true";
    let _ = exec_guest_status(&dd_bin, gpid, None, &["/system/bin/sh", "-c", route_cmd]);

    let _ = exec_guest_status(&dd_bin, gpid, Some(2000), &["/system/bin/cmd", "notification", "allow_listener", "com.android.systemui/.NotifBridge"]);
    let _ = exec_guest_status(&dd_bin, gpid, Some(2000), &["/system/bin/settings", "put", "global", "cached_apps_freezer", "enabled"]);
    let _ = exec_guest_status(&dd_bin, gpid, Some(2000), &["/system/bin/device_config", "put", "activity_manager_native_boot", "use_freezer", "true"]);
    let _ = exec_guest_status(&dd_bin, gpid, Some(2000), &["/system/bin/device_config", "put", "activity_manager_native_boot", "freeze_debounce_timeout", "10000"]);
    let _ = exec_guest_status(&dd_bin, gpid, Some(2000), &["/system/bin/cmd", "webviewupdate", "disable-multiprocess"]);
    let _ = exec_guest_status(&dd_bin, gpid, Some(2000), &["/system/bin/cmd", "deviceidle", "whitelist", "+com.google.android.gms"]);
    let _ = exec_guest_status(&dd_bin, gpid, Some(2000), &["/system/bin/cmd", "deviceidle", "whitelist", "+com.google.android.gsf"]);

    spawn_export_apps(dd_bin.clone(), gpid);
    spawn_auto_aot(dd_bin, gpid);
    let _ = fs::write(BOOT_OK_FILE, "1");
    log_line(&format!("READY 100% dalam {:.1}s (pid={gpid})", t0.elapsed().as_secs_f32()));
    Ok(())
}

pub fn launch(pkg: &str) -> Result<(), String> {
    if pkg.is_empty()
        || !pkg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(format!("nama paket tidak valid: '{pkg}'"));
    }
    if guest_pid_alive().is_none() || !Path::new(BOOT_OK_FILE).exists() {
        up()?;
    }
    let gpid = guest_pid_alive().ok_or_else(|| "guest tidak aktif".to_string())?;
    let dd_bin = self_exe();
    let _ = exec_guest_status(
        &dd_bin,
        gpid,
        Some(2000),
        &[
            "/system/bin/sh",
            "-c",
            &format!(
                "COMP=$(/system/bin/cmd package resolve-activity --brief -c android.intent.category.LAUNCHER '{pkg}' 2>/dev/null | tail -n 1); \
                 if [ -n \"$COMP\" ] && [ \"$COMP\" != \"No activity found\" ]; then \
                   /system/bin/am start --user 0 -n \"$COMP\"; \
                 else \
                   /system/bin/am start --user 0 -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -p '{pkg}'; \
                 fi"
            ),
        ],
    );
    let _ = exec_guest_status(
        &dd_bin,
        gpid,
        None,
        &[
            "/system/bin/service",
            "call",
            "waydroidplatform",
            "2",
            "s16",
            "waydroid.active_apps",
            "s16",
            pkg,
        ],
    );
    Ok(())
}

pub fn stop() -> Result<(), String> {
    let _ = fs::remove_file(BOOT_OK_FILE);
    if let Ok(mut s) = UnixStream::connect(CTL_SOCK) {
        let _ = s.write_all(b"S\n");
    }
    #[cfg(target_os = "linux")]
    if let Some(pid) = guest_pid_alive() {
        let _ = fs::write(format!("{CG_ANDROID_DIR}/cgroup.freeze"), "0");
        let _ = fs::write(CG_FREEZER_V1, "THAWED");
        unsafe { libc::kill(pid as i32, libc::SIGKILL) };
    }
    let _ = fs::remove_file(GUEST_PID_FILE);
    Ok(())
}

pub fn status() -> String {
    let gpid = guest_pid_alive()
        .map(|p| p.to_string())
        .unwrap_or_else(|| "none".to_string());
    let ready = Path::new(BOOT_OK_FILE).exists() && gpid != "none";
    let cur = fs::read_to_string(format!("{CG_ANDROID_DIR}/memory.current"))
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .map(|b| format!("{} MB", b / (1024 * 1024)))
        .unwrap_or_else(|| "n/a".to_string());
    let max = fs::read_to_string(format!("{CG_ANDROID_DIR}/memory.max"))
        .ok()
        .map(|s| {
            let t = s.trim();
            t.parse::<u64>()
                .map(|b| format!("{} MB", b / (1024 * 1024)))
                .unwrap_or_else(|_| t.to_string())
        })
        .unwrap_or_else(|| "n/a".to_string());
    let frozen = fs::read_to_string(format!("{CG_ANDROID_DIR}/cgroup.freeze"))
        .map(|s| s.trim() == "1")
        .or_else(|_| fs::read_to_string(CG_FREEZER_V1).map(|s| s.trim() == "FROZEN"))
        .unwrap_or(false);
    let cpus = fs::read_to_string(format!("{CG_ANDROID_DIR}/cpuset.cpus"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "all".to_string());
    let procs = fs::read_to_string(format!("{CG_ANDROID_DIR}/cgroup.procs"))
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0);
    format!("ready={ready} pid={gpid} mem={cur}/{max} cpus={cpus} frozen={frozen} procs={procs}")
}
