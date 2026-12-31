//! Subsystem Manager (Cgroups v2 Freezer + RAM Guard) dan Dual-Boot Rootfs Mounter.
//! Mengatur isolasi & pembekuan subsistem Android (.apk) dan Windows (.exe)
//! serta me-mount penyimpanan OS Rust dari MicroSD (ext4) atau loop image.

use std::ffi::CString;
use std::fs::{self, OpenOptions};
use std::io;
use std::os::raw::{c_char, c_int, c_ulong, c_void};
use std::os::unix::io::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::ptr;

const MS_BIND: c_ulong = 4096;
const MS_MOVE: c_ulong = 8192;
const MS_REC: c_ulong = 16384;
const LOOP_SET_FD: c_ulong = 0x4C00;

extern "C" {
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn mount(
        source: *const c_char,
        target: *const c_char,
        filesystemtype: *const c_char,
        mountflags: c_ulong,
        data: *const c_void,
    ) -> c_int;
    fn chroot(path: *const c_char) -> c_int;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubsystemKind {
    WindowsExe,
}

impl SubsystemKind {
    pub fn cgroup_name(self) -> &'static str {
        match self {
            SubsystemKind::WindowsExe => "windows_exe",
        }
    }
}

pub struct SubsystemManager {
    cgroup_ready: bool,
    rootfs_mount: Option<&'static str>,
}

impl SubsystemManager {
    /// Menyiapkan cgroup2 di `/sys/fs/cgroup` dan mencari rootfs OS Rust (jika tersedia).
    pub fn init() -> Self {
        let cgroup_ready = mount_cgroup2();
        if cgroup_ready {
            println!("[subsys] Cgroup v2 aktif di /sys/fs/cgroup (Freezer + Memory Guard siap).");
        }
        mount_binderfs();
        let rootfs_mount = if let Some(mp) = mount_dualboot_rootfs() {
            println!("[subsys] Rootfs OS Rust ter-mount di {}", mp);
            if switch_to_rootfs(mp) {
                println!("[subsys] switch_root ke {} berhasil (root=/).", mp);
                Some("/")
            } else {
                bind_into_rootfs(mp);
                Some(mp)
            }
        } else {
            None
        };
        Self {
            cgroup_ready,
            rootfs_mount,
        }
    }

    pub fn is_cgroup_ready(&self) -> bool {
        self.cgroup_ready
    }

    pub fn rootfs_path(&self) -> Option<&'static str> {
        self.rootfs_mount
    }

    /// Memastikan grup cgroup untuk subsistem tersedia dan membatasi RAM (`memory.high` & `memory.max`).
    #[allow(dead_code)]
    pub fn prepare_group(&self, kind: SubsystemKind, max_ram_mb: u64) -> Result<(), String> {
        let high_mb = (max_ram_mb * 3) / 4;
        self.prepare_group_limits(kind, high_mb, max_ram_mb)
    }

    /// Menyiapkan cgroup dengan batas soft reclaim (`memory.high`) dan hard cap (`memory.max`).
    pub fn prepare_group_limits(
        &self,
        kind: SubsystemKind,
        high_ram_mb: u64,
        max_ram_mb: u64,
    ) -> Result<(), String> {
        if !self.cgroup_ready {
            return Err("cgroup2 belum aktif".to_string());
        }
        let dir = format!("/sys/fs/cgroup/{}", kind.cgroup_name());
        fs::create_dir_all(&dir).map_err(|e| format!("mkdir {}: {}", dir, e))?;

        let high_bytes = high_ram_mb.min(max_ram_mb) * 1024 * 1024;
        let max_bytes = max_ram_mb * 1024 * 1024;
        let _ = fs::write(format!("{}/memory.high", dir), high_bytes.to_string());
        let _ = fs::write(format!("{}/memory.max", dir), max_bytes.to_string());
        Ok(())
    }

    /// Memasukkan PID proses ke dalam cgroup subsistem agar ikut terbatasi RAM, CPU, & freezer.
    pub fn attach_pid(&self, kind: SubsystemKind, pid: u32) -> Result<(), String> {
        if !self.cgroup_ready {
            return Err("cgroup2 belum aktif".to_string());
        }
        let path = format!("/sys/fs/cgroup/{}/cgroup.procs", kind.cgroup_name());
        fs::write(&path, pid.to_string()).map_err(|e| format!("write {}: {}", path, e))
    }

    /// Membaca ringkasan pemakaian memori & status freezer untuk subsistem.
    pub fn group_summary(&self, kind: SubsystemKind) -> String {
        if !self.cgroup_ready {
            return "cgroup2 nonaktif".to_string();
        }
        let dir = format!("/sys/fs/cgroup/{}", kind.cgroup_name());
        let cur = fs::read_to_string(format!("{}/memory.current", dir))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|b| format!("{} MB", b / (1024 * 1024)))
            .unwrap_or_else(|| "n/a".to_string());
        let max = fs::read_to_string(format!("{}/memory.max", dir))
            .ok()
            .map(|s| {
                let t = s.trim();
                t.parse::<u64>()
                    .map(|b| format!("{} MB", b / (1024 * 1024)))
                    .unwrap_or_else(|_| t.to_string())
            })
            .unwrap_or_else(|| "n/a".to_string());
        let frozen = fs::read_to_string(format!("{}/cgroup.freeze", dir))
            .map(|s| s.trim() == "1")
            .unwrap_or(false);
        let procs = fs::read_to_string(format!("{}/cgroup.procs", dir))
            .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
            .unwrap_or(0);
        format!("mem={}/{} frozen={} procs={}", cur, max, frozen, procs)
    }

    /// Mengikat proses subsistem ke core CPU tertentu (mis. "4-7" untuk cluster kencang).
    pub fn pin_cores(&self, kind: SubsystemKind, cpus: &str) -> Result<(), String> {
        if !self.cgroup_ready {
            return Err("cgroup2 belum aktif".to_string());
        }
        let dir = format!("/sys/fs/cgroup/{}", kind.cgroup_name());
        let _ = fs::write(format!("{}/cpuset.mems", dir), "0");
        fs::write(format!("{}/cpuset.cpus", dir), cpus)
            .map_err(|e| format!("cpuset.cpus {}: {}", cpus, e))
    }

    /// Membekukan (`freeze = 1`) atau membangunkan (`freeze = 0`) seluruh proses subsistem.
    #[allow(dead_code)]
    pub fn set_frozen(&self, kind: SubsystemKind, frozen: bool) -> Result<(), String> {
        if !self.cgroup_ready {
            return Err("cgroup2 belum aktif".to_string());
        }
        let path = format!("/sys/fs/cgroup/{}/cgroup.freeze", kind.cgroup_name());
        let val = if frozen { "1" } else { "0" };
        fs::write(&path, val).map_err(|e| format!("write {}: {}", path, e))
    }

    /// Menjalankan perintah di dalam `/mnt/rootfs` (Alpine + DockDroid + GPU overlay).
    pub fn exec_in_rootfs(&self, shell_cmd: &str) -> Result<(), String> {
        self.exec_in_rootfs_impl(shell_cmd, None)
    }

    /// Menjalankan perintah di dalam rootfs sekaligus mengikat prosesnya ke cgroup subsistem.
    #[allow(dead_code)]
    pub fn exec_in_rootfs_in_group(
        &self,
        kind: SubsystemKind,
        shell_cmd: &str,
    ) -> Result<(), String> {
        self.exec_in_rootfs_impl(shell_cmd, Some(kind))
    }

    fn exec_in_rootfs_impl(
        &self,
        shell_cmd: &str,
        group: Option<SubsystemKind>,
    ) -> Result<(), String> {
        let root = self
            .rootfs_mount
            .ok_or_else(|| "Rootfs belum ter-mount di /mnt/rootfs".to_string())?;
        let mut cmd = Command::new("/bin/sh");
        if shell_cmd.is_empty() {
            cmd.arg("-l");
        } else {
            cmd.args(["-c", shell_cmd]);
        }
        cmd.env("PATH", "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin");
        cmd.env("HOME", "/root");
        cmd.env("XDG_RUNTIME_DIR", "/run/user/0");

        if root != "/" {
            let c_root = CString::new(root).unwrap();
            unsafe {
                cmd.pre_exec(move || {
                    if chroot(c_root.as_ptr()) != 0 {
                        return Err(io::Error::last_os_error());
                    }
                    std::env::set_current_dir("/")?;
                    Ok(())
                });
            }
        }

        let mut child = cmd.spawn().map_err(|e| format!("spawn rootfs shell: {}", e))?;
        if let Some(kind) = group {
            if self.cgroup_ready {
                if let Err(e) = self.attach_pid(kind, child.id()) {
                    println!("[subsys] peringatan attach cgroup: {}", e);
                }
            }
        }
        let status = child.wait().map_err(|e| format!("wait rootfs shell: {}", e))?;
        if !status.success() {
            return Err(format!("Keluar dengan kode {:?}", status.code()));
        }
        Ok(())
    }
}

fn mount_binderfs() {
    let target = "/dev/binderfs";
    let _ = fs::create_dir_all(target);
    let c_src = CString::new("binder").unwrap();
    let c_dst = CString::new(target).unwrap();
    let c_type = CString::new("binder").unwrap();
    let rc = unsafe { mount(c_src.as_ptr(), c_dst.as_ptr(), c_type.as_ptr(), 0, ptr::null()) };
    if rc == 0 {
        println!("[subsys] BinderFS aktif di /dev/binderfs.");
    }
}

/// Memindahkan mount kernel (`/dev`, `/proc`, `/sys`, `/run`, `/tmp`) ke `rootfs` lalu mengganti `/`
/// menggunakan `MS_MOVE` + `chroot(".")` agar LXC/DockDroid melihat `/` sebagai root asli.
fn switch_to_rootfs(rootfs: &str) -> bool {
    for sub in ["dev", "proc", "sys", "run", "tmp"] {
        let src = format!("/{}", sub);
        let dst = format!("{}/{}", rootfs, sub);
        let _ = fs::create_dir_all(&dst);
        let c_src = CString::new(src).unwrap();
        let c_dst = CString::new(dst).unwrap();
        let c_empty = CString::new("").unwrap();
        let rc = unsafe {
            mount(
                c_src.as_ptr(),
                c_dst.as_ptr(),
                c_empty.as_ptr(),
                MS_MOVE,
                ptr::null(),
            )
        };
        if rc != 0 {
            // Kernel tanpa devtmpfs (# CONFIG_DEVTMPFS is not set): /dev berada di rootfs bukan mountpoint,
            // sehingga MS_MOVE mengembalikan EINVAL. Gunakan MS_BIND | MS_REC untuk /dev.
            let rc_bind = unsafe {
                mount(
                    c_src.as_ptr(),
                    c_dst.as_ptr(),
                    c_empty.as_ptr(),
                    MS_BIND | MS_REC,
                    ptr::null(),
                )
            };
            if rc_bind != 0 {
                return false;
            }
        }
    }

    if std::env::set_current_dir(rootfs).is_err() {
        return false;
    }
    let c_dot = CString::new(".").unwrap();
    let c_slash = CString::new("/").unwrap();
    let c_empty = CString::new("").unwrap();
    let rc = unsafe {
        mount(
            c_dot.as_ptr(),
            c_slash.as_ptr(),
            c_empty.as_ptr(),
            MS_MOVE,
            ptr::null(),
        )
    };
    if rc != 0 {
        return false;
    }
    if unsafe { chroot(c_dot.as_ptr()) } != 0 {
        return false;
    }
    let _ = std::env::set_current_dir("/");
    true
}

fn bind_into_rootfs(rootfs: &str) {
    for sub in ["dev", "proc", "sys", "run", "tmp"] {
        let src = format!("/{}", sub);
        let dst = format!("{}/{}", rootfs, sub);
        let _ = fs::create_dir_all(&dst);
        let c_src = CString::new(src).unwrap();
        let c_dst = CString::new(dst).unwrap();
        let c_type = CString::new("").unwrap();
        unsafe {
            mount(
                c_src.as_ptr(),
                c_dst.as_ptr(),
                c_type.as_ptr(),
                MS_BIND | MS_REC,
                ptr::null(),
            );
        }
    }
}

fn mount_cgroup2() -> bool {
    let target = "/sys/fs/cgroup";
    if Path::new("/sys/fs/cgroup/cgroup.controllers").exists() {
        return true;
    }
    let _ = fs::create_dir_all(target);
    let c_src = CString::new("cgroup2").unwrap();
    let c_dst = CString::new(target).unwrap();
    let c_type = CString::new("cgroup2").unwrap();
    let rc = unsafe { mount(c_src.as_ptr(), c_dst.as_ptr(), c_type.as_ptr(), 0, ptr::null()) };
    if rc == 0 {
        true
    } else {
        let err = io::Error::last_os_error();
        err.raw_os_error() == Some(16) // EBUSY = sudah ter-mount
    }
}

/// Mencoba me-mount partisi ke-2 MicroSD (`ext4`/`f2fs`) atau disk virtual QEMU (`/dev/vda`) ke `/mnt/rootfs`.
fn mount_dualboot_rootfs() -> Option<&'static str> {
    let dev = os_hal::device::Device::get();
    let mut candidates = dev.sdcard.clone();
    candidates.push("/dev/vda".into()); // VirtIO disk pada QEMU Playground
    let target = "/mnt/rootfs";

    for dev in candidates.iter().map(String::as_str) {
        if !Path::new(dev).exists() {
            continue;
        }
        let _ = fs::create_dir_all(target);
        let c_src = CString::new(dev).unwrap();
        let c_dst = CString::new(target).unwrap();
        for fstype in ["ext4", "f2fs"] {
            let c_type = CString::new(fstype).unwrap();
            let rc = unsafe { mount(c_src.as_ptr(), c_dst.as_ptr(), c_type.as_ptr(), 0, ptr::null()) };
            if rc == 0 {
                println!("[subsys] Mounted {} ({}) -> {}", dev, fstype, target);
                return Some(target);
            }
        }
    }

    // Fallback: cari rootfs.img di partisi userdata (ext4 atau f2fs)
    let mut userdata_candidates: Vec<String> = dev.userdata.clone();
    // Scan dinamis /sys/class/block/*/uevent via pintu tunggal os-hal::storage
    for (name, _) in os_hal::storage::find_block_devs_by_partname("userdata") {
        userdata_candidates.insert(0, format!("/dev/block/{name}"));
        userdata_candidates.insert(userdata_candidates.len().min(1), format!("/dev/{name}"));
    }
    let mut mlog = String::new();
    for userdata_dev in &userdata_candidates {
        if !Path::new(userdata_dev).exists() {
            continue;
        }
        let _ = fs::create_dir_all("/mnt/userdata");
        let c_src = CString::new(userdata_dev.as_str()).unwrap();
        let c_dst = CString::new("/mnt/userdata").unwrap();
        let mut mounted = false;
        for fstype in ["ext4", "f2fs"] {
            let c_type = CString::new(fstype).unwrap();
            let rc = unsafe { mount(c_src.as_ptr(), c_dst.as_ptr(), c_type.as_ptr(), 0, ptr::null()) };
            if rc == 0 {
                mlog.push_str(&format!("OK mount {} ({})\n", userdata_dev, fstype));
                println!("[subsys] Mounted userdata {} ({}) -> /mnt/userdata", userdata_dev, fstype);
                mounted = true;
                break;
            } else {
                let err = io::Error::last_os_error();
                mlog.push_str(&format!("ERR mount {} ({}): {}\n", userdata_dev, fstype, err));
            }
        }
        if !mounted {
            continue;
        }
        // Opsi B: jika rootfs.img di-flash langsung ke partisi userdata (unencrypted ext4)
        if Path::new("/mnt/userdata/bin/busybox").exists()
            || fs::symlink_metadata("/mnt/userdata/bin/sh").is_ok()
        {
            // Pastikan binary dockdroid terbaru dari initramfs ikut disalin sebelum switch_root
            if Path::new("/root/dockdroid").exists() {
                let _ = fs::create_dir_all("/mnt/userdata/root");
                if fs::copy("/root/dockdroid", "/mnt/userdata/root/dockdroid").is_ok() {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(
                        "/mnt/userdata/root/dockdroid",
                        fs::Permissions::from_mode(0o755),
                    );
                }
            }
            // Program GPU penggambar UI: selalu disamakan dengan versi di initramfs.
            let _ = fs::create_dir_all("/mnt/userdata/etc");
            let _ = fs::copy(os_hal::device::PATH, "/mnt/userdata/etc/device.toml");
            if let Ok(entries) = fs::read_dir("/root/gpu") {
                let _ = fs::create_dir_all("/mnt/userdata/root/gpu");
                for ent in entries.flatten() {
                    let dst = Path::new("/mnt/userdata/root/gpu").join(ent.file_name());
                    let _ = fs::copy(ent.path(), dst);
                }
            }
            // Pastikan firmware GPU Adreno 505 ikut tersedia di /lib/firmware pada rootfs
            if let Ok(entries) = fs::read_dir("/lib/firmware") {
                let _ = fs::create_dir_all("/mnt/userdata/lib/firmware");
                for ent in entries.flatten() {
                    let src = ent.path();
                    if src.is_file() {
                        let dst = Path::new("/mnt/userdata/lib/firmware").join(ent.file_name());
                        if !dst.exists() {
                            let _ = fs::copy(&src, &dst);
                        }
                    }
                }
            }
            mlog.push_str(&format!("OK direct rootfs on {}\n", userdata_dev));
            let _ = fs::write("/run/subsys-mount.log", &mlog);
            return Some("/mnt/userdata");
        }
        for img_path in [
            "/mnt/userdata/media/0/rust-os/rootfs.img",
            "/mnt/userdata/rust-os/rootfs.img",
        ] {
            if !Path::new(img_path).exists() {
                continue;
            }
            let _ = fs::create_dir_all(target);
            if let (Ok(img_f), Ok(loop_f)) = (
                OpenOptions::new().read(true).write(true).open(img_path),
                OpenOptions::new().read(true).write(true).open("/dev/loop0"),
            ) {
                if unsafe { ioctl(loop_f.as_raw_fd(), LOOP_SET_FD, img_f.as_raw_fd()) } == 0 {
                    let c_l = CString::new("/dev/loop0").unwrap();
                    let c_t = CString::new(target).unwrap();
                    let c_e = CString::new("ext4").unwrap();
                    if unsafe { mount(c_l.as_ptr(), c_t.as_ptr(), c_e.as_ptr(), 0, ptr::null()) } == 0 {
                        mlog.push_str(&format!("OK loop mount {} -> {}\n", img_path, target));
                        let _ = fs::write("/run/subsys-mount.log", &mlog);
                        println!("[subsys] Mounted {} via /dev/loop0 -> {}", img_path, target);
                        return Some(target);
                    } else {
                        mlog.push_str(&format!("ERR loop mount {}: {}\n", img_path, io::Error::last_os_error()));
                    }
                } else {
                    mlog.push_str(&format!("ERR LOOP_SET_FD {}: {}\n", img_path, io::Error::last_os_error()));
                }
            } else {
                mlog.push_str(&format!("ERR open {} or /dev/loop0\n", img_path));
            }
        }
        mlog.push_str("NOTE: userdata mounted, checking rootfs.img paths failed\n");
    }
    let _ = fs::write("/run/subsys-mount.log", &mlog);
    None
}
