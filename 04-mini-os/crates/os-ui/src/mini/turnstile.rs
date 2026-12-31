//! Turnstile WP7, disalin dari `move()` dan `grip()` di mockup Kadar (`kadar.src.html`, tabel `MO`).
//! Sudut dan opacity selalu memakai kurva yang sama. Semua waktu dalam milidetik pada kecepatan 1x.

use mini_ui_kit::components::HitRect;

use super::state::{MiniAction, MiniAppId};

/// `perspective(1015px)` pada kanvas 2x.
pub const PERSPECTIVE: f32 = 1015.0 * mini_view::SKALA;
/// `transform-origin` horizontal: tile `-12%`, layar `-10%`.
pub const TILE_ORIGIN: f32 = -0.12;
pub const APP_ORIGIN: f32 = -0.10;

/// `tileOut`: tile terjauh menunggu 140, tile yang diketuk paling akhir.
const TILE_OUT: f32 = 260.0;
pub const TILE_SPREAD: f32 = 140.0;
pub const TILE_HIT: f32 = 160.0;
/// `appIn`: jeda sebelum app muncul setelah tile diketuk.
const APP_IN: f32 = 280.0;
const LAUNCH_APP_AT: f32 = 230.0;
const APP_OUT: f32 = 210.0;
/// `page`: layar lama keluar 150, layar baru menyusul setelah 60.
const PAGE_OUT: f32 = 150.0;
const PAGE_WAIT: f32 = 60.0;
const TILE_IN: f32 = 300.0;
const TILE_STEP: f32 = 18.0;
/// `settle`: sisa gerak setelah jari lepas.
const SETTLE: f32 = 220.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnKind {
    /// Tile (indeks) diketuk: semua tile berputar keluar, lalu app berayun masuk.
    Launch(usize),
    /// App dibuka bukan dari tile: layar lama berputar keluar, app menyusul.
    Open,
    /// App ditutup: app berayun keluar, tile sudah mulai masuk di belakangnya.
    Close,
    TilesIn,
}

/// Gerak yang waktunya dipegang jari; dilepas sebelum jauh = batal.
#[derive(Debug, Clone, Copy)]
pub struct Jari {
    /// Seberapa jauh, 0..1.
    pub n: f32,
    /// Laju per milidetik.
    v: f32,
    kapan: std::time::Instant,
    /// Setelah lepas: (dari, ke, milidetik berjalan).
    lepas: Option<(f32, f32, f32)>,
}

pub struct Turn {
    pub kind: TurnKind,
    pub app: MiniAppId,
    pub t: f32,
    pub ready: bool,
    pub jari: Option<Jari>,
    /// Hitbox & posisi tile dari lapisan yang digambar, agar ketukan tetap dikenali selama animasi.
    pub home_hits: Vec<HitRect<MiniAction>>,
    pub app_hits: Vec<HitRect<MiniAction>>,
    pub tiles: Vec<(usize, i32, i32, i32, i32)>,
}

impl Turn {
    pub fn new(kind: TurnKind, app: MiniAppId) -> Self {
        Self { kind, app, t: 0.0, ready: false, jari: None, home_hits: Vec::new(), app_hits: Vec::new(), tiles: Vec::new() }
    }

    pub fn dari_jari(app: MiniAppId) -> Self {
        let jari = Jari { n: 0.0, v: 0.0, kapan: std::time::Instant::now(), lepas: None };
        Self { jari: Some(jari), ..Self::new(TurnKind::Close, app) }
    }

    pub fn total(&self, tile_count: usize) -> f32 {
        let tiles_in = tile_count.saturating_sub(1) as f32 * TILE_STEP + TILE_IN;
        match self.kind {
            TurnKind::Launch(_) => LAUNCH_APP_AT + APP_IN,
            TurnKind::Open => PAGE_WAIT + APP_IN,
            TurnKind::Close => (PAGE_WAIT + tiles_in).max(APP_OUT),
            TurnKind::TilesIn => tiles_in,
        }
    }

    /// Masih dipegang: waktu tidak berjalan sendiri.
    pub fn dipegang(&self) -> bool {
        self.jari.is_some_and(|j| j.lepas.is_none())
    }

    /// Jari berpindah ke `n` (0..1).
    pub fn ikut(&mut self, n: f32, tile_count: usize) {
        let total = self.total(tile_count);
        let Some(j) = self.jari.as_mut().filter(|j| j.lepas.is_none()) else { return };
        let n = n.clamp(0.0, 1.0);
        let ms = (j.kapan.elapsed().as_secs_f32() * 1000.0).max(8.0);
        (j.v, j.n, j.kapan) = ((n - j.n) / ms, n, std::time::Instant::now());
        self.t = n * (total - 1.0);
    }

    /// Jari lepas: `true` = diteruskan sampai selesai, `false` = kembali ke awal.
    pub fn lepaskan(&mut self) -> bool {
        let Some(j) = self.jari.as_mut() else { return false };
        let v = if j.kapan.elapsed().as_millis() > 80 { 0.0 } else { j.v };
        let jadi = v > 0.0015 && j.n > 0.08 || j.n > 0.3 && v > -0.0015;
        j.lepas = Some((j.n, f32::from(u8::from(jadi)), 0.0));
        jadi
    }

    /// Maju `ms`; `false` bila sudah selesai.
    pub fn maju(&mut self, ms: f32, tile_count: usize) -> bool {
        let total = self.total(tile_count);
        let Some(j) = self.jari.as_mut() else {
            self.t += ms;
            return self.t < total;
        };
        let Some((dari, ke, jalan)) = j.lepas.as_mut() else { return true };
        *jalan += ms;
        let k = (*jalan / (SETTLE * (*ke - *dari).abs() + 40.0)).min(1.0);
        j.n = *dari + (*ke - *dari) * (1.0 - (1.0 - k).powi(3));
        self.t = j.n * (total - 1.0);
        k < 1.0
    }

    /// Bagian gerak yang sudah lewat; lurus selama mengikuti jari.
    fn e(&self, mulai: f32, lama: f32) -> f32 {
        let x = ((self.t - mulai) / lama).clamp(0.0, 1.0);
        if self.jari.is_some() {
            x
        } else {
            wp7(x)
        }
    }

    /// (sudut, opacity) app; `None` bila belum/tidak tampil.
    pub fn app_pose(&self) -> Option<(f32, f32)> {
        let masuk = |jeda: f32| {
            let e = self.e(jeda, APP_IN);
            (self.t >= jeda).then_some((72.0 * (1.0 - e), e))
        };
        match self.kind {
            TurnKind::Open => masuk(PAGE_WAIT),
            TurnKind::Launch(_) => masuk(LAUNCH_APP_AT),
            TurnKind::Close if self.t < APP_OUT => {
                let e = self.e(0.0, APP_OUT);
                Some((78.0 * e, 1.0 - e))
            }
            _ => None,
        }
    }

    /// (sudut, opacity) layar lama yang ditinggalkan `Open`.
    pub fn lama_pose(&self) -> (f32, f32) {
        let e = self.e(0.0, PAGE_OUT);
        (-88.0 * e, 1.0 - e)
    }

    /// (sudut, opacity) tile ke-`order`. `delay` hanya dipakai saat tile berputar keluar.
    pub fn tile_pose(&self, order: usize, delay: f32) -> (f32, f32) {
        let masuk = |jeda: f32| {
            let e = self.e(jeda + order as f32 * TILE_STEP, TILE_IN);
            (-78.0 * (1.0 - e), e)
        };
        match self.kind {
            TurnKind::Launch(_) => {
                let e = self.e(delay, TILE_OUT);
                (-88.0 * e, 1.0 - e)
            }
            TurnKind::Close => masuk(PAGE_WAIT),
            TurnKind::TilesIn => masuk(0.0),
            TurnKind::Open => (0.0, 1.0),
        }
    }
}

/// CSS `cubic-bezier(x1, y1, x2, y2)`.
fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let at = |a: f32, b: f32, s: f32| 3.0 * a * s * (1.0 - s) * (1.0 - s) + 3.0 * b * s * s * (1.0 - s) + s * s * s;
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..18 {
        let mid = (lo + hi) * 0.5;
        if at(x1, x2, mid) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(y1, y2, (lo + hi) * 0.5)
}

/// `--ease-wp7`
pub fn wp7(x: f32) -> f32 {
    bezier(0.1, 0.9, 0.2, 1.0, x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waktu_sama_dengan_mockup() {
        assert!((wp7(0.3) - 0.889).abs() < 0.01, "{}", wp7(0.3));
        let mut t = Turn::new(TurnKind::Launch(0), MiniAppId::Clock);
        assert_eq!(t.total(16), 510.0);
        t.t = 200.0;
        assert!(t.app_pose().is_none());
        assert!(t.tile_pose(0, 0.0).0 < -80.0);
        assert_eq!(t.tile_pose(0, 210.0), (-0.0, 1.0));
        t.t = 230.0;
        assert_eq!(t.app_pose(), Some((72.0, 0.0)));
        // tile tidak pernah muncul lagi di belakang app
        t.t = 420.0;
        assert_eq!(t.tile_pose(0, TILE_HIT).1, 0.0);

        t = Turn::new(TurnKind::Open, MiniAppId::Clock);
        assert_eq!(t.total(16), 340.0);
        t.t = 150.0;
        assert_eq!(t.lama_pose(), (-88.0, 0.0));

        t = Turn::new(TurnKind::Close, MiniAppId::Clock);
        assert_eq!(t.total(16), 60.0 + 15.0 * 18.0 + 300.0);
        t.t = 0.0;
        assert_eq!((t.app_pose(), t.tile_pose(0, 0.0)), (Some((0.0, 1.0)), (-78.0, 0.0)));
        // tile pertama sudah masuk selagi app masih keluar
        t.t = 150.0;
        assert!(t.app_pose().is_some() && t.tile_pose(0, 0.0).1 > 0.8);
    }

    #[test]
    fn jari_memegang_waktu_lalu_batal_atau_jadi() {
        let mut t = Turn::dari_jari(MiniAppId::Clock);
        t.ikut(0.5, 10);
        assert!((t.t - 0.5 * (t.total(10) - 1.0)).abs() < 0.01);
        assert!(t.maju(500.0, 10) && t.dipegang(), "diam selama dipegang");
        assert!(t.lepaskan());
        while t.maju(16.0, 10) {}
        assert_eq!(t.jari.unwrap().n, 1.0);

        let mut t = Turn::dari_jari(MiniAppId::Clock);
        std::thread::sleep(std::time::Duration::from_millis(100));
        t.ikut(0.1, 10);
        assert!(!t.lepaskan(), "tarikan pelan dan pendek dibatalkan");
        while t.maju(16.0, 10) {}
        assert_eq!(t.t, 0.0);
    }
}
