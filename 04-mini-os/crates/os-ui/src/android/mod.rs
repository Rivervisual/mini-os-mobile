//! Daftar APK yang terpasang di container DockDroid dan status peluncurannya.

use std::fs;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

pub mod icon_loader;

#[derive(Debug, Clone)]
pub struct AndroidApp {
    pub name: String,
    pub package: String,
    pub icon: Option<Arc<Vec<u32>>>,
}

pub struct AndroidState {
    pub running: bool,
    pub ram_cap_mb: u32,
    pub apps: Vec<AndroidApp>,
    pub active_pkg: Option<String>,
    pub pending_launch: Option<String>,
    pub pending_ram_cap: Option<u32>,
    pub pending_stop: bool,
    /// Paket Android yang ditutup dari Task View dan harus di-`am force-stop`.
    pub pending_stop_pkgs: Vec<String>,
    /// Skala resolusi render DockDroid (`50`..`100`, 100 = reset native).
    pub pending_render_scale: Option<u32>,
    pub launching_name: Option<String>,
    pub launch_elapsed: f32,
    /// Animasi fade-out / unblur halus (1.0 -> 0.0 selama 0.38s) saat frame live tiba.
    pub unblur_fade: f32,
    /// Pemindaian APK yang sedang berjalan di thread latar.
    scanning: Option<Receiver<Vec<AndroidApp>>>,
}

impl Default for AndroidState {
    fn default() -> Self {
        Self::new()
    }
}

impl AndroidState {
    pub fn new() -> Self {
        let mut s = Self {
            running: false,
            ram_cap_mb: 0,
            apps: Vec::new(),
            active_pkg: None,
            pending_launch: None,
            pending_ram_cap: None,
            pending_stop: false,
            pending_stop_pkgs: Vec::new(),
            pending_render_scale: None,
            launching_name: None,
            launch_elapsed: 0.0,
            unblur_fade: 0.0,
            scanning: None,
        };
        s.apps = scan();
        s
    }

    /// Baca ulang daftar APK di thread latar: membongkar APK butuh ratusan milidetik.
    pub fn refresh_apps(&mut self) {
        if self.scanning.is_some() {
            return;
        }
        let (tx, rx) = channel();
        if std::thread::Builder::new().spawn(move || drop(tx.send(scan()))).is_ok() {
            self.scanning = Some(rx);
        }
    }

    /// `true` bila hasil pindaian baru dipasang dan isinya berubah.
    pub fn poll_apps(&mut self) -> bool {
        let Some(found) = self.scanning.as_ref().and_then(|r| r.try_recv().ok()) else { return false };
        self.scanning = None;
        let key = |a: &AndroidApp| (a.package.clone(), a.name.clone(), a.icon.is_some());
        let changed = !found.iter().map(key).eq(self.apps.iter().map(key));
        self.apps = found;
        changed
    }
}

fn scan() -> Vec<AndroidApp> {
        let mut found: Vec<AndroidApp> = Vec::new();
        let nice_name = |pkg: &str| -> String {
            match pkg {
                "com.brave.browser" => "Brave Browser".to_string(),
                "com.android.settings" => "Android Settings".to_string(),
                "com.aurora.store" => "Aurora Store".to_string(),
                "org.fdroid.fdroid" => "F-Droid".to_string(),
                "com.google.android.gms" => "Google Play Services".to_string(),
                "com.android.vending" => "Play Store".to_string(),
                _ => {
                    let label = pkg.split('.').last().unwrap_or(pkg);
                    let mut chs = label.chars();
                    match chs.next() {
                        Some(c) => format!("{}{}", c.to_uppercase(), chs.as_str()),
                        None => pkg.to_string(),
                    }
                }
            }
        };
        let mut push_pkg = |pkg: String, apk_path: Option<std::path::PathBuf>, label: Option<String>| {
            if !pkg.contains('.') || found.iter().any(|a| a.package == pkg) {
                return;
            }
            let icon = apk_path.as_deref().and_then(|p| icon_loader::load_or_extract(&pkg, p));
            let name = label.unwrap_or_else(|| nice_name(&pkg));
            found.push(AndroidApp { name, package: pkg, icon });
        };

        // 1. Selalu scan direktori `/data/app` agar APK baru yang di-install via Aurora Store/F-Droid langsung terdeteksi.
        let data_app_dirs = [
            "/var/lib/dockdroid/data/app",
        ];
        for app_dir in data_app_dirs {
            if let Ok(entries) = fs::read_dir(app_dir) {
                for ent in entries.flatten() {
                    let p = ent.path();
                    if !p.is_dir() {
                        continue;
                    }
                    // Format 1-level: /data/app/com.pkg-hash==/base.apk
                    let direct_apk = p.join("base.apk");
                    if direct_apk.exists() {
                        let fname = ent.file_name().to_string_lossy().to_string();
                        let pkg = fname.split('-').next().unwrap_or(&fname).to_string();
                        push_pkg(pkg, Some(direct_apk), None);
                        continue;
                    }
                    // Format 2-level (Android 11-13): /data/app/~~hash==/com.pkg-hash==/base.apk
                    if let Ok(sub) = fs::read_dir(&p) {
                        for pkg_dir in sub.flatten() {
                            let fname = pkg_dir.file_name().to_string_lossy().to_string();
                            let pkg = fname.split('-').next().unwrap_or(&fname).to_string();
                            let apk_path = pkg_dir.path().join("base.apk");
                            push_pkg(pkg, Some(apk_path), None);
                        }
                    }
                }
            }
        }

        // 2. Gabungkan daftar otomatis dari Android PackageManager (`/tmp/dockdroid_apps.txt`)
        //    sehingga semua app launcher (baik `/data/app` maupun priv-app sistem seperti Play Store)
        //    muncul otomatis tanpa hardcoding.
        let list_txt = fs::read_to_string("/tmp/dockdroid_apps.txt");
        if let Ok(txt) = list_txt {
            let mut cur_name: Option<String> = None;
            let mut cur_pkg: Option<String> = None;
            let resolve_host_apk = |guest_path: &str| -> Option<std::path::PathBuf> {
                let p = guest_path.trim();
                let candidates = [
                    if let Some(rest) = p.strip_prefix("/data/") {
                        Some(format!("/var/lib/dockdroid/data/{rest}"))
                    } else {
                        None
                    },
                    if let Some(rest) = p.strip_prefix("/system/") {
                        Some(format!("/var/lib/dockdroid/overlays/gapps-overlay/{rest}"))
                    } else if p.starts_with("/product/") || p.starts_with("/system_ext/") {
                        Some(format!("/var/lib/dockdroid/overlays/gapps-overlay{p}"))
                    } else {
                        None
                    },
                ];
                candidates
                    .into_iter()
                    .flatten()
                    .map(std::path::PathBuf::from)
                    .find(|b| b.exists())
            };
            for line in txt.lines() {
                let t = line.trim();
                if let Some(n) = t.strip_prefix("Name:") {
                    if let Some(pkg) = cur_pkg.take() {
                        push_pkg(pkg, None, cur_name.take());
                    }
                    cur_name = Some(n.trim().to_string());
                } else if let Some(p) = t.strip_prefix("packageName:") {
                    if let Some(pkg) = cur_pkg.take() {
                        push_pkg(pkg, None, cur_name.take());
                    }
                    cur_pkg = Some(p.trim().to_string());
                } else if let Some(ap) = t.strip_prefix("apkPath:") {
                    if let Some(pkg) = cur_pkg.take() {
                        push_pkg(pkg, resolve_host_apk(ap), cur_name.take());
                    }
                }
            }
            if let Some(pkg) = cur_pkg.take() {
                push_pkg(pkg, None, cur_name.take());
            }
        }

        // Pastikan Brave Browser selalu ada di urutan teratas.
        if let Some(pos) = found.iter().position(|a| a.package == "com.brave.browser") {
            if pos > 0 {
                let brave = found.remove(pos);
                found.insert(0, brave);
            }
        } else {
            found.insert(
                0,
                AndroidApp {
                    name: "Brave Browser".to_string(),
                    package: "com.brave.browser".to_string(),
                    icon: None,
                },
            );
        }
        if found.len() == 1 {
            found.push(AndroidApp {
                name: "Android Settings".to_string(),
                package: "com.android.settings".to_string(),
                icon: None,
            });
        }
        found
}

impl AndroidState {
    pub fn launch_idx(&mut self, idx: usize) {
        if let Some(app) = self.apps.get(idx) {
            self.running = true;
            self.active_pkg = Some(app.package.clone());
            self.pending_launch = Some(app.package.clone());
            self.launching_name = Some(app.name.clone());
            self.launch_elapsed = 0.0;
        }
    }

    pub fn toggle(&mut self) {
        self.running = !self.running;
        if self.running {
            self.pending_stop = false;
            if self.pending_launch.is_none() {
                self.pending_launch = Some(String::new());
            }
        } else {
            self.pending_stop = true;
            self.active_pkg = None;
            self.launching_name = None;
        }
    }

    pub fn cycle_ram(&mut self) {
        self.ram_cap_mb = match self.ram_cap_mb { 0 => 1536, 1536 => 2048, _ => 0 };
        self.pending_ram_cap = Some(self.ram_cap_mb);
    }
}
