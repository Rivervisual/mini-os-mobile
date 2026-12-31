//! Full Multi-Directional Gesture Navigation Controller untuk MINI OS.
//! Diimplementasikan persis mengikuti blueprint HTML (`windows_mobile_fluent_2_tiles_full_os_edition.html`):
//!
//! 1. Single Bottom Pill Bar:
//!    - Drag feedback: `tx = clamp(dx * 0.30, -24, 24)`, `ty = clamp(dy * 0.28, -16, 10)`
//!    - Tap / Swipe Up (`dy < -24`): Home (`HUD: "Home · Hold for Tasks"`)
//!    - Hold `340ms` (`|dx| < 34 && dy <= 14`): Task View (`HUD: "Task View"`)
//!    - Swipe Left (`|dx| > |dy| && dx < -28`): Quick Settings (`HUD: "Quick Settings"`)
//!    - Swipe Right (`|dx| > |dy| && dx > 28`): Search / Command Sheet (`HUD: "Search"`)
//!    - Swipe Down (`dy > 16`): One-Hand Reach (`HUD: "One-Hand Reach"` / `"Exit Reach"`)
//! 2. Left & Right Edge-Swipe Back (`34px` tepi layar, elastic pill, `ready` saat `pull > 54`)
//! 3. Lock Screen Swipe Up (`dy < -75`)
//! 4. Home Pager Horizontal Swipe (`|dx| > 60 && |dx| > |dy| * 1.4`)
//! 5. Start Screen Pull-Down at top (`dy > 75`) → Search
//! 6. Live Tile Long-Press (`520ms`) → Edit Mode

use std::time::Instant;

use mini_ui_kit::MiniIcon;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillGesture {
    Home,
    Tasks,
    QuickSettings,
    Search,
    Reach,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeSide {
    Left,
    Right,
}

/// Aturan usapan Kembali dari tepi: satu-satunya, untuk layar shell dan app Android.
impl EdgeSide {
    /// Tepi tempat jari turun; `None` bila di tengah layar.
    pub fn at(x: i32, w: i32) -> Option<Self> {
        if x <= GestureController::EDGE_ZONE_W {
            Some(Self::Left)
        } else if x >= w - GestureController::EDGE_ZONE_W {
            Some(Self::Right)
        } else {
            None
        }
    }

    /// Jarak tarikan ke arah dalam layar.
    pub fn pull(self, dx: i32) -> i32 {
        match self {
            Self::Left => dx.max(0),
            Self::Right => (-dx).max(0),
        }
    }

    /// Tarikan cukup jauh untuk Kembali bila jari dilepas.
    pub fn ready(self, dx: i32) -> bool {
        self.pull(dx) > GestureController::EDGE_BACK_PULL
    }

    /// Arah usapan: `Some(true)` = Kembali, `Some(false)` = milik app, `None` = belum jelas.
    pub fn is_back(self, dx: i32, dy: i32) -> Option<bool> {
        if dx.abs().max(dy.abs()) < GestureController::EDGE_DECIDE_PX {
            return None;
        }
        Some(self.pull(dx) > dy.abs())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PillAxis {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveDrag {
    None,
    LockSwipe,
    StatusPull,
    BottomPill,
    EdgeBack(EdgeSide),
    HomePager,
    StartScroll,
    AppScroll,
    TilePress(usize),
    QsSlider(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GestureCommand {
    None,
    Unlock,
    GoHome,
    OpenTaskSwitcher,
    ToggleQuickSettings,
    OpenSearch,
    ToggleReach,
    NavBack,
    ShowApps(bool),
    /// Tahan lama pada tile ini.
    EnterEditMode(usize),
    /// Usap tegak pada tumpukan tile: 1 = berikutnya, -1 = sebelumnya.
    Tumpuk(usize, i32),
}

#[derive(Debug, Clone)]
pub struct GestureController {
    pub drag: ActiveDrag,
    pub sx: i32,
    pub sy: i32,
    pub dx: i32,
    pub dy: i32,
    pub last_y: i32,
    pub moved: bool,
    pub down_at: Option<Instant>,
    pub held: bool,

    // Bottom Pill Visuals
    pub pill_dragging: bool,
    pub pill_tx: i32,
    pub pill_ty: i32,
    pub active_pill: Option<PillGesture>,
    pill_axis: Option<PillAxis>,
    pub hud: Option<(MiniIcon, &'static str)>,
    /// Di-set `true` sesaat ketika threshold gestur tercapai (mis. edge ready / hold Task View).
    haptic_pulse: bool,

    /// Layar sudah berputar mengikuti jari: tanpa HUD, tanpa tahan.
    pub ikut: bool,

    // Edge-Swipe Back Visuals
    pub edge_side: Option<EdgeSide>,
    pub edge_y: i32,
    pub edge_pull: i32,
    pub edge_ready: bool,

    // Lock screen drag offset
    pub lock_dy: i32,

    /// Tinggi zona pill di dasar layar.
    pub bar_zone: i32,

    // Tile tilt feedback (index, tilt_x, tilt_y)
    pub tile_tilt: Option<(usize, f32, f32)>,
    /// Tile yang ditekan adalah tumpukan: usapan tegak memutarnya, bukan menggulir Start.
    pub tile_stack: bool,
}

impl Default for GestureController {
    fn default() -> Self {
        Self {
            drag: ActiveDrag::None,
            sx: 0,
            sy: 0,
            dx: 0,
            dy: 0,
            last_y: 0,
            moved: false,
            down_at: None,
            held: false,
            pill_dragging: false,
            pill_tx: 0,
            pill_ty: 0,
            active_pill: None,
            pill_axis: None,
            hud: None,
            haptic_pulse: false,
            ikut: false,
            edge_side: None,
            edge_y: 400,
            edge_pull: 0,
            edge_ready: false,
            lock_dy: 0,
            bar_zone: Self::BOTTOM_BAR_ZONE_H,
            tile_tilt: None,
            tile_stack: false,
        }
    }
}

impl GestureController {
    pub const BOTTOM_BAR_ZONE_H: i32 = 58;
    pub const EDGE_ZONE_W: i32 = 34;
    pub const EDGE_BACK_PULL: i32 = 54;
    /// Gerak minimal sebelum arah usapan tepi diputuskan.
    pub const EDGE_DECIDE_PX: i32 = 16;
    pub const STATUS_BAR_H: i32 = 54;
    pub const HOLD_TASKS_MS: u128 = 340;
    pub const HOLD_EDIT_MS: u128 = 520;
    const PILL_AXIS_LOCK_PX: i32 = 18;

    /// Ambil dan reset sinyal haptic pendek bila gestur baru melewati threshold.
    pub fn take_haptic(&mut self) -> bool {
        let p = self.haptic_pulse;
        self.haptic_pulse = false;
        p
    }

    /// Batalkan gestur aktif secara rapi (mis. saat `PointerEvent::Cancel` atau kehilangan fokus).
    pub fn cancel(&mut self) {
        self.drag = ActiveDrag::None;
        self.down_at = None;
        self.pill_dragging = false;
        self.pill_tx = 0;
        self.pill_ty = 0;
        self.active_pill = None;
        self.pill_axis = None;
        self.hud = None;
        self.held = false;
        self.edge_side = None;
        self.edge_pull = 0;
        self.edge_ready = false;
        self.lock_dy = 0;
        self.tile_tilt = None;
        self.haptic_pulse = false;
    }

    pub fn begin(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        locked: bool,
        in_app: bool,
        overlay_open: bool,
        tile_hit: Option<(usize, i32, i32, i32, i32)>,
    ) {
        self.sx = x;
        self.sy = y;
        self.dx = 0;
        self.dy = 0;
        self.last_y = y;
        self.moved = false;
        self.held = false;
        self.ikut = false;
        self.down_at = Some(Instant::now());
        self.hud = None;
        self.active_pill = None;
        self.pill_axis = None;
        self.tile_tilt = None;
        self.haptic_pulse = false;

        if locked {
            self.drag = ActiveDrag::LockSwipe;
            self.lock_dy = 0;
            return;
        }

        // 0. Tarik status bar ke bawah -> Quick Settings
        if y <= Self::STATUS_BAR_H {
            self.drag = ActiveDrag::StatusPull;
            return;
        }

        // 1. Single Bottom Navigation Pill Bar
        if y >= h - self.bar_zone {
            self.drag = ActiveDrag::BottomPill;
            self.pill_dragging = true;
            return;
        }

        // 2. Left & Right Edge-Swipe Back Zones
        if y > Self::STATUS_BAR_H && y < h - Self::BOTTOM_BAR_ZONE_H {
            if let Some(side) = EdgeSide::at(x, w) {
                self.drag = ActiveDrag::EdgeBack(side);
                self.edge_side = Some(side);
                self.edge_y = y.clamp(120, h - 120);
                self.edge_pull = 0;
                self.edge_ready = false;
                return;
            }
        }

        if overlay_open {
            self.drag = ActiveDrag::None;
            return;
        }

        if in_app {
            self.drag = ActiveDrag::AppScroll;
            return;
        }

        if let Some((idx, tx, ty, tw, th)) = tile_hit {
            let rx = ((y - ty) as f32 / th.max(1) as f32 - 0.5) * -14.0;
            let ry = ((x - tx) as f32 / tw.max(1) as f32 - 0.5) * 14.0;
            self.tile_tilt = Some((idx, rx, ry));
            self.drag = ActiveDrag::TilePress(idx);
            return;
        }

        self.drag = ActiveDrag::HomePager;
    }

    pub fn update(&mut self, x: i32, y: i32, reach_active: bool) -> Option<i32> {
        self.dx = x - self.sx;
        self.dy = y - self.sy;
        let step_dy = y - self.last_y;
        self.last_y = y;
        if self.dx.abs() > 10 || self.dy.abs() > 10 {
            self.moved = true;
        }

        if self.ikut {
            return None;
        }
        match self.drag {
            ActiveDrag::LockSwipe => {
                self.lock_dy = self.dy.min(0);
                None
            }
            ActiveDrag::BottomPill => {
                // Skala feedback 2x untuk koordinat 720x1280
                self.pill_tx = ((self.dx as f32) * 0.30).clamp(-36.0, 36.0) as i32;
                self.pill_ty = ((self.dy as f32) * 0.28).clamp(-24.0, 14.0) as i32;

                // Kunci sumbu sekali melewati deadzone awal agar tidak loncat-loncat.
                if self.pill_axis.is_none()
                    && (self.dx.abs() >= Self::PILL_AXIS_LOCK_PX
                        || self.dy.abs() >= Self::PILL_AXIS_LOCK_PX)
                {
                    self.pill_axis = Some(if self.dx.abs() > self.dy.abs() {
                        PillAxis::Horizontal
                    } else {
                        PillAxis::Vertical
                    });
                }

                match self.pill_axis {
                    Some(PillAxis::Horizontal) if self.dx.abs() > 42 => {
                        self.held = false;
                        if self.dx < -42 {
                            self.active_pill = Some(PillGesture::QuickSettings);
                            self.hud = Some((MiniIcon::Sliders, "Quick Settings"));
                        } else {
                            self.active_pill = Some(PillGesture::Search);
                            self.hud = Some((MiniIcon::Search, "Search"));
                        }
                    }
                    Some(PillAxis::Vertical) if self.dy > 24 => {
                        self.held = false;
                        self.active_pill = Some(PillGesture::Reach);
                        self.hud = Some((
                            MiniIcon::Down,
                            if reach_active { "Exit Reach" } else { "One-Hand Reach" },
                        ));
                    }
                    Some(PillAxis::Vertical) if self.dy < -36 => {
                        if !self.held {
                            self.active_pill = Some(PillGesture::Home);
                            self.hud = Some((MiniIcon::Layers, "Task View"));
                        }
                    }
                    _ if !self.held => {
                        self.active_pill = None;
                        self.hud = None;
                    }
                    _ => {}
                }
                None
            }
            ActiveDrag::EdgeBack(side) => {
                self.edge_pull = side.pull(self.dx).min(96);
                let ready = side.ready(self.dx);
                if ready && !self.edge_ready {
                    self.haptic_pulse = true;
                }
                self.edge_ready = ready;
                None
            }
            ActiveDrag::TilePress(_) => {
                if self.moved {
                    self.tile_tilt = None;
                    if (self.dx.abs() as f32) > (self.dy.abs() as f32) * 1.2 && self.dx.abs() > 16 {
                        self.drag = ActiveDrag::HomePager;
                    } else if self.dy.abs() > 14 && self.dy.abs() > self.dx.abs() && !self.tile_stack {
                        self.drag = ActiveDrag::StartScroll;
                        return Some(-step_dy);
                    }
                }
                None
            }
            ActiveDrag::StartScroll | ActiveDrag::AppScroll => Some(-step_dy),
            ActiveDrag::HomePager => {
                if self.dy.abs() > 22 && self.dy.abs() > self.dx.abs() {
                    self.drag = ActiveDrag::StartScroll;
                    return Some(-step_dy);
                }
                None
            }
            _ => None,
        }
    }

    /// Evaluasi hold timer saat pointer masih ditekan.
    pub fn tick_hold(&mut self) -> GestureCommand {
        let Some(t0) = self.down_at else {
            return GestureCommand::None;
        };
        let ms = t0.elapsed().as_millis();
        match self.drag {
            ActiveDrag::BottomPill if !self.held && !self.ikut && ms >= Self::HOLD_TASKS_MS => {
                if self.dx.abs() < 42 && self.dy <= 22 {
                    self.held = true;
                    self.haptic_pulse = true;
                    self.active_pill = Some(PillGesture::Tasks);
                    self.hud = Some((MiniIcon::Layers, "Task View"));
                }
                GestureCommand::None
            }
            ActiveDrag::TilePress(idx) if !self.moved && ms >= Self::HOLD_EDIT_MS => {
                self.tile_tilt = None;
                self.drag = ActiveDrag::None;
                self.down_at = None;
                GestureCommand::EnterEditMode(idx)
            }
            _ => GestureCommand::None,
        }
    }

    pub fn finish(&mut self, in_apps: bool, start_scroll_y: i32) -> GestureCommand {
        let prev = self.drag;
        let dx = self.dx;
        let dy = self.dy;
        let active_pill = self.active_pill;
        let edge_ready = self.edge_ready;
        let lock_dy = self.lock_dy;
        let elapsed_ms = self.down_at.map(|t| t.elapsed().as_millis()).unwrap_or(0);
        // Velocity (px/ms) hanya dipakai untuk flick nyata (>= 16ms) agar tidak false-trigger.
        let vx = if elapsed_ms >= 16 { dx as f32 / elapsed_ms as f32 } else { 0.0 };
        let vy = if elapsed_ms >= 16 { dy as f32 / elapsed_ms as f32 } else { 0.0 };

        self.cancel();

        match prev {
            ActiveDrag::TilePress(i) if self.tile_stack && dy.abs() > 48 && dy.abs() > dx.abs() => GestureCommand::Tumpuk(i, -dy.signum()),
            ActiveDrag::LockSwipe if lock_dy < -110 || (lock_dy < -48 && vy < -0.55) => GestureCommand::Unlock,
            ActiveDrag::StatusPull if dy > 60 || (dy > 32 && vy > 0.45) => GestureCommand::ToggleQuickSettings,
            ActiveDrag::BottomPill => match active_pill {
                Some(PillGesture::Tasks) => GestureCommand::OpenTaskSwitcher,
                Some(PillGesture::QuickSettings) => GestureCommand::ToggleQuickSettings,
                Some(PillGesture::Search) => GestureCommand::OpenSearch,
                Some(PillGesture::Reach) => GestureCommand::ToggleReach,
                Some(PillGesture::Home) => GestureCommand::GoHome,
                None if dx.abs() < 18 && dy.abs() < 18 => GestureCommand::GoHome,
                None => GestureCommand::None,
            },
            ActiveDrag::EdgeBack(_) if edge_ready => GestureCommand::NavBack,
            ActiveDrag::HomePager
                if (dx.abs() > 86 || (dx.abs() > 42 && vx.abs() > 0.50))
                    && dx.abs() as f32 > dy.abs() as f32 * 1.4 =>
            {
                if !in_apps && dx < 0 {
                    GestureCommand::ShowApps(true)
                } else if in_apps && dx > 0 {
                    GestureCommand::ShowApps(false)
                } else {
                    GestureCommand::None
                }
            }
            ActiveDrag::StartScroll if start_scroll_y == 0 && dy > 110 => GestureCommand::OpenSearch,
            _ => GestureCommand::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pill_gestures_match_html_directions() {
        let mut g = GestureController::default();

        // Swipe left -> Quick Settings
        g.begin(360, 1260, 720, 1280, false, false, false, None);
        g.update(280, 1260, false);
        assert_eq!(g.finish(false, 0), GestureCommand::ToggleQuickSettings);

        // Swipe right -> Search
        g.begin(360, 1260, 720, 1280, false, false, false, None);
        g.update(440, 1260, false);
        assert_eq!(g.finish(false, 0), GestureCommand::OpenSearch);

        // Swipe down -> Reach
        g.begin(360, 1250, 720, 1280, false, false, false, None);
        g.update(360, 1285, false);
        assert_eq!(g.finish(false, 0), GestureCommand::ToggleReach);

        // Tap -> Home
        g.begin(360, 1260, 720, 1280, false, false, false, None);
        assert_eq!(g.finish(false, 0), GestureCommand::GoHome);
    }

    #[test]
    fn status_pull_and_swipe_up_hold() {
        let mut g = GestureController::default();
        g.begin(360, 20, 720, 1280, false, true, false, None);
        g.update(360, 200, false);
        assert_eq!(g.finish(false, 0), GestureCommand::ToggleQuickSettings);

        g.begin(360, 1260, 720, 1280, false, true, false, None);
        g.update(360, 1100, false);
        g.down_at = Instant::now().checked_sub(std::time::Duration::from_millis(400));
        g.tick_hold();
        assert_eq!(g.finish(false, 0), GestureCommand::OpenTaskSwitcher);
    }

    #[test]
    fn edge_swipe_back_left_and_right() {
        let mut g = GestureController::default();

        // Left edge pull > 54 -> NavBack
        g.begin(10, 600, 720, 1280, false, true, false, None);
        g.update(80, 600, false);
        assert!(g.edge_ready);
        assert_eq!(g.finish(false, 0), GestureCommand::NavBack);

        // Right edge short pull -> None
        g.begin(710, 600, 720, 1280, false, true, false, None);
        g.update(685, 600, false);
        assert!(!g.edge_ready);
        assert_eq!(g.finish(false, 0), GestureCommand::None);
    }

    #[test]
    fn lock_swipe_and_home_pager_swipe() {
        let mut g = GestureController::default();
        g.begin(360, 900, 720, 1280, true, false, false, None);
        g.update(360, 720, false);
        assert_eq!(g.finish(false, 0), GestureCommand::Unlock);

        g.begin(500, 500, 720, 1280, false, false, false, None);
        g.update(340, 505, false);
        assert_eq!(g.finish(false, 0), GestureCommand::ShowApps(true));
    }
}
