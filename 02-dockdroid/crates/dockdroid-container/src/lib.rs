//! Container Android: namespaces (PID/Mount/Net/IPC/UTS) + pivot_root.
//! Mode image: `system.img` sebagai rootfs ro, `vendor.img` ro di `/vendor`,
//! prop bind, `/dev` minimal, `run/xdg`.
//! Mode uji (`cfg.rootfs`): direktori biasa dipakai sebagai root guest.
use dockdroid_core::Config;
use nix::mount::{mount, umount2, MntFlags, MsFlags};
use nix::sched::{clone, CloneFlags};
use nix::unistd::{chdir, execv, pivot_root, Pid};
use std::ffi::CString;
use std::fs::{self, OpenOptions};
use std::os::unix::io::AsRawFd;
use std::path::Path;

/// Direktori aplikasi bawaan yang tidak diperlukan di mode single-app/headless.
/// Dimasking dengan tmpfs kosong read-only bila `--strip-lite` aktif (tanpa mengubah system.img).
const STRIP_LITE_DIRS: &[&str] = &[
    // HomeStub.apk sudah aktif sebagai pengganti ringan Launcher3/Trebuchet.
    "system/product/priv-app/TrebuchetQuickStep",
    "system/product/priv-app/Launcher3QuickStep",
    "system/product/priv-app/Launcher3",
    "system/system_ext/priv-app/TrebuchetQuickStep",
    "system/system_ext/priv-app/Launcher3QuickStep",
    "system/priv-app/TeleService",
    "system/priv-app/Telecom",
    "system/priv-app/TelephonyProvider",
    "system/product/priv-app/Seedvault",
    "system/system_ext/priv-app/Seedvault",
    "system/priv-app/Seedvault",
    "system/app/DeskClock",
    "system/product/app/DeskClock",
    "system/app/Stk",
    "system/app/Traceur",
    "system/app/EasterEgg",
    "system/app/BasicDreams",
    "system/app/LiveWallpapersPicker",
    "system/app/PrintSpooler",
    "system/app/BuiltInPrintService",
    "system/app/PrintRecommendationService",
    "system/priv-app/Tag",
    "system/product/app/PhotoTable",
    "system/product/app/WallpaperBackup",
    "system/priv-app/CellBroadcastReceiver",
    "system/priv-app/BackupRestoreConfirmation",
    // Verified bloatware in generic Android image (~430 MB RSS total, unused in Mini OS):
    "system/system_ext/priv-app/LineageParts",
    "system/product/priv-app/Contacts",
    "system/priv-app/CalendarProvider",
    "system/product/app/Etar",
    "system/priv-app/ManagedProvisioning",
    "system/priv-app/StatementService",
];

/// Node perangkat yang di-bind ke guest (yang tidak ada dilewati).
/// CATATAN: jangan bind `random`/`urandom` karena Android FirstStageMain memanggil mknod() sendiri dan abort bila sudah ada!
const DEVICES: &[&str] = &[
    "zero", "null", "full", "fuse", "tty",
    "hw_random",
    "binder", "hwbinder", "vndbinder",
    "ashmem", "ion", "kgsl-3d0",
    "dri/card0", "dri/renderD128",
];

pub fn spawn(cfg: &Config) -> nix::Result<Pid> {
    let mut stack = vec![0u8; 256 * 1024];
    let flags = CloneFlags::CLONE_NEWPID
        | CloneFlags::CLONE_NEWNS
        | CloneFlags::CLONE_NEWNET
        | CloneFlags::CLONE_NEWIPC
        | CloneFlags::CLONE_NEWUTS;
    let cb = Box::new(|| match child(cfg) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("dockdroid(child): {e}");
            1
        }
    });
    // SAFETY: child langsung exec; stack hidup selama setup awal.
    unsafe { clone(cb, &mut stack, flags, Some(libc::SIGCHLD)) }
}

fn child(cfg: &Config) -> Result<(), String> {
    inner(cfg).map_err(|(step, e)| format!("{step}: {e}"))
}

type Step<T> = Result<T, (&'static str, nix::Error)>;

trait Ctx<T> {
    fn at(self, step: &'static str) -> Step<T>;
}
impl<T> Ctx<T> for nix::Result<T> {
    fn at(self, step: &'static str) -> Step<T> {
        self.map_err(|e| (step, e))
    }
}

fn inner(cfg: &Config) -> Step<()> {
    mount(None::<&str>, "/", None::<&str>, MsFlags::MS_REC | MsFlags::MS_PRIVATE, None::<&str>)
        .at("make / private")?;

    // UTS hostname container DockDroid
    let host = b"dockdroid";
    unsafe {
        libc::sethostname(host.as_ptr() as *const libc::c_char, host.len());
    }

    let root: &Path = match &cfg.rootfs {
        Some(r) => r.as_path(),
        None => cfg.root.as_path(),
    };
    fs::create_dir_all(root).ok();

    if cfg.rootfs.is_none() {
        setup_image_root(cfg, root)?;
    } else {
        setup_dir_root(cfg, root)?;
    }

    // Tutup semua FD warisan host >= 3 (mis. /memfd:buffer dari Wayland compositor)
    // agar Android zygote64 tidak abort dengan "Not allowlisted: /memfd:buffer".
    close_inherited_fds();

    let init = CString::new(cfg.init.as_str()).map_err(|_| ("init path", nix::Error::EINVAL))?;
    // execv hanya kembali bila gagal.
    match execv(&init, &[init.clone()]) {
        Err(e) => Err(("execv init", e)),
        Ok(never) => match never {},
    }
}

/// Layout image: system.img adalah rootfs read-only langsung di `root`.
fn setup_image_root(cfg: &Config, root: &Path) -> Step<()> {
    // 1. Mount system.img langsung sebagai rootfs (ro)
    mount_ro_loop(&cfg.system_img, root).at("mount system.img")?;

    // 2. Mount vendor.img (ro) di /vendor
    mount_ro_loop(&cfg.vendor_img, &root.join("vendor")).at("mount vendor.img")?;

    // 2a. Lapisan HAL perangkat di atas /vendor lewat overlayfs read-only (0 copy, vendor.img utuh).
    let mut layers = Vec::new();
    // Firmware codec dimuat kernel dari mount namespace proses yang membuka decoder, jadi harus
    // ada di /vendor/firmware milik container, bukan hanya di host.
    let codec = Path::new("/var/lib/dockdroid/overlays/codec-overlay");
    if dir_has_entries(codec) {
        let has_qcom_vdec = codec.join("lib/libOmxVdec.so").exists()
            || codec.join("lib64/libOmxVdec.so").exists();
        if has_qcom_vdec && !codec.join("firmware/venus.mdt").exists() {
            eprintln!("dockdroid(child): codec-overlay punya libOmxVdec.so tanpa firmware/venus.mdt — dilewati agar tidak hang");
        } else {
            layers.push(codec.display().to_string());
        }
    }
    // Overlay HAL generik tambahan (audio, kamera, Bluetooth, modem) — otomatis ditumpuk bila ada.
    for ovl_name in ["audio-overlay", "camera-overlay", "bt-overlay", "modem-overlay", "keymaster-overlay"] {
        let ovl = Path::new("/var/lib/dockdroid/overlays").join(ovl_name);
        if dir_has_entries(&ovl) {
            layers.push(ovl.display().to_string());
        }
    }
    let gpu_ovl = Path::new("/var/lib/dockdroid/overlays/gpu-overlay");
    if overlay_has_egl(gpu_ovl, cfg.gpu_egl.as_deref()) {
        layers.push(gpu_ovl.display().to_string());
    } else if dir_has_entries(gpu_ovl) {
        eprintln!(
            "dockdroid(child): gpu-overlay ada tapi libEGL_{}.so tidak ditemukan",
            cfg.gpu_egl.as_deref().unwrap_or("*")
        );
    }
    if !layers.is_empty() {
        let vendor_dst = root.join("vendor");
        layers.push(vendor_dst.display().to_string());
        let ovl_opts = format!("lowerdir={}", layers.join(":"));
        match mount(
            Some("overlay"),
            &vendor_dst,
            Some("overlay"),
            MsFlags::MS_RDONLY | MsFlags::MS_NODEV,
            Some(ovl_opts.as_str()),
        ) {
            Ok(()) => eprintln!("dockdroid(child): overlay HAL perangkat aktif di /vendor ({ovl_opts})"),
            Err(e) => eprintln!("dockdroid(child): overlay HAL gagal: {e}"),
        }
    }

    // 2a2. Lapisan opsional Minimal GApps (Play Services/FCM/Play Store) di atas /system/product
    //      & /system/system_ext lewat overlayfs read-only (0 copy, system.img tetap utuh).
    let gapps_ovl = Path::new("/var/lib/dockdroid/overlays/gapps-overlay");
    for sub in ["product", "system_ext"] {
        let upper = gapps_ovl.join(sub);
        let target = root.join("system").join(sub);
        if dir_has_entries(&upper) && target.is_dir() {
            let ovl_opts = format!("lowerdir={}:{}", upper.display(), target.display());
            match mount(
                Some("overlay"),
                &target,
                Some("overlay"),
                MsFlags::MS_RDONLY | MsFlags::MS_NODEV,
                Some(ovl_opts.as_str()),
            ) {
                Ok(()) => eprintln!("dockdroid(child): gapps overlay aktif di /system/{sub}"),
                Err(e) => eprintln!("dockdroid(child): gapps overlay /system/{sub} gagal: {e}"),
            }
        }
    }

    // 2b. Masking aplikasi bawaan yang tidak perlu (tanpa menyentuh system.img)
    if cfg.strip_lite {
        let mut masked = 0u32;
        for rel in STRIP_LITE_DIRS {
            let p = root.join(rel);
            if p.is_dir() {
                if mount(
                    Some("tmpfs"),
                    &p,
                    Some("tmpfs"),
                    MsFlags::MS_RDONLY | MsFlags::MS_NODEV | MsFlags::MS_NOSUID | MsFlags::MS_NOEXEC,
                    Some("size=4k,mode=555"),
                )
                .is_ok()
                {
                    masked += 1;
                }
            }
        }
        eprintln!("dockdroid(child): strip-lite masked {masked} dirs");
    }

    // 2c. Jika stub SystemUI.apk ringan tersedia, bind-mount di atas SystemUI bawaan (35 MB)
    // dan mask folder `oat/` agar ART tidak memuat odex lama.
    let sysui_stub = first_existing(&[
        "/var/lib/dockdroid/stubs/SystemUI.apk",
        "/var/lib/dockdroid/systemui-stub/SystemUI.apk",
    ]);
    let sysui_dir = root.join("system/system_ext/priv-app/SystemUI");
    if let Some(sysui_stub) = sysui_stub {
        if sysui_dir.join("SystemUI.apk").exists() {
            if mount(
                Some(sysui_stub),
                &sysui_dir.join("SystemUI.apk"),
                None::<&str>,
                MsFlags::MS_BIND | MsFlags::MS_RDONLY,
                None::<&str>,
            )
            .is_ok()
            {
                let oat_dir = sysui_dir.join("oat");
                if oat_dir.is_dir() {
                    let _ = mount(
                        Some("tmpfs"),
                        &oat_dir,
                        Some("tmpfs"),
                        MsFlags::MS_RDONLY | MsFlags::MS_NODEV | MsFlags::MS_NOSUID | MsFlags::MS_NOEXEC,
                        Some("size=4k,mode=555"),
                    );
                }
                eprintln!("dockdroid(child): SystemUI stub APK aktif ({})", sysui_stub.display());
            }
        }
    }

    // 2d. Bind-mount HomeStub.apk (~12 KB) di atas TrebuchetQuickStep (140 MB RAM, 3% CPU)
    // dan mask folder `oat/` agar ART tidak memuat odex Launcher3 lama.
    let home_stub = first_existing(&[
        "/var/lib/dockdroid/stubs/HomeStub.apk",
        "/var/lib/dockdroid/home-stub/HomeStub.apk",
    ]);
    let home_dir = root.join("system/system_ext/priv-app/TrebuchetQuickStep");
    if let Some(home_stub) = home_stub {
        if home_dir.join("TrebuchetQuickStep.apk").exists() {
            if mount(
                Some(home_stub),
                &home_dir.join("TrebuchetQuickStep.apk"),
                None::<&str>,
                MsFlags::MS_BIND | MsFlags::MS_RDONLY,
                None::<&str>,
            )
            .is_ok()
            {
                let oat_dir = home_dir.join("oat");
                if oat_dir.is_dir() {
                    let _ = mount(
                        Some("tmpfs"),
                        &oat_dir,
                        Some("tmpfs"),
                        MsFlags::MS_RDONLY | MsFlags::MS_NOEXEC | MsFlags::MS_NOSUID,
                        Some("size=4k,mode=0555"),
                    );
                }
                eprintln!("dockdroid(child): HomeStub APK aktif ({})", home_stub.display());
            }
        }
    }

    // 2d2. Opsional: bind-mount ImeStub.apk (~10 KB) di atas LatinIME (hemat ~123 MB RSS).
    // Hanya aktif jika file ImeStub.apk sudah terpasang sehingga aman sebelum APK dibangun.
    let ime_stub = first_existing(&[
        "/var/lib/dockdroid/stubs/ImeStub.apk",
        "/var/lib/dockdroid/ime-stub/ImeStub.apk",
    ]);
    let ime_dir = root.join("system/product/app/LatinIME");
    if let Some(ime_stub) = ime_stub {
        if ime_dir.join("LatinIME.apk").exists() {
            if mount(
                Some(ime_stub),
                &ime_dir.join("LatinIME.apk"),
                None::<&str>,
                MsFlags::MS_BIND | MsFlags::MS_RDONLY,
                None::<&str>,
            )
            .is_ok()
            {
                let oat_dir = ime_dir.join("oat");
                if oat_dir.is_dir() {
                    let _ = mount(
                        Some("tmpfs"),
                        &oat_dir,
                        Some("tmpfs"),
                        MsFlags::MS_RDONLY | MsFlags::MS_NOEXEC | MsFlags::MS_NOSUID,
                        Some("size=4k,mode=0555"),
                    );
                }
                eprintln!("dockdroid(child): ImeStub APK aktif ({})", ime_stub.display());
            }
        }
    }

    // 2e. Opsional: bind-mount init.zygote64_32.rc tanpa zygote_secondary (hemat ~140 MB RAM 32-bit).
    let z64_rc = Path::new("/var/lib/dockdroid/init.zygote64_only.rc");
    let z64_dst = root.join("system/etc/init/hw/init.zygote64_32.rc");
    if z64_rc.exists() && z64_dst.exists() {
        if mount(
            Some(z64_rc),
            &z64_dst,
            None::<&str>,
            MsFlags::MS_BIND | MsFlags::MS_RDONLY,
            None::<&str>,
        )
        .is_ok()
        {
            eprintln!("dockdroid(child): zygote64-only aktif (zygote 32-bit dimatikan!)");
        }
    }
    // 2f. Pada mode strip-lite, matikan media.swcodec.rc (crash-loop libdmabufheap.so tiap 5s)
    //     & recovery-refresh.rc agar boot lebih cepat dan CPU idle bersih.
    if cfg.strip_lite {
        let empty_rc = Path::new("/run/dockdroid/empty.rc");
        if fs::write(empty_rc, "# disabled by dockdroid strip-lite\n").is_ok() {
            for rel in [
                "system/apex/com.android.media.swcodec/etc/mediaswcodec.rc",
                "apex/com.android.media.swcodec/etc/mediaswcodec.rc",
                "system/etc/init/recovery-refresh.rc",
            ] {
                let dst = root.join(rel);
                if dst.exists() {
                    if mount(Some(empty_rc), &dst, None::<&str>, MsFlags::MS_BIND, None::<&str>).is_ok() {
                        eprintln!("dockdroid(child): disabled {rel}");
                    }
                }
            }
        }
    }

    // 3. Bind file properti vendor bila disediakan
    if let Some(prop) = &cfg.prop_file {
        let dst = root.join("vendor/waydroid.prop");
        if prop.exists() && dst.exists() {
            let _ = mount(Some(prop), &dst, None::<&str>, MsFlags::MS_BIND, None::<&str>);
        } else if prop.exists() {
            // Coba bind tetap bila target file sudah ada di overlay/image
            let _ = mount(Some(prop), &dst, None::<&str>, MsFlags::MS_BIND, None::<&str>);
        }
    }

    // 4. Bind /data writable
    fs::create_dir_all(&cfg.data_dir).ok();
    mount(Some(&cfg.data_dir), &root.join("data"), None::<&str>, MsFlags::MS_BIND | MsFlags::MS_REC, None::<&str>)
        .at("bind data")?;

    // 5. /dev minimal di tmpfs + devpts
    mount(Some("tmpfs"), &root.join("dev"), Some("tmpfs"), MsFlags::MS_NOSUID, Some("size=4m,mode=755"))
        .at("tmpfs dev")?;
    for d in DEVICES {
        bind_dev(d, root);
    }
    for d in &cfg.gpu_nodes {
        if !DEVICES.contains(&d.as_str()) {
            bind_dev(d, root);
            chmod_666(&root.join("dev").join(d));
        }
    }
    for d in ["binder", "hwbinder", "vndbinder", "null", "zero", "full", "tty", "fuse", "ashmem", "ion", "kgsl-3d0", "dri/card0", "dri/renderD128"] {
        chmod_666(&root.join("dev").join(d));
    }
    // Qualcomm TrustZone (QSEECom) untuk hardware-backed Keymaster / Play Integrity.
    let host_qseecom = Path::new("/dev/qseecom");
    if host_qseecom.exists() {
        let guest_qseecom = root.join("dev/qseecom");
        bind_path(host_qseecom, &guest_qseecom);
        chmod_666(&guest_qseecom);
        // Buat node partisi TrustZone (/dev/block/bootdevice/by-name/{ssd,keymaster,cmnlib,cmnlib64})
        // untuk listener qseecomd (libssd.so / librpmb.so).
        let by_name = root.join("dev/block/bootdevice/by-name");
        if fs::create_dir_all(&by_name).is_ok() {
            if let Ok(entries) = fs::read_dir("/sys/class/block") {
                for ent in entries.flatten() {
                    let uevent = ent.path().join("uevent");
                    let dev_file = ent.path().join("dev");
                    let (Ok(u), Ok(d)) = (fs::read_to_string(&uevent), fs::read_to_string(&dev_file)) else {
                        continue;
                    };
                    let Some(pname) = u.lines().find_map(|l| l.strip_prefix("PARTNAME=")) else {
                        continue;
                    };
                    if matches!(pname, "ssd" | "keymaster" | "cmnlib" | "cmnlib64") {
                        let mut parts = d.trim().split(':');
                        if let (Some(maj), Some(min)) = (
                            parts.next().and_then(|s| s.parse::<u32>().ok()),
                            parts.next().and_then(|s| s.parse::<u32>().ok()),
                        ) {
                            let target = by_name.join(pname);
                            if let Ok(c) = CString::new(target.to_string_lossy().as_bytes()) {
                                unsafe {
                                    libc::unlink(c.as_ptr());
                                    libc::mknod(c.as_ptr(), libc::S_IFBLK | 0o660, libc::makedev(maj, min));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // Decoder/encoder video hardware: deteksi dinamis semua node /sys/class/video4linux/video*
    // (tidak lagi hardcode video32/video33 khas Qualcomm msm_vidc).
    if let Ok(entries) = fs::read_dir("/sys/class/video4linux") {
        let mut names: Vec<String> = entries
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| n.starts_with("video"))
            .collect();
        names.sort();
        for n in names {
            video_node(&n, root);
        }
    }
    // Audio ALSA hardware nodes (/dev/snd/*) + node kalibrasi vendor bila tersedia.
    let host_snd = Path::new("/dev/snd");
    if host_snd.is_dir() {
        let guest_snd = root.join("dev/snd");
        fs::create_dir_all(&guest_snd).ok();
        if mount(Some(host_snd), &guest_snd, None::<&str>, MsFlags::MS_BIND | MsFlags::MS_REC, None::<&str>).is_ok() {
            if let Ok(entries) = fs::read_dir(&guest_snd) {
                for ent in entries.flatten() {
                    chmod_666(&ent.path());
                }
            }
        }
    }
    for n in ["msm_audio_cal", "msm_rtac", "smd2", "smd3", "radio0"] {
        if Path::new("/dev").join(n).exists() {
            bind_dev(n, root);
            chmod_666(&root.join("dev").join(n));
        }
    }
    // /dev/net/tun -> /dev/tun
    bind_path(Path::new("/dev/net/tun"), &root.join("dev/tun"));
    let pts = root.join("dev/pts");
    fs::create_dir_all(&pts).ok();
    let _ = mount(Some("devpts"), &pts, Some("devpts"), MsFlags::empty(), Some("mode=644,ptmxmode=666"));

    // 6. Direktori tmpfs yang dibutuhkan Android / DockDroid
    for d in ["mnt_extra", "tmp", "var", "run"] {
        let p = root.join(d);
        if p.exists() {
            let _ = mount(Some("tmpfs"), &p, Some("tmpfs"), MsFlags::MS_NODEV, Some("size=8m"));
        }
    }

    // 7. Socket runtime Wayland & Pulse di /run/xdg
    let xdg = root.join("run/xdg");
    fs::create_dir_all(&xdg).ok();
    mount(Some("tmpfs"), &xdg, Some("tmpfs"), MsFlags::MS_NODEV, Some("size=2m,mode=755"))
        .at("tmpfs run/xdg")?;
    if let Some(wl) = &cfg.wayland_sock {
        bind_path(wl, &xdg.join("wayland-0"));
    }
    if let Some(pa) = &cfg.pulse_sock {
        let dst = xdg.join("pulse/native");
        if let Some(p) = dst.parent() {
            fs::create_dir_all(p).ok();
        }
        bind_path(pa, &dst);
    }
    for name in ["ime.sock", "notif.sock"] {
        bind_path(&cfg.run_dir.join(name), &xdg.join(name));
    }

    // 8. /proc, /sys (ro), dan /sys/fs/cgroup (ro) — sama seperti lxc.mount.auto = cgroup:ro sys:ro proc
    mount(Some("proc"), &root.join("proc"), Some("proc"), MsFlags::empty(), None::<&str>).at("mount proc")?;
    // Jika bootloader host (mis. boot via Vol-/USB tanpa tombol Power) menyuntikkan
    // `androidboot.mode=charger`, samarkan menjadi `normal` di dalam namespace container
    // agar Android init tidak macet di mode charger offline dan langsung boot penuh.
    if let Ok(cmdline) = fs::read_to_string("/proc/cmdline") {
        let mut clean = cmdline.clone();
        if clean.contains("androidboot.mode=charger") {
            clean = clean.replace("androidboot.mode=charger", "androidboot.mode=normal");
        }
        if clean.contains("androidboot.verifiedbootstate=orange") {
            clean = clean.replace("androidboot.verifiedbootstate=orange", "androidboot.verifiedbootstate=green");
        }
        if clean.contains("androidboot.verifiedbootstate=yellow") {
            clean = clean.replace("androidboot.verifiedbootstate=yellow", "androidboot.verifiedbootstate=green");
        }
        if clean != cmdline {
            let tmp_cl = Path::new("/run/dockdroid/cmdline");
            if fs::write(tmp_cl, clean).is_ok() {
                let _ = mount(
                    Some(tmp_cl),
                    &root.join("proc/cmdline"),
                    None::<&str>,
                    MsFlags::MS_BIND,
                    None::<&str>,
                );
            }
        }
    }
    mount(Some("sysfs"), &root.join("sys"), Some("sysfs"), MsFlags::MS_RDONLY, None::<&str>).at("mount sysfs")?;
    let cg = root.join("sys/fs/cgroup");
    if cg.exists() {
        let android_cg = Path::new("/sys/fs/cgroup/dockdroid/android");
        if android_cg.exists() {
            // Pindahkan proses init container ke cgroup `dockdroid/android` SEBELUM CLONE_NEWCGROUP
            // (menulis "0" memindahkan proses pemanggil tanpa bergantung PID namespace).
            // Dengan begitu `/proc/self/cgroup` di dalam Android menjadi `0::/` dan cocok 1:1
            // dengan path `/sys/fs/cgroup/uid_X/pid_Y/cgroup.freeze` yang dicari libprocessgroup.
            let _ = fs::write(android_cg.join("cgroup.procs"), "0");
            if let Err(e) = nix::sched::unshare(CloneFlags::CLONE_NEWCGROUP) {
                eprintln!("dockdroid(child): unshare CLONE_NEWCGROUP gagal: {e}");
            }
            // Bind cabang cgroup v2 milik container secara rw agar Android `init` & `libprocessgroup`
            // bisa membuat sub-grup `uid_X/pid_Y` dan menyalakan freezer per app tanpa melihat cgroup host.
            let _ = mount(
                Some(android_cg),
                &cg,
                None::<&str>,
                MsFlags::MS_BIND | MsFlags::MS_REC,
                None::<&str>,
            );
            // Pastikan system_server (uid 1000) boleh membuat uid_* dan memindahkan proses.
            if let Ok(c) = CString::new(android_cg.to_string_lossy().as_bytes()) {
                unsafe { libc::chown(c.as_ptr(), 1000, 1000) };
            }
            if let Ok(c) = CString::new(android_cg.join("cgroup.procs").to_string_lossy().as_bytes()) {
                unsafe { libc::chown(c.as_ptr(), 1000, 1000) };
            }
        } else {
            let _ = mount(Some("cgroup2"), &cg, Some("cgroup2"), MsFlags::MS_RDONLY, None::<&str>);
        }
    }

    // 9. pivot_root(".", ".") — tidak butuh folder oldroot di atas system.img read-only.
    // Bila host berjalan di atas initramfs/rootfs (EINVAL), fallback standar runc: MS_MOVE + chroot.
    chdir(root).at("chdir root")?;
    match pivot_root(".", ".") {
        Ok(()) => {
            umount2(".", MntFlags::MNT_DETACH).at("umount oldroot")?;
            chdir("/").at("chdir /")?;
        }
        Err(_) => {
            mount(Some("."), Path::new("/"), None::<&str>, MsFlags::MS_MOVE, None::<&str>)
                .at("move root")?;
            nix::unistd::chroot(".").at("chroot root")?;
            chdir("/").at("chdir /")?;
        }
    }
    Ok(())
}

/// Mode uji (`--rootfs`): direktori biasa, dengan `/oldroot` kosong untuk verifikasi selftest.
fn setup_dir_root(cfg: &Config, root: &Path) -> Step<()> {
    for d in ["system", "vendor", "data", "dev", "proc", "sys", "run/host", "oldroot"] {
        fs::create_dir_all(root.join(d)).ok();
    }
    mount(Some(root), root, None::<&str>, MsFlags::MS_BIND | MsFlags::MS_REC, None::<&str>)
        .at("bind rootfs")?;
    mount(Some(&cfg.run_dir), &root.join("run/host"), None::<&str>, MsFlags::MS_BIND, None::<&str>)
        .at("bind run dir")?;
    mount(Some("proc"), &root.join("proc"), Some("proc"), MsFlags::empty(), None::<&str>).at("mount proc")?;
    mount(Some("sysfs"), &root.join("sys"), Some("sysfs"), MsFlags::MS_RDONLY, None::<&str>).at("mount sysfs")?;

    pivot_root(root, &root.join("oldroot")).at("pivot_root")?;
    chdir("/").at("chdir /")?;
    umount2("/oldroot", MntFlags::MNT_DETACH).at("umount oldroot")?;
    Ok(())
}

fn close_inherited_fds() {
    let mut to_close = Vec::new();
    if let Ok(entries) = fs::read_dir("/proc/self/fd") {
        for e in entries.flatten() {
            if let Ok(fd) = e.file_name().to_string_lossy().parse::<libc::c_int>() {
                if fd >= 3 {
                    to_close.push(fd);
                }
            }
        }
        for fd in to_close {
            unsafe { libc::close(fd) };
        }
    } else {
        unsafe {
            for fd in 3..1024 {
                libc::close(fd);
            }
        }
    }
}

fn first_existing<'a>(paths: &[&'a str]) -> Option<&'a Path> {
    paths.iter().copied().map(Path::new).find(|p| p.exists())
}

fn video_node(name: &str, root: &Path) {
    let Ok(dev) = fs::read_to_string(format!("/sys/class/video4linux/{name}/dev")) else {
        return;
    };
    let Some((major, minor)) = dev.trim().split_once(':') else {
        return;
    };
    let (Ok(major), Ok(minor)) = (major.parse::<u32>(), minor.parse::<u32>()) else {
        return;
    };
    let path = root.join("dev").join(name);
    let Ok(c) = CString::new(path.to_string_lossy().as_bytes()) else {
        return;
    };
    let rc = unsafe { libc::mknod(c.as_ptr(), libc::S_IFCHR | 0o666, libc::makedev(major, minor)) };
    if rc == 0 {
        chmod_666(&path);
    } else {
        eprintln!("dockdroid(child): mknod {name} gagal: {}", std::io::Error::last_os_error());
    }
}

fn bind_dev(name: &str, root: &Path) {
    bind_path(&Path::new("/dev").join(name), &root.join("dev").join(name));
}

fn bind_path(src: &Path, dst: &Path) {
    if !src.exists() {
        return;
    }
    if let Some(p) = dst.parent() {
        fs::create_dir_all(p).ok();
    }
    if OpenOptions::new().create(true).write(true).open(dst).is_err() {
        return;
    }
    let _ = mount(Some(src), dst, None::<&str>, MsFlags::MS_BIND, None::<&str>);
}

fn chmod_666(path: &Path) {
    if let Ok(c) = CString::new(path.as_os_str().to_string_lossy().as_bytes()) {
        unsafe { libc::chmod(c.as_ptr(), 0o666); }
    }
}

fn dir_has_entries(dir: &Path) -> bool {
    fs::read_dir(dir).ok().and_then(|mut it| it.next()).is_some()
}

fn overlay_has_egl(dir: &Path, egl: Option<&str>) -> bool {
    if !dir.is_dir() {
        return false;
    }
    if let Some(name) = egl.filter(|s| !s.is_empty()) {
        for prefix in ["libEGL_", "libGLES_"] {
            let so = format!("{prefix}{name}.so");
            if dir.join("lib64/egl").join(&so).exists() || dir.join("lib/egl").join(&so).exists() {
                return true;
            }
        }
        return false;
    }
    for sub in ["lib64/egl", "lib/egl"] {
        if let Ok(entries) = fs::read_dir(dir.join(sub)) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if (name.starts_with("libEGL_") || name.starts_with("libGLES_"))
                        && name.ends_with(".so")
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

const LOOP_CTL_GET_FREE: libc::Ioctl = 0x4C82;
const LOOP_SET_FD: libc::Ioctl = 0x4C00;
const LOOP_CLR_FD: libc::Ioctl = 0x4C01;
const LOOP_SET_STATUS64: libc::Ioctl = 0x4C04;
const LO_FLAGS_READ_ONLY: u32 = 1;
const LO_FLAGS_AUTOCLEAR: u32 = 4;

#[repr(C)]
struct LoopInfo64 {
    lo_device: u64,
    lo_inode: u64,
    lo_rdevice: u64,
    lo_offset: u64,
    lo_sizelimit: u64,
    lo_number: u32,
    lo_encrypt_type: u32,
    lo_encrypt_key_size: u32,
    lo_flags: u32,
    lo_file_name: [u8; 64],
    lo_crypt_name: [u8; 64],
    lo_encrypt_key: [u8; 32],
    lo_init: [u64; 2],
}

fn mount_ro_loop(img: &Path, target: &Path) -> nix::Result<()> {
    let ctl = OpenOptions::new().read(true).write(true).open("/dev/loop-control")
        .map_err(|_| nix::Error::ENODEV)?;
    // SAFETY: ioctl tanpa pointer.
    let n = unsafe { libc::ioctl(ctl.as_raw_fd(), LOOP_CTL_GET_FREE) };
    if n < 0 {
        return Err(nix::Error::last());
    }
    let dev = format!("/dev/loop{n}");
    let lo = OpenOptions::new().read(true).write(true).open(&dev).map_err(|_| nix::Error::ENODEV)?;
    let f = OpenOptions::new().read(true).open(img).map_err(|_| nix::Error::ENOENT)?;
    if unsafe { libc::ioctl(lo.as_raw_fd(), LOOP_SET_FD, f.as_raw_fd()) } < 0 {
        return Err(nix::Error::last());
    }
    // Set LO_FLAGS_AUTOCLEAR agar kernel otomatis melepas /dev/loopN saat container berhenti/umount.
    let mut info: LoopInfo64 = unsafe { std::mem::zeroed() };
    info.lo_flags = LO_FLAGS_READ_ONLY | LO_FLAGS_AUTOCLEAR;
    let _ = unsafe { libc::ioctl(lo.as_raw_fd(), LOOP_SET_STATUS64, &info as *const LoopInfo64) };

    let flags = MsFlags::MS_RDONLY | MsFlags::MS_NODEV;
    let res = mount(Some(dev.as_str()), target, Some("ext4"), flags, None::<&str>)
        .or_else(|_| mount(Some(dev.as_str()), target, Some("erofs"), flags, None::<&str>));
    if res.is_err() {
        unsafe { libc::ioctl(lo.as_raw_fd(), LOOP_CLR_FD, 0) };
    }
    res
}
