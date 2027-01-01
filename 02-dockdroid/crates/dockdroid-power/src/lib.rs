//! Freezer + reclaim ke ZRAM.
//! Kernel 4.19 tidak punya `cgroup.freeze` (v2, 5.2+): otomatis jatuh ke
//! cgroup v1 `freezer.state`.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Backend {
    V2,
    V1Freezer,
}

pub struct AppCg {
    /// Direktori cgroup untuk freeze/thaw (v2 atau v1 freezer).
    dir: PathBuf,
    /// Direktori cgroup terpisah untuk kontrol `memory`/`cpuset` bila kernel hybrid (mis. 4.19 + cgroup2).
    res_dir: Option<PathBuf>,
    be: Backend,
    res_v2: bool,
}

pub fn parse_kernel(rel: &str) -> (u32, u32) {
    let mut it = rel.trim().split(|c: char| !c.is_ascii_digit());
    let a = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let b = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (a, b)
}

/// Menentukan `(freezer_backend, resource_uses_cgroup_v2)`.
/// Kernel 4.19 dengan cgroup2 aktif memakai v1 untuk freeze (karena `cgroup.freeze` baru ada di 5.2+),
/// tetapi tetap memakai v2 untuk `memory` dan `cpuset`.
pub fn detect_backends(rel: &str, has_v2_controllers: bool) -> (Backend, bool) {
    let freezer_be = if has_v2_controllers && parse_kernel(rel) >= (5, 2) {
        Backend::V2
    } else {
        Backend::V1Freezer
    };
    (freezer_be, has_v2_controllers)
}

impl AppCg {
    pub fn create(name: &str) -> io::Result<Self> {
        let rel = fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
        let has_v2 = Path::new("/sys/fs/cgroup/cgroup.controllers").exists();
        let v2_dir = PathBuf::from("/sys/fs/cgroup/dockdroid").join(name);
        // Utamakan deteksi kemampuan nyata (`cgroup.freeze` bisa di-backport ke kernel 4.19!).
        let (mut be, res_v2) = detect_backends(&rel, has_v2);
        if has_v2 {
            let _ = fs::create_dir_all(&v2_dir);
            if v2_dir.join("cgroup.freeze").exists() {
                be = Backend::V2;
            }
        }
        let dir = match be {
            Backend::V2 => v2_dir.clone(),
            Backend::V1Freezer => PathBuf::from("/sys/fs/cgroup/freezer/dockdroid").join(name),
        };
        let res_dir = if res_v2 && be != Backend::V2 {
            let _ = fs::create_dir_all(&v2_dir);
            let _ = fs::write("/sys/fs/cgroup/cgroup.subtree_control", "+memory +cpuset");
            let _ = fs::write("/sys/fs/cgroup/dockdroid/cgroup.subtree_control", "+memory +cpuset");
            Some(v2_dir)
        } else {
            if be == Backend::V2 {
                let _ = fs::write("/sys/fs/cgroup/cgroup.subtree_control", "+memory +cpuset");
                let _ = fs::write("/sys/fs/cgroup/dockdroid/cgroup.subtree_control", "+memory +cpuset");
            }
            None
        };
        // Jika mode hybrid 4.19 dan cgroup2 tersedia, jangan gagalkan start hanya karena mount v1 freezer belum siap.
        if be == Backend::V1Freezer {
            // Jangan buat subdirektori di dalam cgroup2 bila /sys/fs/cgroup/freezer bukan mount v1 freezer asli.
            if Path::new("/sys/fs/cgroup/freezer/freezer.state").exists() {
                if let Err(e) = fs::create_dir_all(&dir) {
                    if res_dir.is_none() {
                        return Err(e);
                    }
                }
            }
        } else if let Err(e) = fs::create_dir_all(&dir) {
            return Err(e);
        }
        Ok(Self { dir, res_dir, be, res_v2 })
    }

    pub fn backend(&self) -> Backend {
        self.be
    }

    pub fn resource_is_v2(&self) -> bool {
        self.res_v2
    }

    pub fn attach(&self, pid: u32) -> io::Result<()> {
        let p = pid.to_string();
        if let Some(ref rd) = self.res_dir {
            let _ = fs::write(rd.join("cgroup.procs"), &p);
        }
        // Pada mode v1 murni (atau hybrid tanpa v2 controller tertentu), ikut lampirkan ke v1 memory/cpuset bila ada.
        if self.be == Backend::V1Freezer {
            for sub in ["memory", "cpuset"] {
                let v1_dir = PathBuf::from(format!("/sys/fs/cgroup/{sub}/dockdroid/android"));
                if v1_dir.exists() {
                    let _ = fs::write(v1_dir.join("cgroup.procs"), &p);
                    let _ = fs::write(v1_dir.join("tasks"), &p);
                }
            }
        }
        if self.dir.exists() {
            if fs::write(self.dir.join("cgroup.procs"), &p).is_ok() {
                return Ok(());
            }
            fs::write(self.dir.join("tasks"), &p)
        } else if self.res_dir.is_some() {
            Ok(())
        } else {
            Err(io::Error::new(io::ErrorKind::NotFound, "cgroup freezer dir missing"))
        }
    }

    pub fn freeze(&self) -> io::Result<()> {
        match self.be {
            Backend::V2 => fs::write(self.dir.join("cgroup.freeze"), "1"),
            Backend::V1Freezer => fs::write(self.dir.join("freezer.state"), "FROZEN"),
        }
    }

    pub fn thaw(&self) -> io::Result<()> {
        match self.be {
            Backend::V2 => fs::write(self.dir.join("cgroup.freeze"), "0"),
            Backend::V1Freezer => fs::write(self.dir.join("freezer.state"), "THAWED"),
        }
    }

    /// `memory.reclaim` butuh kernel 5.19+; di 4.19 no-op (tekanan sistem + swappiness yang bekerja).
    pub fn compress(&self, bytes: &str) -> io::Result<()> {
        let p = self.dir.join("memory.reclaim");
        if p.exists() { fs::write(p, bytes) } else { Ok(()) }
    }

    /// Terapkan batas memori cgroup (`memory.high=max` agar tidak mencekik launch; `max_mb=0` berarti `max`/tanpa OOM cap).
    /// Bekerja baik pada mode pure v2 maupun hybrid (kernel 4.19 + cgroup2 `memory`).
    pub fn set_memory_limits(&self, _high_mb: u32, max_mb: u32) -> io::Result<()> {
        let max_val = if max_mb == 0 {
            "max".to_string()
        } else {
            ((max_mb as u64) * 1024 * 1024).to_string()
        };
        if self.res_v2 {
            let rd = self.res_dir.as_deref().unwrap_or(&self.dir);
            let _ = fs::write("/sys/fs/cgroup/cgroup.subtree_control", "+memory +cpuset");
            let _ = fs::write("/sys/fs/cgroup/dockdroid/cgroup.subtree_control", "+memory +cpuset");
            let _ = fs::write(rd.join("memory.high"), "max");
            let p = rd.join("memory.max");
            return if p.exists() {
                fs::write(p, &max_val)
            } else if max_mb == 0 {
                Ok(())
            } else {
                Err(missing("memory"))
            };
        }
        if max_mb > 0 {
            let dir = Path::new("/sys/fs/cgroup/memory/dockdroid/android");
            if Path::new("/sys/fs/cgroup/memory").exists() {
                let _ = fs::create_dir_all(dir);
                let p = dir.join("memory.limit_in_bytes");
                if p.exists() {
                    let _ = fs::write(p, &max_val);
                }
            }
        }
        Ok(())
    }

    /// Ikat container ke core CPU tertentu (mis. "4-7" untuk cluster kencang big.LITTLE).
    /// Bekerja baik pada mode pure v2 maupun hybrid (kernel 4.19 + cgroup2 `cpuset`), dengan fallback v1.
    pub fn pin_cores(&self, cpus: &str) -> io::Result<()> {
        if cpus.is_empty() {
            return Ok(());
        }
        if self.res_v2 {
            let rd = self.res_dir.as_deref().unwrap_or(&self.dir);
            let _ = fs::write("/sys/fs/cgroup/cgroup.subtree_control", "+cpuset");
            let _ = fs::write("/sys/fs/cgroup/dockdroid/cgroup.subtree_control", "+cpuset");
            let _ = fs::write(rd.join("cpuset.mems"), "0");
            let p = rd.join("cpuset.cpus");
            return if p.exists() { fs::write(p, cpus) } else { Err(missing("cpuset")) };
        }
        if Path::new("/sys/fs/cgroup/cpuset").exists() {
            let dir = Path::new("/sys/fs/cgroup/cpuset/dockdroid/android");
            let _ = fs::create_dir_all(dir);
            let _ = fs::write(dir.join("cpuset.mems"), "0");
            let p = dir.join("cpuset.cpus");
            if p.exists() {
                return fs::write(p, cpus);
            }
        }
        Err(missing("cpuset"))
    }

    /// Hentikan seluruh proses dalam cgroup (termasuk sub-grup `uid_X/pid_Y` buatan Android).
    pub fn kill_all(&self) -> io::Result<()> {
        let _ = self.thaw();
        let kill_file = self.dir.join("cgroup.kill");
        if kill_file.exists() && fs::write(&kill_file, "1").is_ok() {
            return Ok(());
        }
        #[cfg(target_os = "linux")]
        {
            extern "C" {
                fn kill(pid: i32, sig: i32) -> i32;
            }
            for pid in collect_cgroup_pids(&self.dir) {
                if pid > 1 {
                    unsafe { kill(pid as i32, 9) }; // SIGKILL
                }
            }
        }
        Ok(())
    }

    /// Path direktori cgroup utama milik container ini.
    pub fn path(&self) -> &Path {
        &self.dir
    }
}

/// Informasi satu proses app di dalam sub-grup cgroup (`uid_X/pid_Y`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppProc {
    pub pid: u32,
    pub oom_score_adj: i32,
    pub frozen: bool,
}

/// Kumpulkan seluruh PID dari `dir/cgroup.procs` dan semua sub-direktori secara rekursif.
pub fn collect_cgroup_pids(dir: &Path) -> Vec<u32> {
    let mut pids = Vec::new();
    collect_cgroup_pids_inner(dir, &mut pids);
    pids.sort_unstable();
    pids.dedup();
    pids
}

fn collect_cgroup_pids_inner(dir: &Path, out: &mut Vec<u32>) {
    let procs = fs::read_to_string(dir.join("cgroup.procs"))
        .or_else(|_| fs::read_to_string(dir.join("tasks")));
    if let Ok(procs) = procs {
        for line in procs.lines() {
            if let Ok(pid) = line.trim().parse::<u32>() {
                if pid > 1 {
                    out.push(pid);
                }
            }
        }
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect_cgroup_pids_inner(&p, out);
            }
        }
    }
}

/// Pindahkan halaman memori satu proses ke zram lewat `/proc/<pid>/reclaim` (kernel 4.19+).
pub fn reclaim_pid(pid: u32, mode: &str) -> io::Result<()> {
    let p = format!("/proc/{pid}/reclaim");
    if Path::new(&p).exists() {
        fs::write(p, mode)
    } else {
        Ok(())
    }
}

/// Daftar kandidat proses app dari sub-grup `uid_*/pid_*` di dalam cgroup container.
pub fn list_app_candidates(root_cg: &Path) -> Vec<AppProc> {
    let mut out = Vec::new();
    let Ok(uids) = fs::read_dir(root_cg) else {
        return out;
    };
    for u in uids.flatten() {
        let name = u.file_name();
        if !name.to_string_lossy().starts_with("uid_") {
            continue;
        }
        let u_path = u.path();
        let Ok(pids) = fs::read_dir(&u_path) else {
            continue;
        };
        for p in pids.flatten() {
            let pname = p.file_name();
            if !pname.to_string_lossy().starts_with("pid_") {
                continue;
            }
            let p_path = p.path();
            let frozen = fs::read_to_string(p_path.join("cgroup.freeze"))
                .map(|s| s.trim() == "1")
                .unwrap_or(false);
            let Ok(procs) = fs::read_to_string(p_path.join("cgroup.procs")) else {
                continue;
            };
            for line in procs.lines() {
                let Ok(pid) = line.trim().parse::<u32>() else {
                    continue;
                };
                if pid <= 1 {
                    continue;
                }
                let oom = fs::read_to_string(format!("/proc/{pid}/oom_score_adj"))
                    .ok()
                    .and_then(|s| s.trim().parse::<i32>().ok())
                    .unwrap_or(0);
                out.push(AppProc { pid, oom_score_adj: oom, frozen });
            }
        }
    }
    out
}

/// Pilih satu korban app latar dengan `oom_score_adj >= min_oom` tertinggi.
pub fn pick_kill_candidate(procs: &[AppProc], min_oom: i32) -> Option<AppProc> {
    procs
        .iter()
        .filter(|p| p.oom_score_adj >= min_oom)
        .max_by_key(|p| (p.oom_score_adj, p.frozen))
        .cloned()
}

/// Membaca `SwapFree` host dalam MB dari `/proc/meminfo`.
pub fn swap_free_mb() -> Option<u64> {
    let s = fs::read_to_string("/proc/meminfo").ok()?;
    parse_meminfo_mb(&s, "SwapFree:")
}

pub fn parse_meminfo_mb(s: &str, key: &str) -> Option<u64> {
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb / 1024);
        }
    }
    None
}

/// Controller tidak tersedia, mis. sudah dipegang hierarki cgroup v1 milik Android.
fn missing(controller: &str) -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, format!("controller cgroup '{controller}' tidak tersedia, batas TIDAK diterapkan"))
}

/// Aktifkan ZRAM zstd (untuk uji mandiri; di OS biasanya dilakukan init).
pub fn setup_zram(size_bytes: u64) -> io::Result<()> {
    let z = "/sys/block/zram0";
    fs::write(format!("{z}/comp_algorithm"), "zstd").ok();
    fs::write(format!("{z}/disksize"), size_bytes.to_string())
}

/// Membaca `MemAvailable` host dalam MB dari `/proc/meminfo`.
pub fn mem_available_mb() -> Option<u64> {
    let s = fs::read_to_string("/proc/meminfo").ok()?;
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix("MemAvailable:") {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb / 1024);
        }
    }
    None
}

/// Tekanan memori PSI (`some avg10`), None bila kernel tanpa PSI (4.19 butuh CONFIG_PSI).
pub fn psi_memory_avg10() -> Option<f32> {
    let s = fs::read_to_string("/proc/pressure/memory").ok()?;
    parse_psi_avg10(&s)
}

pub fn parse_psi_avg10(s: &str) -> Option<f32> {
    let line = s.lines().find(|l| l.starts_with("some"))?;
    let v = line.split_whitespace().find_map(|t| t.strip_prefix("avg10="))?;
    v.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kernel_version() {
        assert_eq!(parse_kernel("4.19.157-perf+\n"), (4, 19));
        assert!(parse_kernel("5.10.0") >= (5, 2));
    }
    #[test]
    fn hybrid_backend_detection() {
        // Kernel 4.19 + cgroup2 aktif (seperti os-init): freeze v1, memory/cpuset v2.
        assert_eq!(detect_backends("4.19.325", true), (Backend::V1Freezer, true));
        // Kernel 4.19 tanpa cgroup2: semua v1.
        assert_eq!(detect_backends("4.19.325", false), (Backend::V1Freezer, false));
        // Kernel 5.10+ dengan cgroup2: semua v2.
        assert_eq!(detect_backends("5.10.100", true), (Backend::V2, true));
    }
    #[test]
    fn psi() {
        let s = "some avg10=1.25 avg60=0.50 avg300=0.10 total=123\nfull avg10=0.00 avg60=0 avg300=0 total=0\n";
        assert_eq!(parse_psi_avg10(s), Some(1.25));
    }
    #[test]
    fn meminfo_swap_free() {
        let s = "MemTotal: 1875320 kB\nSwapFree: 1436408 kB\n";
        assert_eq!(parse_meminfo_mb(s, "SwapFree:"), Some(1402));
        assert_eq!(parse_meminfo_mb(s, "Missing:"), None);
    }
    #[test]
    fn kill_candidate_skips_foreground() {
        let procs = vec![
            AppProc { pid: 100, oom_score_adj: 0, frozen: false },
            AppProc { pid: 101, oom_score_adj: 200, frozen: false },
            AppProc { pid: 102, oom_score_adj: 900, frozen: false },
            AppProc { pid: 103, oom_score_adj: 900, frozen: true },
            AppProc { pid: 104, oom_score_adj: 950, frozen: false },
        ];
        assert_eq!(pick_kill_candidate(&procs, 900).map(|p| p.pid), Some(104));
        assert_eq!(pick_kill_candidate(&procs[..2], 900), None);
    }
}
