//! Jam dinding saat boot, sebelum ada jaringan.
//!
//! RTC di banyak HP Qualcomm terus berjalan saat HP mati, tetapi tidak bisa ditulis, jadi
//! angkanya mulai dari 1970. Yang disimpan adalah pasangan (jam asli, angka RTC) dari NTP
//! terakhir; selisih RTC sejak itu termasuk lama HP mati.

use std::fs;
use std::io::Write;
use std::os::raw::{c_int, c_long};
use std::time::{SystemTime, UNIX_EPOCH};

const RTC: &str = "/sys/class/rtc/rtc0/since_epoch";
const DIR: &str = "/var/lib/os-hal";
const STORE: &str = "/var/lib/os-hal/clock";

/// Jam asli dan angka RTC pada saat yang sama, dalam detik.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Anchor {
    wall: i64,
    rtc: i64,
}

impl Anchor {
    fn parse(s: &str) -> Option<Self> {
        let mut n = s.split_whitespace().map(|v| v.parse().ok());
        Some(Self { wall: n.next()??, rtc: n.next()?? })
    }

    /// Jam yang harus dipasang; `None` bila jam sekarang sudah masuk akal. Tidak pernah mundur.
    fn restore(self, now: i64, rtc: Option<i64>) -> Option<i64> {
        if now >= self.wall {
            return None;
        }
        // RTC lebih kecil dari catatan berarti pernah kehilangan daya: pakai jam terakhir saja.
        let passed = rtc.map_or(0, |r| (r - self.rtc).max(0));
        Some(self.wall + passed)
    }
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn rtc() -> Option<i64> {
    fs::read_to_string(RTC).ok()?.trim().parse().ok()
}

fn set(wall: i64) -> bool {
    extern "C" {
        fn clock_settime(clock: c_int, time: *const [c_long; 2]) -> c_int;
    }
    const CLOCK_REALTIME: c_int = 0;
    unsafe { clock_settime(CLOCK_REALTIME, &[wall as c_long, 0]) == 0 }
}

/// Pasang jam dari catatan terakhir. Dipanggil sesudah rootfs siap dan sebelum Android menyala.
pub fn restore() {
    let Some(anchor) = fs::read_to_string(STORE).ok().and_then(|s| Anchor::parse(&s)) else {
        println!("[jam] Belum ada catatan; menunggu NTP.");
        return;
    };
    if let Some(wall) = anchor.restore(now(), rtc()) {
        println!("[jam] Dipasang dari RTC: {wall} (berhasil={})", set(wall));
    }
}

/// Catat jam yang baru dibenarkan NTP.
pub fn remember() {
    let Some(rtc) = rtc() else { return };
    let save = || -> std::io::Result<()> {
        fs::create_dir_all(DIR)?;
        let tmp = format!("{STORE}.baru");
        let mut f = fs::File::create(&tmp)?;
        writeln!(f, "{} {rtc}", now())?;
        f.sync_all()?;
        fs::rename(&tmp, STORE)
    };
    if let Err(e) = save() {
        println!("[jam] Gagal mencatat: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVED: Anchor = Anchor { wall: 1_800_000_000, rtc: 100_000 };

    #[test]
    fn time_spent_powered_off_is_counted() {
        assert_eq!(SAVED.restore(107_200, Some(107_200)), Some(1_800_007_200));
    }

    #[test]
    fn a_reset_or_missing_rtc_falls_back_to_the_last_known_time() {
        assert_eq!(SAVED.restore(5, Some(5)), Some(SAVED.wall));
        assert_eq!(SAVED.restore(5, None), Some(SAVED.wall));
    }

    #[test]
    fn a_plausible_clock_is_left_alone() {
        // HP dengan RTC yang bisa ditulis: angkanya sudah jam asli.
        let now = SAVED.wall + 60;
        assert_eq!(SAVED.restore(now, Some(now)), None);
    }

    #[test]
    fn a_damaged_record_is_ignored() {
        assert_eq!(Anchor::parse("1800000000 100000\n"), Some(SAVED));
        for bad in ["", "1800000000", "x 1"] {
            assert_eq!(Anchor::parse(bad), None);
        }
    }
}
