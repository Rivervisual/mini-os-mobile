//! Mesin animasi Spring Physics + WP7 Staggered Turnstile (`1x` / `0.45x` slow-mo).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedMode {
    Normal,
    SlowMo,
}

impl SpeedMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Normal => Self::SlowMo,
            Self::SlowMo => Self::Normal,
        }
    }

    pub fn multiplier(self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::SlowMo => 2.22,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "1x Normal",
            Self::SlowMo => "0.45x Slow-Mo",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring {
    pub fn snappy(initial: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness: 430.0,
            damping: 38.0,
        }
    }

    pub fn gentle(initial: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness: 340.0,
            damping: 34.0,
        }
    }

    pub fn set_immediate(&mut self, v: f32) {
        self.value = v;
        self.target = v;
        self.velocity = 0.0;
    }

    pub fn step(&mut self, dt: f32, speed: SpeedMode) -> bool {
        let diff = self.target - self.value;
        if diff.abs() < 0.002 && self.velocity.abs() < 0.004 {
            self.value = self.target;
            self.velocity = 0.0;
            return false;
        }
        let eff_dt = (dt / speed.multiplier()).min(0.032);
        let sub_dt = eff_dt * 0.5;
        for _ in 0..2 {
            let force = (self.target - self.value) * self.stiffness;
            let damp = -self.velocity * self.damping;
            self.velocity += (force + damp) * sub_dt;
            self.value += self.velocity * sub_dt;
        }
        true
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TurnstileState {
    /// Progress 0.0 (tersembunyi / miring) .. 1.0 (terbuka penuh)
    pub progress: f32,
    pub active: bool,
    pub entering: bool,
}

impl Default for TurnstileState {
    fn default() -> Self {
        Self {
            progress: 1.0,
            active: false,
            entering: true,
        }
    }
}

impl TurnstileState {
    pub fn start_enter(&mut self) {
        self.progress = 0.0;
        self.active = true;
        self.entering = true;
    }

    pub fn start_exit(&mut self) {
        self.progress = 1.0;
        self.active = true;
        self.entering = false;
    }

    /// Advance animasi turnstile. Mengembalikan `true` selama masih berjalan.
    pub fn step(&mut self, dt: f32, speed: SpeedMode) -> bool {
        if !self.active {
            return false;
        }
        let base_dur = if self.entering { 0.30 } else { 0.22 };
        let dur = base_dur * speed.multiplier();
        let delta = dt / dur.max(0.05);
        if self.entering {
            self.progress = (self.progress + delta).min(1.0);
            if self.progress >= 1.0 {
                self.active = false;
            }
        } else {
            self.progress = (self.progress - delta).max(0.0);
            if self.progress <= 0.0 {
                self.active = false;
            }
        }
        true
    }

    /// Kurva WP7 `cubic-bezier(0.1, 0.9, 0.2, 1)` approksimasi halus untuk tile ke-`idx`.
    pub fn tile_factor(&self, idx: usize) -> f32 {
        let stagger = (idx as f32 * 0.04).min(0.32);
        let t = ((self.progress - stagger) / (1.0 - stagger).max(0.2)).clamp(0.0, 1.0);
        // Fast-out exponential easing matching WP7 feel
        1.0 - (1.0 - t).powf(3.0)
    }
}

/// Gulir dengan momentum dan penanda mentok, dipakai semua daftar.
#[derive(Debug, Clone, Copy, Default)]
pub struct Scroller {
    velocity: f32,
    /// Kelebihan tarikan di tepi: negatif = atas, positif = bawah.
    pub edge: f32,
    recent: f32,
    /// Sisa sub-piksel agar ekor scroll melandai mulus dan tidak patah di bawah 1 px/frame.
    frac: f32,
}

impl Scroller {
    pub const EDGE_MAX: f32 = 120.0;
    const FRICTION: f32 = 2.4;
    const MIN_FLICK_PX_S: f32 = 120.0;
    const MAX_VEL_PX_S: f32 = 4800.0;

    /// Hentikan momentum (jari menyentuh lagi).
    pub fn stop(&mut self) {
        self.velocity = 0.0;
        self.recent = 0.0;
        self.frac = 0.0;
    }

    /// Geser mengikuti jari. `false` bila sudah mentok.
    pub fn drag(&mut self, value: &mut i32, max: i32, delta: i32, dt: f32) -> bool {
        let inst = (delta as f32 / dt.max(0.008)).clamp(-Self::MAX_VEL_PX_S, Self::MAX_VEL_PX_S);
        self.recent = self.recent * 0.35 + inst * 0.65;
        self.apply(value, max, delta)
    }

    fn apply(&mut self, value: &mut i32, max: i32, delta: i32) -> bool {
        let old = *value;
        let wanted = old + delta;
        *value = wanted.clamp(0, max.max(0));
        if max > 0 && wanted != *value {
            self.edge = (self.edge + (wanted - *value) as f32 * 0.5).clamp(-Self::EDGE_MAX, Self::EDGE_MAX);
        }
        *value != old
    }

    /// Jari dilepas. `flick` false bila jari sempat diam sebelum dilepas.
    pub fn release(&mut self, flick: bool) {
        self.velocity = if flick && self.recent.abs() >= Self::MIN_FLICK_PX_S {
            self.recent.clamp(-Self::MAX_VEL_PX_S, Self::MAX_VEL_PX_S)
        } else {
            0.0
        };
        self.recent = 0.0;
        self.frac = 0.0;
    }

    pub fn moving(&self) -> bool {
        self.velocity.abs() > 18.0
    }

    /// Majukan momentum dan redupkan penanda mentok. `true` bila perlu digambar ulang.
    pub fn step(&mut self, value: &mut i32, max: i32, dt: f32, held: bool) -> bool {
        let mut dirty = false;
        if !held && self.moving() {
            self.frac += self.velocity * dt;
            let whole = self.frac.trunc() as i32;
            self.frac -= whole as f32;
            if whole != 0 && !self.apply(value, max, whole) {
                self.velocity = 0.0;
                self.frac = 0.0;
            }
            self.velocity *= (-Self::FRICTION * dt).exp();
            dirty = true;
        }
        if !held && self.edge != 0.0 {
            self.edge *= (-12.0 * dt).exp();
            if self.edge.abs() < 1.0 {
                self.edge = 0.0;
            }
            dirty = true;
        }
        dirty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fling_stops_at_the_edge_and_glows() {
        let mut s = Scroller::default();
        let mut v = 0;
        for _ in 0..3 {
            s.drag(&mut v, 300, 40, 0.016);
        }
        s.release(true);
        assert!(s.moving());
        for _ in 0..600 {
            s.step(&mut v, 300, 0.016, false);
        }
        assert_eq!(v, 300);
        assert!(!s.moving() && s.edge == 0.0);
    }

    #[test]
    fn pause_before_release_does_not_fling() {
        let mut s = Scroller::default();
        let mut v = 0;
        s.drag(&mut v, 300, 40, 0.016);
        s.release(false);
        assert!(!s.moving());
        // Tarik melewati puncak menyalakan penanda tepi atas.
        s.drag(&mut v, 300, -200, 0.016);
        assert!(s.edge < 0.0);
    }
}
