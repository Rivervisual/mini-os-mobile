use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub system_img: PathBuf,
    pub vendor_img: PathBuf,
    pub data_dir: PathBuf,
    /// Berisi socket `ctl`, `notif.sock`, dan wayland; di-bind ke /run/host di guest.
    pub run_dir: PathBuf,
    pub root: PathBuf,
    /// Jeda dari blur sampai freeze (ms).
    pub freeze_delay_ms: u64,
    /// Mode uji/dev: pakai direktori ini sebagai root guest (tanpa loop image).
    pub rootfs: Option<PathBuf>,
    /// Program init di dalam guest.
    pub init: String,
    /// File properti opsional (di-bind ke prop vendor pada mode image).
    pub prop_file: Option<PathBuf>,
    /// Socket Wayland host (di-bind ke /run/xdg/wayland-0 pada mode image).
    pub wayland_sock: Option<PathBuf>,
    /// Socket PulseAudio host (di-bind ke /run/xdg/pulse/native pada mode image).
    pub pulse_sock: Option<PathBuf>,
    /// Masking direktori bloatware/non-essensial di system.img dengan tmpfs kosong (read-only).
    pub strip_lite: bool,
    /// Siapkan jaringan container (`dock0` <-> `eth0`) via netlink Rust.
    pub net: bool,
    /// Batas RAM cgroup container (MB). 0 = tanpa batas.
    pub ram_cap_mb: u32,
    /// Daftar CPU core untuk `cpuset.cpus` (mis. "4-7"), opsional.
    pub cpus: Option<String>,
    /// Nama driver EGL dari profil perangkat (mis. "adreno", "mali"), opsional.
    pub gpu_egl: Option<String>,
    /// Daftar node `/dev` GPU tambahan dari profil perangkat (dipisah spasi/koma), opsional.
    pub gpu_nodes: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            system_img: "/var/lib/dockdroid/images/system.img".into(),
            vendor_img: "/var/lib/dockdroid/images/vendor.img".into(),
            data_dir: "/var/lib/dockdroid/data".into(),
            run_dir: "/run/dockdroid".into(),
            root: "/var/lib/dockdroid/root".into(),
            freeze_delay_ms: 1500,
            rootfs: None,
            init: "/init".into(),
            prop_file: Some("/var/lib/dockdroid/dockdroid.prop".into()),
            wayland_sock: None,
            pulse_sock: None,
            strip_lite: false,
            net: false,
            ram_cap_mb: 0,
            cpus: None,
            gpu_egl: None,
            gpu_nodes: Vec::new(),
        }
    }
}

impl Config {
    /// Parser argumen manual (tanpa clap, agar binary kecil).
    pub fn from_args(mut a: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut c = Config::default();
        while let Some(k) = a.next() {
            if k == "--strip-lite" {
                c.strip_lite = true;
                continue;
            }
            if k == "--net" {
                c.net = true;
                continue;
            }
            let v = a.next().ok_or(format!("nilai hilang untuk {k}"))?;
            match k.as_str() {
                "--system" => c.system_img = v.into(),
                "--vendor" => c.vendor_img = v.into(),
                "--data" => c.data_dir = v.into(),
                "--run" => c.run_dir = v.into(),
                "--root" => c.root = v.into(),
                "--rootfs" => c.rootfs = Some(v.into()),
                "--init" => c.init = v,
                "--prop" => c.prop_file = Some(v.into()),
                "--wayland-sock" => c.wayland_sock = Some(v.into()),
                "--pulse-sock" => c.pulse_sock = Some(v.into()),
                "--freeze-delay-ms" => {
                    c.freeze_delay_ms = v.parse().map_err(|_| format!("angka tidak valid: {v}"))?
                }
                "--ram-cap-mb" => {
                    c.ram_cap_mb = v.parse().map_err(|_| format!("angka tidak valid: {v}"))?
                }
                "--cpus" => c.cpus = Some(v),
                "--gpu-egl" => {
                    let egl = v.trim();
                    if !egl.is_empty() {
                        c.gpu_egl = Some(egl.to_string());
                    }
                }
                "--gpu-nodes" => {
                    for tok in v.split(|ch: char| ch.is_whitespace() || ch == ',') {
                        let node = tok.trim().trim_start_matches("/dev/");
                        if !node.is_empty() && !node.contains("..") && !c.gpu_nodes.iter().any(|x| x == node) {
                            c.gpu_nodes.push(node.to_string());
                        }
                    }
                }
                _ => return Err(format!("argumen tidak dikenal: {k}")),
            }
        }
        Ok(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(s: &str) -> impl Iterator<Item = String> + '_ {
        s.split_whitespace().map(String::from)
    }
    #[test]
    fn parses_args() {
        let c = Config::from_args(args("--system /a.img --freeze-delay-ms 2000")).unwrap();
        assert_eq!(c.system_img.to_str(), Some("/a.img"));
        assert_eq!(c.freeze_delay_ms, 2000);
        assert!(c.rootfs.is_none());
    }
    #[test]
    fn parses_rootfs_mode() {
        let c = Config::from_args(args("--rootfs /r --init /guest")).unwrap();
        assert_eq!(c.rootfs.unwrap().to_str(), Some("/r"));
        assert_eq!(c.init, "/guest");
    }
    #[test]
    fn rejects_unknown() {
        assert!(Config::from_args(args("--zzz 1")).is_err());
        assert!(Config::from_args(args("--system")).is_err());
    }
    #[test]
    fn parses_gpu_options() {
        let c = Config::from_args(args("--gpu-egl mali --gpu-nodes /dev/mali0,dma_heap/system,../bad,mali0")).unwrap();
        assert_eq!(c.gpu_egl.as_deref(), Some("mali"));
        assert_eq!(c.gpu_nodes, vec!["mali0", "dma_heap/system"]);
    }
}
