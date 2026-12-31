//! Interface audio universal (ALSA / PipeWire `wpctl`).

use std::fs;
use std::process::Command;

use crate::probe::parse_asound_cards;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioState {
    pub cards: Vec<String>,
    pub playback_nodes: Vec<String>,
    pub capture_nodes: Vec<String>,
}

impl AudioState {
    pub fn has_speaker(&self) -> bool {
        !self.playback_nodes.is_empty()
    }

    pub fn has_mic(&self) -> bool {
        !self.capture_nodes.is_empty()
    }
}

/// Pindai kartu suara dan PCM playback/capture standar Linux.
pub fn probe_audio() -> AudioState {
    let cards = fs::read_to_string("/proc/asound/cards")
        .map(|s| parse_asound_cards(&s))
        .unwrap_or_default();

    let mut playback_nodes = Vec::new();
    let mut capture_nodes = Vec::new();
    if let Ok(rd) = fs::read_dir("/dev/snd") {
        let mut names: Vec<String> = rd
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        names.sort();
        for name in names {
            if !name.starts_with("pcm") {
                continue;
            }
            if name.ends_with('p') {
                playback_nodes.push(format!("/dev/snd/{name}"));
            } else if name.ends_with('c') {
                capture_nodes.push(format!("/dev/snd/{name}"));
            }
        }
    }

    AudioState {
        cards,
        playback_nodes,
        capture_nodes,
    }
}

/// Atur volume output (0–100%) melalui PipeWire (`wpctl`) atau ALSA (`amixer`).
pub fn set_volume_pct(pct: u8) -> Result<&'static str, String> {
    let v = pct.min(100);
    if cmd_exists("wpctl") {
        let vol = format!("{:.2}", v as f32 / 100.0);
        let ok = Command::new("wpctl")
            .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &vol])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Ok("wpctl");
        }
    }
    if cmd_exists("amixer") {
        let vol = format!("{v}%");
        let ok = Command::new("amixer")
            .args(["-q", "sset", "Master", &vol])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Ok("amixer");
        }
    }
    Err("tidak ada backend volume (wpctl/amixer)".into())
}

/// Toggle mute output melalui PipeWire (`wpctl`) atau ALSA (`amixer`).
pub fn set_mute(muted: bool) -> Result<&'static str, String> {
    if cmd_exists("wpctl") {
        let flag = if muted { "1" } else { "0" };
        let ok = Command::new("wpctl")
            .args(["set-mute", "@DEFAULT_AUDIO_SINK@", flag])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Ok("wpctl");
        }
    }
    if cmd_exists("amixer") {
        let flag = if muted { "mute" } else { "unmute" };
        let ok = Command::new("amixer")
            .args(["-q", "sset", "Master", flag])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Ok("amixer");
        }
    }
    Err("tidak ada backend mute (wpctl/amixer)".into())
}

/// Deteksi apakah headphone jack 3.5mm sedang tercolok (`switch/h2w` atau `extcon`).
pub fn headphone_jack_connected() -> Option<bool> {
    if let Ok(state) = fs::read_to_string("/sys/class/switch/h2w/state") {
        if let Ok(v) = state.trim().parse::<u32>() {
            return Some(v > 0);
        }
    }
    let rd = fs::read_dir("/sys/class/extcon").ok()?;
    for ent in rd.flatten() {
        if let Ok(state) = fs::read_to_string(ent.path().join("state")) {
            for line in state.lines() {
                if let Some(v) = line.trim().strip_prefix("HEADPHONE=") {
                    return Some(v == "1");
                }
            }
        }
    }
    None
}

fn cmd_exists(bin: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|d| d.join(bin).is_file())
}
