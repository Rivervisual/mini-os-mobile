//! Kebijakan freeze/thaw sebagai state machine murni (waktu disuntik, mudah diuji).
use crate::protocol::FocusEvent;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Action {
    Freeze,
    Thaw,
}

pub struct Policy {
    delay_ms: u64,
    blur_at: Option<u64>,
    frozen: bool,
}

impl Policy {
    pub fn new(delay_ms: u64) -> Self {
        Self { delay_ms, blur_at: None, frozen: false }
    }

    pub fn is_frozen(&self) -> bool {
        self.frozen
    }

    /// Dipanggil saat ada event fokus dari shell. `now_ms` = waktu monotonik.
    pub fn on_event(&mut self, ev: &FocusEvent, now_ms: u64) -> Option<Action> {
        match ev {
            FocusEvent::Blurred(_) => {
                self.blur_at = Some(now_ms);
                None
            }
            FocusEvent::Focused(_) => {
                self.blur_at = None;
                self.thaw()
            }
            FocusEvent::Closed(_) => {
                self.blur_at = None;
                None
            }
            FocusEvent::FreezeNow => {
                self.blur_at = None;
                if !self.frozen {
                    self.frozen = true;
                    Some(Action::Freeze)
                } else {
                    None
                }
            }
            FocusEvent::SetRamCap(_) | FocusEvent::Stop => None,
        }
    }

    /// Sisa waktu (ms) menuju jadwal freeze berikutnya, untuk timeout `poll()`.
    pub fn next_timeout_ms(&self, now_ms: u64) -> Option<u64> {
        if self.frozen {
            return None;
        }
        self.blur_at.map(|t| {
            let elapsed = now_ms.saturating_sub(t);
            self.delay_ms.saturating_sub(elapsed)
        })
    }

    /// Dipanggil periodik. Membekukan bila jeda blur sudah lewat.
    pub fn tick(&mut self, now_ms: u64) -> Option<Action> {
        match self.blur_at {
            Some(t) if !self.frozen && now_ms.saturating_sub(t) >= self.delay_ms => {
                self.frozen = true;
                self.blur_at = None;
                Some(Action::Freeze)
            }
            _ => None,
        }
    }

    /// Thaw paksa (misalnya notifikasi masuk dan butuh proses aktif).
    pub fn thaw(&mut self) -> Option<Action> {
        if self.frozen {
            self.frozen = false;
            Some(Action::Thaw)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b() -> FocusEvent { FocusEvent::Blurred("a".into()) }
    fn f() -> FocusEvent { FocusEvent::Focused("a".into()) }

    #[test]
    fn freezes_after_delay() {
        let mut p = Policy::new(1500);
        assert_eq!(p.on_event(&b(), 0), None);
        assert_eq!(p.tick(1000), None);
        assert_eq!(p.tick(1500), Some(Action::Freeze));
        assert!(p.is_frozen());
        assert_eq!(p.tick(5000), None);
    }
    #[test]
    fn focus_before_delay_cancels() {
        let mut p = Policy::new(1500);
        p.on_event(&b(), 0);
        assert_eq!(p.on_event(&f(), 1000), None);
        assert_eq!(p.tick(5000), None);
    }
    #[test]
    fn focus_thaws() {
        let mut p = Policy::new(100);
        p.on_event(&b(), 0);
        p.tick(200);
        assert_eq!(p.on_event(&f(), 300), Some(Action::Thaw));
        assert!(!p.is_frozen());
    }
}
