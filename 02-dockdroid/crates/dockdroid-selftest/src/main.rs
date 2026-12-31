//! dd-selftest: uji integrasi DockDroid di VM Linux (QEMU), tanpa busybox.
//!
//! Satu binary, dua peran (dipilih dari argv[0]):
//!  - `/init`  : PID 1 host. Bootstrap (switch_root, mount), jalankan `dockdroid`, lalu uji.
//!  - `/guest` : init guest di dalam container. Menulis fakta namespace + heartbeat.
use std::collections::HashMap;
use std::ffi::CString;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const RUN: &str = "/run/dd";
const CG: &str = "/sys/fs/cgroup/dockdroid/android";

fn main() {
    let a0 = std::env::args().next().unwrap_or_default();
    if a0.ends_with("guest") {
        guest();
    } else {
        host();
    }
}

fn ms(n: u64) {
    sleep(Duration::from_millis(n));
}

// ---------------------------------------------------------------- guest

fn guest() -> ! {
    let ns = |n: &str| fs::read_link(format!("/proc/self/ns/{n}")).map(|p| p.display().to_string()).unwrap_or_default();
    let oldroot_entries = fs::read_dir("/oldroot").map(|d| d.count()).unwrap_or(999);
    let info = format!(
        "pid={}\nns_pid={}\nns_mnt={}\nns_net={}\nns_ipc={}\nns_uts={}\nsees_host_bin={}\noldroot_entries={}\n",
        std::process::id(),
        ns("pid"), ns("mnt"), ns("net"), ns("ipc"), ns("uts"),
        std::path::Path::new("/dockdroid").exists(),
        oldroot_entries
    );
    let _ = fs::write("/run/host/info.tmp", info);
    let _ = fs::rename("/run/host/info.tmp", "/run/host/info");
    let mut n: u64 = 0;
    loop {
        n += 1;
        let _ = fs::write("/run/host/hb.tmp", n.to_string());
        let _ = fs::rename("/run/host/hb.tmp", "/run/host/hb");
        ms(50);
    }
}

// ---------------------------------------------------------------- host

fn cs(s: &str) -> CString {
    CString::new(s).unwrap()
}

fn mnt(src: &str, tgt: &str, fst: &str, flags: libc::c_ulong, data: &str) -> Result<(), String> {
    let (s, t, f, d) = (cs(src), cs(tgt), cs(fst), cs(data));
    let r = unsafe { libc::mount(s.as_ptr(), t.as_ptr(), f.as_ptr(), flags, d.as_ptr() as *const libc::c_void) };
    if r == 0 { Ok(()) } else { Err(format!("mount {fst} {tgt}: {}", std::io::Error::last_os_error())) }
}

/// Setara `switch_root`: pivot_root tidak bisa dipakai bila root masih rootfs (initramfs).
fn switch_root() -> Result<(), String> {
    let e = |w: &str, x: std::io::Error| format!("{w}: {x}");
    fs::create_dir_all("/newroot").map_err(|x| e("mkdir", x))?;
    mnt("tmpfs", "/newroot", "tmpfs", 0, "size=64m,mode=755")?;
    for d in ["proc", "sys", "dev", "run", "tmp", "rootfs"] {
        fs::create_dir_all(format!("/newroot/{d}")).map_err(|x| e("mkdir", x))?;
    }
    fs::copy("/init", "/newroot/init").map_err(|x| e("copy init", x))?;
    fs::copy("/dockdroid", "/newroot/dockdroid").map_err(|x| e("copy dockdroid", x))?;
    std::env::set_current_dir("/newroot").map_err(|x| e("cd", x))?;
    let (dot, root) = (cs("."), cs("/"));
    let r = unsafe { libc::mount(dot.as_ptr(), root.as_ptr(), std::ptr::null(), libc::MS_MOVE, std::ptr::null()) };
    if r != 0 {
        return Err(format!("MS_MOVE: {}", std::io::Error::last_os_error()));
    }
    if unsafe { libc::chroot(dot.as_ptr()) } != 0 {
        return Err(format!("chroot: {}", std::io::Error::last_os_error()));
    }
    std::env::set_current_dir("/").map_err(|x| e("cd /", x))
}

struct T {
    fails: u32,
}
impl T {
    fn check(&mut self, name: &str, ok: bool, detail: String) {
        println!("[{}] {name}  {detail}", if ok { "PASS" } else { "FAIL" });
        if !ok {
            self.fails += 1;
        }
    }
}

fn hb() -> u64 {
    fs::read_to_string(format!("{RUN}/hb")).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0)
}

fn pss_kb(pid: u32) -> Option<u64> {
    let s = fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).ok()?;
    s.lines().find_map(|l| l.strip_prefix("Pss:")).and_then(|v| v.trim().trim_end_matches("kB").trim().parse().ok())
}

fn ns_of(n: &str) -> String {
    fs::read_link(format!("/proc/self/ns/{n}")).map(|p| p.display().to_string()).unwrap_or_default()
}

fn host() {
    println!("=== DockDroid selftest ===");
    if let Err(e) = bootstrap() {
        println!("[FAIL] bootstrap  {e}");
        finish(1);
    }
    let fails = run_tests();
    finish(fails);
}

fn bootstrap() -> Result<(), String> {
    switch_root()?;
    mnt("proc", "/proc", "proc", 0, "")?;
    mnt("sysfs", "/sys", "sysfs", 0, "")?;
    let _ = mnt("devtmpfs", "/dev", "devtmpfs", 0, "");
    mnt("tmpfs", "/run", "tmpfs", 0, "size=8m")?;
    mnt("cgroup2", "/sys/fs/cgroup", "cgroup2", 0, "")?;
    fs::create_dir_all(RUN).map_err(|e| e.to_string())?;
    fs::copy("/init", "/rootfs/guest").map_err(|e| format!("copy guest: {e}"))?;
    Ok(())
}

fn run_tests() -> u32 {
    let mut t = T { fails: 0 };
    let ctl_path = format!("{RUN}/ctl");
    let l = match UnixListener::bind(&ctl_path) {
        Ok(l) => l,
        Err(e) => {
            t.check("ctl socket", false, e.to_string());
            return t.fails;
        }
    };
    l.set_nonblocking(true).ok();

    let log = fs::File::create("/run/dockdroid.log").unwrap();
    let mut dd = Command::new("/dockdroid")
        .args(["start", "--run", RUN, "--rootfs", "/rootfs", "--init", "/guest", "--freeze-delay-ms", "500"])
        .stderr(Stdio::from(log))
        .stdout(Stdio::null())
        .spawn()
        .expect("spawn dockdroid");

    // 1. dockdroid terhubung ke kanal kontrol
    let t0 = Instant::now();
    let mut ctl: Option<UnixStream> = None;
    while t0.elapsed() < Duration::from_secs(10) {
        if let Ok((s, _)) = l.accept() {
            ctl = Some(s);
            break;
        }
        ms(100);
    }
    t.check("dockdroid terhubung ke ctl", ctl.is_some(), String::new());
    let Some(mut ctl) = ctl else { return dump(t, &mut dd) };
    ctl.set_nonblocking(false).ok();

    // 2. guest hidup + fakta namespace
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(10) && !std::path::Path::new(&format!("{RUN}/info")).exists() {
        ms(100);
    }
    let info: HashMap<String, String> = fs::read_to_string(format!("{RUN}/info"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('=').map(|(a, b)| (a.to_string(), b.to_string())))
        .collect();
    t.check("guest boot (info tertulis)", !info.is_empty(), String::new());
    t.check("PID namespace: guest = PID 1", info.get("pid").map(|s| s == "1").unwrap_or(false), format!("{:?}", info.get("pid")));
    for n in ["pid", "mnt", "net", "ipc", "uts"] {
        let g = info.get(&format!("ns_{n}")).cloned().unwrap_or_default();
        let h = ns_of(n);
        t.check(&format!("namespace {n} terpisah"), !g.is_empty() && g != h, format!("guest={g} host={h}"));
    }
    t.check("pivot_root: host binary tak terlihat", info.get("sees_host_bin").map(|s| s == "false").unwrap_or(false), String::new());
    t.check("pivot_root: /oldroot kosong (umount)", info.get("oldroot_entries").map(|s| s == "0").unwrap_or(false), format!("{:?}", info.get("oldroot_entries")));

    // 3. heartbeat berjalan
    let a = hb();
    ms(400);
    let b = hb();
    t.check("guest berjalan (heartbeat naik)", b > a && a > 0, format!("{a} -> {b}"));

    // 4. blur -> freeze
    let _ = ctl.write_all(b"B com.test.app\n");
    ms(1500);
    let events = fs::read_to_string(format!("{CG}/cgroup.events")).unwrap_or_default();
    t.check("cgroup frozen 1", events.lines().any(|l| l.trim() == "frozen 1"), events.replace('\n', " "));
    let a = hb();
    ms(600);
    let b = hb();
    t.check("freeze: CPU guest berhenti (heartbeat diam)", a == b && a > 0, format!("{a} == {b}"));

    // 5. focus -> thaw
    let t_thaw = Instant::now();
    let _ = ctl.write_all(b"F com.test.app\n");
    let mut resumed = false;
    while t_thaw.elapsed() < Duration::from_secs(3) {
        if hb() > b {
            resumed = true;
            break;
        }
        ms(20);
    }
    t.check("thaw: heartbeat lanjut", resumed, format!("latensi ~{} ms (QEMU TCG, polling 200ms)", t_thaw.elapsed().as_millis()));

    // 6. notifikasi guest -> host
    match UnixStream::connect(format!("{RUN}/notif.sock")) {
        Ok(mut s) => {
            let _ = s.write_all(b"com.test.app\tHalo\tPesan uji\n");
            drop(s);
            ms(600);
            let lg = fs::read_to_string("/run/dockdroid.log").unwrap_or_default();
            t.check("notifikasi sampai ke host", lg.contains("notif [com.test.app] Halo: Pesan uji"), String::new());
        }
        Err(e) => t.check("notifikasi sampai ke host", false, e.to_string()),
    }

    // 7. RAM runner
    let pss = pss_kb(dd.id());
    t.check("RAM runner PSS < 5 MB", pss.map(|v| v < 5120).unwrap_or(false), format!("PSS = {:?} KB", pss));

    dump(t, &mut dd)
}

fn dump(t: T, dd: &mut std::process::Child) -> u32 {
    if t.fails > 0 {
        let mut s = String::new();
        if let Ok(mut f) = fs::File::open("/run/dockdroid.log") {
            let _ = f.read_to_string(&mut s);
        }
        println!("--- dockdroid.log ---\n{s}---------------------");
    }
    let _ = dd.kill();
    t.fails
}

fn finish(fails: u32) -> ! {
    println!("SELFTEST RESULT: {}", if fails == 0 { "PASS" } else { "FAIL" });
    unsafe {
        libc::sync();
        libc::reboot(libc::LINUX_REBOOT_CMD_POWER_OFF);
    }
    loop {
        ms(1000);
    }
}
