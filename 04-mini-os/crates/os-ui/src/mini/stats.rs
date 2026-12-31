//! Pemakaian memori, prosesor, dan uptime (Memory, Task View, Settings > About).

use std::collections::BTreeMap;
use std::fs;
use std::time::Instant;

#[derive(Default, Clone)]
pub struct LiveStats {
    pub mem_total_mb: u64,
    pub mem_used_mb: u64,
    pub zram_total_mb: u64,
    pub ui_rss_kb: u64,
    pub uptime_secs: u64,
    /// FPS terakhir dari FSR pass (diperbarui di `refresh()`, bukan di dalam jalur gambar).
    pub fsr_fps: Option<u32>,
    /// MB milik app Android, sistem, Mini OS, cache, dan yang kosong. Diisi `rinci`.
    pub pemilik: [u64; 5],
    /// Beban tiap inti prosesor, persen.
    pub inti: Vec<u8>,
    /// Suhu terpanas, °C.
    pub suhu: Option<u32>,
    /// RAM tiap app Android (nama paket -> MB).
    pub app: BTreeMap<String, u64>,
    pub(super) kosong_kb: u64,
    pub(super) cache_kb: u64,
    /// (sibuk, semua) tiap inti pada pengukuran sebelumnya.
    pub(super) inti_lalu: Vec<(u64, u64)>,
}

impl LiveStats {
    pub fn refresh(&mut self, fallback_start: Instant) {
        self.fsr_fps = fs::read_to_string("/run/gpuroot/mnt/fsr_fps")
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok());
        if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
            let kb = |nama: &str| meminfo.lines().find_map(|l| parse_kb(l, nama)).unwrap_or(0);
            let total_kb = kb("MemTotal:");
            self.mem_total_mb = total_kb / 1024;
            self.mem_used_mb = total_kb.saturating_sub(kb("MemAvailable:")) / 1024;
            self.zram_total_mb = kb("SwapTotal:") / 1024;
            self.kosong_kb = kb("MemFree:");
            self.cache_kb = kb("Cached:") + kb("Buffers:") + kb("SReclaimable:");
        } else {
            self.mem_total_mb = 2048;
            self.mem_used_mb = 192;
            self.zram_total_mb = 1536;
            self.kosong_kb = (2048 - 192) * 1024;
        }

        if let Ok(statm) = fs::read_to_string("/proc/self/statm") {
            if let Some(rss_pages) = statm.split_whitespace().nth(1) {
                if let Ok(pages) = rss_pages.parse::<u64>() {
                    self.ui_rss_kb = pages * 4;
                }
            }
        } else {
            self.ui_rss_kb = 9200;
        }

        if let Ok(up) = fs::read_to_string("/proc/uptime") {
            if let Some(first) = up.split_whitespace().next() {
                if let Ok(secs) = first.parse::<f64>() {
                    self.uptime_secs = secs as u64;
                    return;
                }
            }
        }
        self.uptime_secs = fallback_start.elapsed().as_secs();
    }

    /// Ukur yang lebih mahal: RAM tiap proses, beban inti, dan suhu. Panggil `refresh` dulu.
    pub fn rinci(&mut self) {
        self.app = app_android();
        self.bagi();
        if let Ok(stat) = fs::read_to_string("/proc/stat") {
            self.beban(&stat);
        }
        self.suhu = suhu();
    }

    /// Bagi RAM menurut pemiliknya; sisanya milik sistem, jadi jumlahnya selalu seluruh RAM.
    fn bagi(&mut self) {
        let mut sisa = self.mem_total_mb;
        let mut ambil = |mb: u64| {
            let mb = mb.min(sisa);
            sisa -= mb;
            mb
        };
        let kosong = ambil(self.kosong_kb / 1024);
        let mini = ambil(self.ui_rss_kb / 1024);
        let android = ambil(self.app.values().sum());
        let cache = ambil(self.cache_kb / 1024);
        self.pemilik = [android, sisa, mini, cache, kosong];
    }

    /// Isi `/proc/stat`; bebannya selisih dari pengukuran sebelumnya.
    fn beban(&mut self, stat: &str) {
        let kini: Vec<(u64, u64)> = stat
            .lines()
            .filter(|l| l.starts_with("cpu") && !l.starts_with("cpu "))
            .map(|l| {
                let n: Vec<u64> = l.split_whitespace().skip(1).take(8).filter_map(|v| v.parse().ok()).collect();
                let semua: u64 = n.iter().sum();
                // kolom 4 dan 5: menganggur dan menunggu I/O
                (semua - n.iter().skip(3).take(2).sum::<u64>(), semua)
            })
            .collect();
        let lalu = std::mem::take(&mut self.inti_lalu);
        self.inti = kini
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let l = lalu.get(i).filter(|_| lalu.len() == kini.len()).copied().unwrap_or((0, 0));
                (k.0.saturating_sub(l.0) * 100 / k.1.saturating_sub(l.1).max(1)).min(100) as u8
            })
            .collect();
        self.inti_lalu = kini;
    }
}

/// Proses di ruang PID lain adalah isi kontainer Android. RAM yang dipakai bersama tidak dihitung dua kali.
fn app_android() -> BTreeMap<String, u64> {
    let mut kb: BTreeMap<String, u64> = BTreeMap::new();
    let Ok(sini) = fs::read_link("/proc/self/ns/pid") else { return kb };
    for p in fs::read_dir("/proc").into_iter().flatten().flatten().map(|e| e.path()) {
        if !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(|c: char| c.is_ascii_digit())) || fs::read_link(p.join("ns/pid")).map_or(true, |n| n == sini) {
            continue;
        }
        let nama = fs::read(p.join("cmdline")).unwrap_or_default();
        let nama = String::from_utf8_lossy(nama.split(|b| *b == 0).next().unwrap_or(&[])).into_owned();
        let statm = fs::read_to_string(p.join("statm")).unwrap_or_default();
        let n: Vec<u64> = statm.split_whitespace().filter_map(|v| v.parse().ok()).collect();
        if let [_, ada, bersama, ..] = n[..] {
            *kb.entry(paket(&nama).to_string()).or_default() += ada.saturating_sub(bersama) * 4;
        }
    }
    kb.into_iter().map(|(n, v)| (n, v / 1024)).collect()
}

/// "com.brave.browser:renderer0" -> "com.brave.browser".
fn paket(proses: &str) -> &str {
    proses.split(':').next().unwrap_or(proses)
}

fn suhu() -> Option<u32> {
    fs::read_dir("/sys/class/thermal")
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("thermal_zone"))
        .filter_map(|e| fs::read_to_string(e.path().join("temp")).ok()?.trim().parse::<i64>().ok())
        // sebagian sensor memakai seperseribu derajat, sebagian derajat utuh
        .map(|t| if t.abs() >= 1000 { t / 1000 } else { t })
        .filter(|t| (1..130).contains(t))
        .max()
        .map(|t| t as u32)
}

fn parse_kb(line: &str, prefix: &str) -> Option<u64> {
    if line.starts_with(prefix) {
        line.split_whitespace().nth(1)?.parse::<u64>().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn ram_dibagi_habis_dan_beban_dari_selisih() {
        let mut s = LiveStats { mem_total_mb: 2000, ui_rss_kb: 34 * 1024, kosong_kb: 400 * 1024, cache_kb: 300 * 1024, ..Default::default() };
        s.app.insert("com.brave.browser".into(), 600);
        s.bagi();
        assert_eq!(s.pemilik, [600, 666, 34, 300, 400]);
        s.app.insert("besar".into(), 9000);
        s.bagi();
        assert_eq!(s.pemilik.iter().sum::<u64>(), 2000);
        s.beban("cpu  9 9 9 9 9\ncpu0 100 0 0 100 0 0 0 0 0 0\ncpu1 0 0 0 200 0 0 0 0 0 0\nintr 5");
        s.beban("cpu  9 9 9 9 9\ncpu0 130 0 0 170 0 0 0 0 0 0\ncpu1 0 0 0 300 0 0 0 0 0 0\nintr 5");
        assert_eq!(s.inti, [30, 0]);
        assert_eq!(paket("com.brave.browser:renderer0"), "com.brave.browser");
    }
}
