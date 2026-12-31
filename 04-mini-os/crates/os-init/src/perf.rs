//! Performa CPU, GPU, ZRAM, I/O penyimpanan, dan memory lock (`mlockall`).
//! Jalur GPU dan penyimpanan dibaca dari profil perangkat.

use std::io;
use std::os::raw::c_int;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use os_hal::device::Device;
use os_hal::perf as hal_perf;

static BASE_TURBO: AtomicBool = AtomicBool::new(false);
static BOOST_GEN: AtomicU64 = AtomicU64::new(0);
static BOOST_ACTIVE: AtomicBool = AtomicBool::new(false);
static FG_BOOST: AtomicBool = AtomicBool::new(false);

fn device() -> &'static Device {
    Device::get()
}

const MCL_CURRENT: c_int = 1;

extern "C" {
    fn mlockall(flags: c_int) -> c_int;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerfProfile {
    Balanced,
    Turbo100,
}

/// Mengunci memory UI/OS (`os-init`) di RAM fisik agar tidak pernah terkena swap/ZRAM.
pub fn lock_ui_memory() {
    // Hanya kunci halaman yang sudah terpetakan saat boot (MCL_CURRENT), bukan MCL_FUTURE
    // yang bisa mengunci buffer besar/mremap sementara hingga 1,6 GB dan memicu OOM panic.
    let rc = unsafe { mlockall(MCL_CURRENT) };
    if rc == 0 {
        println!("[perf] UI memory locked in RAM (MCL_CURRENT aktif -> 0 swap stutter kode UI).");
    } else {
        println!("[perf] mlockall dilewati: {}", io::Error::last_os_error());
    }
}

/// Tuning ZRAM (`page-cluster=0`) dan I/O eMMC/MicroSD (`read_ahead_kb=1024`).
pub fn tune_zram_and_io() {
    hal_perf::tune_zram_and_io(device());
    println!("[perf] Tuning ZRAM (page-cluster=0) & eMMC/SD (read_ahead=1024KB) aktif.");
}

/// Menerapkan profil performa CPU, GPU, dan `sched_boost`.
pub fn apply_profile(profile: PerfProfile) {
    BASE_TURBO.store(profile == PerfProfile::Turbo100, Ordering::SeqCst);
    apply_profile_raw(profile);
}

/// Akhiri Turbo masa boot. App Android yang sudah di depan tetap mendapat boost.
pub fn finish_boot() {
    if !BASE_TURBO.load(Ordering::SeqCst) {
        return;
    }
    apply_profile(PerfProfile::Balanced);
    if FG_BOOST.load(Ordering::SeqCst) {
        tune_cpu_cluster(true);
        gpu_clock(true);
        hal_perf::set_sched_boost(true);
    }
}

/// Aktifkan/matikan lock performa penuh CPU+GPU saat app Android foreground (0 thrashing saat scroll!).
pub fn set_foreground_boost(active: bool) {
    if FG_BOOST.swap(active, Ordering::SeqCst) == active || BASE_TURBO.load(Ordering::SeqCst) {
        return;
    }
    thread::spawn(move || {
        if active {
            tune_cpu_cluster(true);
            gpu_clock(true);
            hal_perf::set_sched_boost(true);
            println!("[perf] Foreground boost ON");
        } else {
            hal_perf::set_sched_boost(false);
            gpu_clock(false);
            tune_cpu_cluster(false);
            println!("[perf] Foreground boost OFF (Balanced)");
        }
    });
}

/// Boost CPU+GPU sementara (non-blocking, zero governor thrashing saat scroll kontinyu!).
/// - Jika sudah boosted atau FG_BOOST aktif: tidak akan pernah menurunkan clock CPU/GPU!
pub fn boost_temporarily(duration_ms: u64) {
    if BASE_TURBO.load(Ordering::SeqCst) || FG_BOOST.load(Ordering::SeqCst) {
        return;
    }
    let gen = BOOST_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    if BOOST_ACTIVE.swap(true, Ordering::SeqCst) {
        return;
    }
    thread::spawn(move || {
        tune_cpu_cluster(true);
        gpu_clock(true);
        hal_perf::set_sched_boost(true);
        let mut last_gen = gen;
        loop {
            thread::sleep(Duration::from_millis(duration_ms));
            let cur_gen = BOOST_GEN.load(Ordering::SeqCst);
            if cur_gen == last_gen {
                break;
            }
            last_gen = cur_gen;
        }
        if !BASE_TURBO.load(Ordering::SeqCst) && !FG_BOOST.load(Ordering::SeqCst) {
            hal_perf::set_sched_boost(false);
            gpu_clock(false);
            tune_cpu_cluster(false);
        }
        BOOST_ACTIVE.store(false, Ordering::SeqCst);
    });
}

fn apply_profile_raw(profile: PerfProfile) {
    match profile {
        PerfProfile::Balanced => {
            println!("[perf] Mengaktifkan profil Balanced (harian)...");
            tune_cpu_cluster(false);
            tune_gpu(false);
            hal_perf::set_sched_boost(false);
            hal_perf::set_swappiness(60);
        }
        PerfProfile::Turbo100 => {
            println!("[perf] Mengaktifkan profil TURBO 100% (CPU + GPU + HMP Boost)...");
            tune_cpu_cluster(true);
            tune_gpu(true);
            hal_perf::set_sched_boost(true);
            hal_perf::set_swappiness(10);
        }
    }
}

fn tune_cpu_cluster(turbo: bool) {
    let tuned_cores = hal_perf::tune_cpu_cluster(turbo);
    if tuned_cores > 0 {
        println!(
            "[perf] CPUfreq diterapkan pada {} core ({}).",
            tuned_cores,
            if turbo { "performance" } else { "balanced" }
        );
    }
}

/// Governor dan level daya minimum GPU.
fn gpu_clock(max: bool) {
    hal_perf::gpu_clock(device(), max);
}

/// Seperti `gpu_clock`, ditambah memaksa clock, bus, dan rail tetap hidup.
fn tune_gpu(turbo: bool) {
    if hal_perf::tune_gpu(device(), turbo) {
        println!("[perf] GPU: {}", if turbo { "dikunci ke clock maksimal" } else { "mode dinamis" });
    }
}
