//! Kunci PIN: hash bergaram di konfigurasi, keypad di atas lock screen, dan pengaturannya.
//!
//! PIN hanya menahan orang yang memegang HP; penyimpanan tidak terenkripsi.
//! Lupa PIN: hapus baris `lockpin=` di konfigurasi lewat debug bridge USB.

use std::time::{Duration, Instant};

use mini_ui_kit::components::PinKey;
use sha2::{Digest, Sha256};

use crate::canvas::Backbuffer;

use super::MiniOs;

/// PIN baru selalu enam angka; PIN lama yang lebih pendek tetap berlaku.
const PANJANG: usize = 6;
const TRIES: u32 = 5;
const DELAY: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PinHash {
    len: u8,
    salt: [u8; 16],
    hash: [u8; 32],
}

impl PinHash {
    pub fn new(pin: &str) -> Self {
        let salt = new_salt();
        Self { len: pin.len() as u8, salt, hash: digest(&salt, pin) }
    }

    pub fn matches(&self, pin: &str) -> bool {
        digest(&self.salt, pin) == self.hash
    }

    pub fn encode(&self) -> String {
        format!("{}${}${}", self.len, hex(&self.salt), hex(&self.hash))
    }

    pub fn decode(s: &str) -> Option<Self> {
        let mut parts = s.split('$');
        let len = parts.next()?.parse().ok()?;
        let salt = unhex(parts.next()?)?;
        let hash = unhex(parts.next()?)?;
        Some(Self { len, salt, hash })
    }
}

fn digest(salt: &[u8], pin: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    // Diulang agar menebak dari salinan konfigurasi tidak seketika.
    for _ in 0..4096 {
        let mut h = Sha256::new();
        h.update(out);
        h.update(salt);
        h.update(pin.as_bytes());
        out.copy_from_slice(&h.finalize());
    }
    out
}

fn new_salt() -> [u8; 16] {
    let mut salt = [0u8; 16];
    let read = std::fs::File::open("/dev/urandom").and_then(|mut f| std::io::Read::read_exact(&mut f, &mut salt));
    if read.is_err() {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        salt = nanos.to_le_bytes();
    }
    salt
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|v| format!("{v:02x}")).collect()
}

fn unhex<const N: usize>(s: &str) -> Option<[u8; N]> {
    let mut out = [0u8; N];
    if s.len() != N * 2 || !s.is_ascii() {
        return None;
    }
    for (i, v) in out.iter_mut().enumerate() {
        *v = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PinMode {
    Unlock,
    /// PIN lama diminta sebelum diganti.
    VerifyChange,
    VerifyRemove,
    New,
    Repeat,
}

pub(super) struct PinPad {
    pub mode: PinMode,
    entry: String,
    first: String,
    error: Option<&'static str>,
}

impl PinPad {
    pub fn new(mode: PinMode) -> Self {
        Self { mode, entry: String::new(), first: String::new(), error: None }
    }
}

impl MiniOs {
    pub(super) fn open_pin(&mut self, mode: PinMode) {
        self.close_keyboard();
        self.pin = Some(PinPad::new(mode));
        self.dirty = true;
    }

    fn wait_left(&self) -> u64 {
        self.pin_retry_at.map_or(0, |at| at.saturating_duration_since(Instant::now()).as_millis().div_ceil(1000) as u64)
    }

    pub(super) fn pin_key(&mut self, key: PinKey) {
        let waiting = self.wait_left() > 0;
        let Some(pad) = self.pin.as_mut() else { return };
        let set = matches!(pad.mode, PinMode::New | PinMode::Repeat);
        match key {
            PinKey::Cancel => self.pin = None,
            PinKey::Delete => {
                pad.entry.pop();
            }
            PinKey::Digit(_) if waiting && !set => {}
            PinKey::Digit(d) => {
                if pad.entry.len() < PANJANG {
                    pad.error = None;
                    pad.entry.push(char::from(b'0' + d));
                }
                let full = self.prefs.lock_pin.is_some_and(|p| pad.entry.len() == p.len as usize);
                if set && pad.entry.len() == PANJANG {
                    self.pin_baru();
                } else if !set && full {
                    self.verify_pin();
                }
            }
            PinKey::Next => {}
        }
    }

    /// Enam angka sudah masuk saat membuat PIN: minta sekali lagi, lalu cocokkan.
    fn pin_baru(&mut self) {
        let Some(pad) = self.pin.as_mut() else { return };
        if pad.mode == PinMode::New {
            pad.first = std::mem::take(&mut pad.entry);
            pad.mode = PinMode::Repeat;
        } else if pad.entry == pad.first {
            let hash = PinHash::new(&pad.entry);
            let ganti = self.prefs.lock_pin.replace(hash).is_some();
            self.pin = None;
            self.show_toast(if ganti { "PIN changed" } else { "PIN saved" });
        } else {
            *pad = PinPad::new(PinMode::New);
            pad.error = Some("Those did not match, start again");
        }
    }

    fn verify_pin(&mut self) {
        let (Some(pad), Some(hash)) = (self.pin.as_mut(), self.prefs.lock_pin) else { return };
        let entry = std::mem::take(&mut pad.entry);
        if !hash.matches(&entry) {
            self.pin_fails += 1;
            pad.error = Some("Wrong PIN");
            if self.pin_fails >= TRIES {
                self.pin_retry_at = Some(Instant::now() + DELAY);
            }
            return;
        }
        let mode = pad.mode;
        self.pin_fails = 0;
        self.pin_retry_at = None;
        self.pin = None;
        match mode {
            PinMode::Unlock => self.lift_curtain(),
            PinMode::VerifyChange => self.open_pin(PinMode::New),
            PinMode::VerifyRemove => {
                self.prefs.lock_pin = None;
                self.show_toast("PIN removed");
            }
            PinMode::New | PinMode::Repeat => {}
        }
    }

    /// Isi layar keypad, `None` bila keypad tertutup.
    pub(super) fn pin_tampilan(&self) -> Option<Tampilan> {
        let wait = self.wait_left();
        let pad = self.pin.as_ref()?;
        let baru = matches!(pad.mode, PinMode::New | PinMode::Repeat);
        let judul = match pad.mode {
            PinMode::Unlock => "Enter PIN",
            PinMode::VerifyChange | PinMode::VerifyRemove => "Enter current PIN",
            PinMode::New => "New PIN",
            PinMode::Repeat => "Type it once more",
        };
        let panjang = self.prefs.lock_pin.filter(|_| !baru).map_or(PANJANG, |p| p.len as usize);
        let pesan = match pad.error {
            _ if wait > 0 && !baru => format!("Too many tries, wait {wait} s"),
            Some("Wrong PIN") => format!("Wrong PIN, {} tries left", TRIES.saturating_sub(self.pin_fails)),
            Some(e) => e.to_string(),
            None => format!("{} digits", ["Four", "Five", "Six"][panjang.clamp(4, 6) - 4]),
        };
        Some(Tampilan { judul, pesan, terisi: pad.entry.len(), kotak: panjang, baru, bisa_kembali: pad.mode != PinMode::Unlock })
    }

    /// Keypad menutupi seluruh layar, termasuk lock screen; status bar tetap di atasnya.
    pub(super) fn render_pin(&mut self, bb: &mut Backbuffer) {
        if self.pin.is_some() {
            self.gambar_layar("pin", bb);
            self.status_bar(bb);
        }
    }
}

pub(super) struct Tampilan {
    pub judul: &'static str,
    pub pesan: String,
    pub terisi: usize,
    pub kotak: usize,
    /// Sedang membuat PIN baru.
    pub baru: bool,
    pub bisa_kembali: bool,
}

#[cfg(test)]
mod tests {
    use super::PinHash;

    #[test]
    fn hash_round_trips_and_rejects_wrong_pin() {
        let h = PinHash::new("2580");
        let back = PinHash::decode(&h.encode()).expect("bisa dibaca lagi");
        assert!(back.matches("2580") && !back.matches("2581"));
        assert!(!h.encode().contains("2580"));
        assert!(PinHash::decode("4$zz$00").is_none());
    }
}
