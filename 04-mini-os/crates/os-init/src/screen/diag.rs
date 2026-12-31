//! Catatan freeze dan frame lambat di /run/os-diag.log.

use std::io::Write;
use std::time::{Duration, Instant};

use os_ui::mini::MiniOs;

use super::input::Input;
use crate::android::View;
use crate::wl_compositor::EmbeddedCompositor;

/// Waktu tiap bagian dalam satu frame.
pub struct Marks {
    start: Instant,
    list: Vec<(&'static str, Duration)>,
}

impl Marks {
    pub fn new(start: Instant) -> Self {
        Self { start, list: Vec::with_capacity(8) }
    }

    pub fn push(&mut self, name: &'static str) {
        self.list.push((name, self.start.elapsed()));
    }
}

/// Jeda antar frame Android vs lama memprosesnya.
pub struct Diag {
    at: Instant,
    last: Option<Instant>,
    frames: u32,
    gap: u128,
    busy: u128,
}

impl Diag {
    pub fn new() -> Self {
        Self { at: Instant::now(), last: None, frames: 0, gap: 0, busy: 0 }
    }

    pub fn record(
        &mut self,
        marks: &Marks,
        view: View,
        committed: bool,
        os: &MiniOs,
        compositor: Option<&EmbeddedCompositor>,
        input: &Input,
    ) {
        let android_fg = view != View::Shell;
        if android_fg {
            self.busy = self.busy.max(marks.start.elapsed().as_millis());
            if committed {
                self.frames += 1;
                if let Some(t) = self.last.replace(marks.start) {
                    self.gap = self.gap.max(marks.start.duration_since(t).as_millis());
                }
            }
            if self.at.elapsed() >= Duration::from_secs(5) {
                self.at = Instant::now();
                let (n, avg, worst) = input.take_lag();
                append(&format!(
                    "frames={} jeda_max={}ms proses_max={}ms sentuh={n} telat={avg:.1}ms telat_max={worst:.1}ms overlap={} {}\n",
                    self.frames,
                    self.gap,
                    self.busy,
                    os.shell_overlaps_android(),
                    compositor.map_or_else(String::new, |c| c.describe_layers()),
                ));
                (self.frames, self.gap, self.busy) = (0, 0, 0);
            }
        }

        if marks.start.elapsed() >= Duration::from_millis(60) {
            let mut prev = Duration::ZERO;
            let mut line = String::from("LAMBAT");
            for (name, at) in &marks.list {
                line += &format!(" {name}={}", at.saturating_sub(prev).as_millis());
                prev = *at;
            }
            line += &format!(" total={} android_fg={android_fg}\n", marks.start.elapsed().as_millis());
            append(&line);
        }
    }
}

/// Tiap baris diawali detik sejak boot, supaya bisa dicocokkan dengan dmesg.
fn append(line: &str) {
    let uptime = std::fs::read_to_string("/proc/uptime").unwrap_or_default();
    let at = uptime.split_whitespace().next().unwrap_or("?");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("/run/os-diag.log") {
        let _ = f.write_all(format!("[{at}] {line}").as_bytes());
    }
}
