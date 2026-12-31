//! Kontrol sysfs performa CPU, GPU, VM/ZRAM, dan read-ahead penyimpanan.
//! Dipisahkan dari state thread boost di `os-init/src/perf.rs` agar 1 pintu di `os-hal`.

use std::fs;
use std::path::Path;

use crate::device::Device;

/// Tulis nilai pertama yang diterima kernel pada node sysfs/procfs.
pub fn write_first_supported(path: &str, candidates: &[&str]) -> bool {
    for &val in candidates {
        if fs::write(path, val).is_ok() {
            return true;
        }
    }
    false
}

/// Tuning parameter VM/ZRAM dan read-ahead blok penyimpanan sesuai `device.storage`.
pub fn tune_zram_and_io(device: &Device) {
    let _ = fs::write("/proc/sys/vm/page-cluster", "0");
    let _ = fs::write("/proc/sys/vm/vfs_cache_pressure", "50");
    let _ = fs::write("/proc/sys/vm/dirty_background_ratio", "5");
    let _ = fs::write("/proc/sys/vm/dirty_ratio", "15");
    let _ = fs::write("/sys/block/zram0/queue/read_ahead_kb", "0");

    for blk in &device.storage {
        let q = format!("/sys/block/{}/queue", blk);
        if Path::new(&q).exists() {
            let _ = fs::write(format!("{}/read_ahead_kb", q), "1024");
            let _ = write_first_supported(
                &format!("{}/scheduler", q),
                &["none", "noop", "deadline", "mq-deadline"],
            );
        }
    }
}

/// Set `sched_boost` kernel (bila didukung).
pub fn set_sched_boost(enabled: bool) {
    let _ = fs::write("/proc/sys/kernel/sched_boost", if enabled { "1" } else { "0" });
}

/// Set `vm.swappiness`.
pub fn set_swappiness(val: u8) {
    let _ = fs::write("/proc/sys/vm/swappiness", val.to_string());
}

/// Atur governor dan batas frekuensi seluruh core CPU (`performance` vs seimbang).
/// Mengembalikan jumlah core yang berhasil diatur.
pub fn tune_cpu_cluster(turbo: bool) -> u32 {
    let mut tuned_cores = 0u32;
    for cpu in 0.. {
        let base = format!("/sys/devices/system/cpu/cpu{}", cpu);
        if !Path::new(&base).exists() {
            break;
        }
        if turbo {
            let _ = fs::write(format!("{}/online", base), "1");
        }
        let cpufreq = format!("{}/cpufreq", base);
        if !Path::new(&cpufreq).exists() {
            continue;
        }
        if turbo {
            if write_first_supported(&format!("{}/scaling_governor", cpufreq), &["performance"]) {
                tuned_cores += 1;
            }
            if let Ok(max_freq) = fs::read_to_string(format!("{}/cpuinfo_max_freq", cpufreq)) {
                let _ = fs::write(format!("{}/scaling_min_freq", cpufreq), max_freq.trim());
            }
        } else {
            if write_first_supported(
                &format!("{}/scaling_governor", cpufreq),
                &["schedutil", "interactive", "ondemand"],
            ) {
                tuned_cores += 1;
            }
            if let Ok(min_freq) = fs::read_to_string(format!("{}/cpuinfo_min_freq", cpufreq)) {
                let _ = fs::write(format!("{}/scaling_min_freq", cpufreq), min_freq.trim());
            }
        }
    }
    tuned_cores
}

/// Turunkan seluruh core CPU ke governor `powersave` (mode offline charging).
pub fn set_cpu_powersave() {
    for cpu in 0.. {
        let base = format!("/sys/devices/system/cpu/cpu{}", cpu);
        if !Path::new(&base).exists() {
            break;
        }
        let cpufreq = format!("{}/cpufreq", base);
        if !Path::new(&cpufreq).exists() {
            continue;
        }
        let _ = fs::write(format!("{}/scaling_governor", cpufreq), "powersave");
        if let Ok(min_f) = fs::read_to_string(format!("{}/cpuinfo_min_freq", cpufreq)) {
            let _ = fs::write(format!("{}/scaling_min_freq", cpufreq), min_f.trim());
        }
    }
    set_sched_boost(false);
}

/// Atur batas bawah clock GPU berdasarkan `device.gpu_sysfs`.
/// KGSL cukup lewat `min_pwrlevel` (0 = clock tertinggi). Governornya sengaja tidak disentuh:
/// kernel 4.19 menerima `performance` tetapi menolak (EINVAL) kembali ke governor dinamis.
pub fn gpu_clock(device: &Device, max: bool) {
    let dir = &device.gpu_sysfs;
    if dir.is_empty() || !Path::new(dir).exists() {
        return;
    }
    let floor = format!("{dir}/min_pwrlevel");
    if Path::new(&floor).exists() {
        let lowest = fs::read_to_string(format!("{dir}/num_pwrlevels"))
            .ok()
            .and_then(|n| n.trim().parse::<u32>().ok())
            .map_or(4, |n| n.saturating_sub(1));
        let _ = fs::write(&floor, if max { "0".into() } else { lowest.to_string() });
        return;
    }
    let idle: Vec<&str> = device.gpu_governors.iter().map(String::as_str).collect();
    let wanted: &[&str] = if max { &["performance"] } else { &idle };
    if !write_first_supported(&format!("{dir}/devfreq/governor"), wanted) {
        println!("[perf] GPU menolak governor {wanted:?}.");
    }
}

/// Seperti `gpu_clock`, ditambah mengunci clock, bus, dan rail GPU.
/// Mengembalikan `true` bila `gpu_sysfs` ada dan diterapkan.
pub fn tune_gpu(device: &Device, turbo: bool) -> bool {
    let dir = &device.gpu_sysfs;
    if dir.is_empty() || !Path::new(dir).exists() {
        return false;
    }
    gpu_clock(device, turbo);
    for knob in ["force_clk_on", "force_bus_on", "force_rail_on"] {
        let _ = fs::write(format!("{dir}/{knob}"), if turbo { "1" } else { "0" });
    }
    true
}
