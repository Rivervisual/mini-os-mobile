//! Pembagian sentuhan: keyboard, slider, Task View, sheet, lalu gesture navigasi.

use std::time::{Duration, Instant};

use crate::PointerEvent;

use mini_ui_kit::components::Caret;
use super::anim::Rect;
use super::gestures::{ActiveDrag, EdgeSide, GestureController};
use super::keyboard::{self, Key};
use super::state::{Field, MiniAction, MiniAppId};
use super::turnstile::{Turn, TurnKind};
use super::{MiniOs, Owner, SliderKind, NAV_H};
use mini_view::SKALA;

/// Catatan ketukan terakhir saat layar mati (untuk double-tap to wake).
#[derive(Default)]
struct WakeTap(Option<(Instant, i32, i32)>);

const WAKE_DOUBLE_MS: u128 = 400;
const WAKE_DOUBLE_PX: i32 = 80;

impl MiniOs {
    pub fn handle_event(&mut self, ev: PointerEvent) {
        match ev {
            PointerEvent::Hover { .. } => {}
            PointerEvent::Down { x, y } => self.on_down(x, y),
            PointerEvent::Move { x, y } => self.on_move(x, y),
            PointerEvent::Up { x, y } => self.on_up(x, y),
        }
    }

    fn on_down(&mut self, x: i32, y: i32) {
        self.dirty = true;
        self.last_input = Instant::now();
        if self.screen_off {
            let now = Instant::now();
            let last = self.simpanan::<WakeTap>().0;
            let hit = last.is_some_and(|(t, lx, ly)| {
                now.duration_since(t).as_millis() <= WAKE_DOUBLE_MS
                    && (x - lx).abs() <= WAKE_DOUBLE_PX
                    && (y - ly).abs() <= WAKE_DOUBLE_PX
            });
            if hit {
                self.simpanan::<WakeTap>().0 = None;
                self.wake();
            } else {
                self.simpanan::<WakeTap>().0 = Some((now, x, y));
            }
            return;
        }
        // Sentuhan baru menyelesaikan animasi yang tersisa.
        self.transition = None;
        self.slide = None;
        self.turn = None;
        self.scroller.stop();
        self.last_move = Instant::now();
        self.press = Some((x, y));
        self.pressed_at = Instant::now();
        self.scroll_at_down = self.scroll_state().0;
        self.content.pull = 0;
        // Di atas app Android, runner hanya meneruskan sentuhan mulai 16px di atas area navigasi,
        // jadi seluruh sisa layar di bawahnya harus dihitung sebagai pill (tidak boleh ada zona mati).
        self.gestures.bar_zone = if self.is_android_app_foreground() {
            NAV_H + 16
        } else {
            GestureController::BOTTOM_BAR_ZONE_H
        };
        let pill = y >= self.height - self.gestures.bar_zone;

        if self.vol_flyout_until.is_some() && self.atas.last().is_some_and(|h| h.contains(x, y)) {
            self.owner = Owner::Suara { y, awal: self.prefs.volume };
            return;
        }
        let card = self.notes.rects.iter().find(|(_, a)| x >= a.0 && x < a.0 + a.2 && y >= a.1 && y < a.1 + a.3);
        if let Some(&(id, _)) = card {
            self.owner = Owner::Note { id, x, y };
            self.notes.drag = Some((id, 0, 0));
            return;
        }
        if let Some(h) = self.atas.iter().rev().find(|h| h.contains(x, y)) {
            self.owner = Owner::Atas(h.action);
            return;
        }

        self.content.row_press = None;
        if !self.locked {
            if self.content.viewer.is_some() && !pill && self.modal.is_none() {
                self.owner = Owner::Viewer { x, y, last: (x, y) };
                return;
            }
            let row = self.content.rows.iter().find(|(_, a)| x >= a.0 && x < a.0 + a.2 && y >= a.1 && y < a.1 + a.3);
            if let Some(&(idx, _)) = row.filter(|_| self.modal.is_none() && !pill) {
                self.content.row_press = Some((idx, x, y));
            }
            if self.text_down(x, y) {
                return;
            }
            if self.kb_field.is_some() && y >= keyboard::top(self.height) && !pill {
                self.owner = Owner::Keyboard;
                let saran = self.tombol_saran(&self.tebakan()).into_iter().find(|k| x >= k.x && x < k.x + k.w && y < k.y + k.h + 6);
                if let Some(k) = saran {
                    self.kb_pressed = Some(k.key);
                } else if let Some(k) = self.kb.key_at(self.width, self.height, x, y).filter(|k| k.key == Key::Space) {
                    // spasi baru diketik saat jari lepas; ditarik berarti memindah kursor
                    self.kb_pressed = Some(k.key);
                    self.kb_spasi = Some((self.caret.pos, false));
                } else if let Some(k) = self.kb.key_at(self.width, self.height, x, y) {
                    self.kb_pressed = Some(k.key);
                    self.kb_repeat = (k.key == Key::Backspace).then(|| Instant::now() + Duration::from_millis(420));
                    self.press_key(k.key);
                }
                return;
            }
            if let Some(&(kind, sx, _, sw)) = self.sliders.iter().find(|&&(_, sx, sy, sw)| {
                x >= sx - 20 && x <= sx + sw + 20 && y >= sy - 8 && y <= sy + 52
            }) {
                let kind = match (kind, self.prefs.quiet) {
                    (SliderKind::QuietFrom, Some((from, to))) => {
                        let at = |h: u8| sx + sw * i32::from(h) / 24;
                        if (x - at(to)).abs() < (x - at(from)).abs() { SliderKind::QuietTo } else { kind }
                    }
                    _ => kind,
                };
                self.owner = Owner::Slider(kind, sx, sw);
                self.set_slider(kind, sx, sw, x, false);
                return;
            }
            if !pill {
                if self.tasks_open && (200..self.height - 184).contains(&y) {
                    self.owner = Owner::TaskView { x, y, scroll: self.task_scroll.value };
                    self.gestures.moved = false;
                    return;
                }
            }
        }

        if (!self.locked || self.kadar_di_atas_kunci()) && self.kadar_turun(x, y) {
            self.owner = Owner::Kadar;
            return;
        }

        self.owner = Owner::Gesture;
        let overlay = self.tasks_open || self.jump_open || self.modal.is_some() || self.tertutup();
        let tile_hit = if !self.in_apps && self.active_app.is_none() && !self.edit_mode && !overlay && !self.locked {
            self.tile_rects.iter().copied().find(|&(_, rx, ry, rw, rh)| x >= rx && x < rx + rw && y >= ry && y < ry + rh)
        } else {
            None
        };
        self.gestures.begin(
            x, y, self.width, self.height, self.locked,
            self.active_app.is_some(), overlay, tile_hit,
        );
        self.gestures.tile_stack = tile_hit.is_some_and(|t| self.tile_bertumpuk(t.0));
    }

    fn on_move(&mut self, x: i32, y: i32) {
        if self.owner == Owner::None {
            return;
        }
        self.dirty = true;
        match self.owner {
            Owner::Kadar => self.kadar_geser(x, y),
            Owner::Atas(_) => {}
            Owner::Suara { y: sy, awal } => self.tarik_volume(awal, y - sy, false),
            Owner::None | Owner::Keyboard => {
                if let (Some((awal, geser)), Some((px, _))) = (self.kb_spasi, self.press) {
                    let dx = x - px;
                    if geser || dx.abs() > 12 {
                        let n = self.kb_field.map_or(0, |f| self.field_text(f).chars().count());
                        self.caret.move_to((awal as i32 + (dx as f32 / 12.0).round() as i32).clamp(0, n as i32) as usize);
                        self.kb_spasi = Some((awal, true));
                    }
                    return;
                }
                // Geser jari keluar dari tombol membatalkan pengulangan.
                if self.press.is_some_and(|(px, py)| (x - px).abs() + (y - py).abs() > 60) {
                    self.kb_repeat = None;
                }
            }
            Owner::Slider(kind, sx, sw) => self.set_slider(kind, sx, sw, x, false),
            Owner::Note { id, x: sx, y: sy } => self.notes.drag = Some((id, x - sx, y - sy)),
            Owner::Text { x: sx, y: sy, long } => self.text_drag(sx, sy, long, x, y),
            Owner::Viewer { x: sx, y: sy, last } => {
                self.viewer_drag(x - last.0, y - last.1);
                self.owner = Owner::Viewer { x: sx, y: sy, last: (x, y) };
            }
            Owner::RowSwipe { x: sx } => {
                if let Some(s) = self.content.swipe.as_mut() {
                    s.1 = x - sx;
                }
            }
            Owner::RowDrag => self.reorder_to(y),
            Owner::TaskView { x: sx, y: sy, scroll } => self.drag_tasks(x - sx, y - sy, sy, scroll, sx),
            Owner::Gesture => self.gesture_move(x, y),
        }
    }

    fn gesture_move(&mut self, x: i32, y: i32) {
        if !matches!(self.gestures.drag, ActiveDrag::EdgeBack(_) | ActiveDrag::BottomPill) && self.row_move(x, y) {
            return;
        }
        // Tarik ke bawah di puncak daftar: muat ulang.
        if let Some((_, py)) = self.press {
            let pulling = self.can_pull()
                && self.scroll_at_down == 0
                && self.modal.is_none()
                && !matches!(self.gestures.drag, ActiveDrag::StatusPull | ActiveDrag::BottomPill | ActiveDrag::EdgeBack(_));
            self.content.pull = if pulling { (y - py).max(0) } else { 0 };
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last_move).as_secs_f32().max(0.008);
        self.last_move = now;
        // Daftar di belakang modal tidak boleh ikut tergulir.
        let delta = self.gestures.update(x, y, self.reach).filter(|_| self.modal.is_none() && !self.tertutup());
        if let Some(delta) = delta {
            let (mut value, max) = self.scroll_state();
            self.scroller.drag(&mut value, max, delta, dt);
            self.set_scroll(value);
        }
        self.ikuti_jari();
        match self.gestures.drag {
            // Halaman Start/All Apps mengikuti jari
            ActiveDrag::HomePager if self.gestures.dx.abs() > self.gestures.dy.abs() && self.gestures.dx.abs() > 16 => {
                let base = if self.in_apps { 1.0 } else { 0.0 };
                let eff_dx = self.gestures.dx - self.gestures.dx.signum() * 16;
                let v = base - eff_dx as f32 / self.width as f32;
                self.pager.set_immediate(v.clamp(0.0, 1.0));
            }
            ActiveDrag::LockSwipe if self.pin.is_none() && !self.tertutup() => self.lock.set_immediate(self.gestures.lock_dy as f32),
            ActiveDrag::StatusPull if !self.locked && !self.tertutup() && self.pin.is_none() && self.gestures.dy > 8 => {
                self.tarik_tumpuk("panel", self.gestures.dy);
            }
            ActiveDrag::StartScroll
                if !self.locked
                    && !self.tertutup()
                    && self.scroll_at_down == 0
                    && !self.in_apps
                    && self.active_app.is_none()
                    && self.gestures.dy > 16 =>
            {
                self.tarik_tumpuk("search", self.gestures.dy);
            }
            _ => {}
        }
    }

    /// `intent()` dan `grip()` di mockup: usap tepi layar memutar app keluar mengikuti jari.
    /// Swipe atas di pill bawah tidak memutar ke Home lagi — langsung membuka Task View saat dilepas.
    fn ikuti_jari(&mut self) {
        let (dx, dy) = (self.gestures.dx as f32 / SKALA, self.gestures.dy as f32 / SKALA);
        let tepi = match self.gestures.drag {
            ActiveDrag::EdgeBack(EdgeSide::Left) => 1.0,
            ActiveDrag::EdgeBack(EdgeSide::Right) => -1.0,
            _ => return,
        };
        let n = dx * tepi / 260.0;
        if !self.gestures.ikut {
            let arah = if tepi == 0.0 { dy < 0.0 && dy.abs() >= dx.abs() } else { dx * tepi > 0.0 && dx.abs() > dy.abs() };
            let Some(app) = self.active_app.filter(|_| arah && dx.hypot(dy) > 12.0 && !self.gestures.held) else { return };
            let tertutup = self.locked || self.tasks_open || self.kb_field.is_some() || self.modal.is_some() || self.pin.is_some() || self.tertutup();
            let android = app == MiniAppId::Android && self.android.active_pkg.is_some();
            if tertutup || android || self.content.viewer.is_some() || tepi != 0.0 && self.di_dalam_app() {
                return;
            }
            self.capture_closing();
            self.start_turn(TurnKind::Close, app);
            self.turn = Some(Turn::dari_jari(app));
            let g = &mut self.gestures;
            (g.ikut, g.hud, g.active_pill, g.edge_side, g.edge_pull) = (true, None, None, None, 0);
            (g.pill_tx, g.pill_ty) = (0, 0);
        }
        let banyak = self.tiles.len();
        if let Some(turn) = self.turn.as_mut() {
            turn.ikut(n, banyak);
        }
    }

    /// Jari lepas selagi app berputar mengikutinya: diteruskan atau dikembalikan.
    fn lepas_ikut(&mut self) {
        let tepi = matches!(self.gestures.drag, ActiveDrag::EdgeBack(_));
        self.gestures.finish(false, 0);
        self.gestures.ikut = false;
        if self.turn.as_mut().is_some_and(Turn::lepaskan) {
            if tepi {
                self.dispatch(MiniAction::NavBack);
                if self.active_app.is_some() {
                    self.turn = None;
                }
            } else {
                self.open_tasks();
            }
        }
    }

    fn on_up(&mut self, x: i32, y: i32) {
        self.dirty = true;
        let owner = std::mem::replace(&mut self.owner, Owner::None);
        let press = self.press.take();
        match owner {
            Owner::None => {}
            Owner::Kadar => self.kadar_lepas(x, y),
            Owner::Atas(aksi) => {
                if self.atas.iter().any(|h| h.action == aksi && h.contains(x, y)) {
                    self.dispatch(aksi);
                }
            }
            Owner::Suara { y: sy, awal } => self.tarik_volume(awal, y - sy, true),
            Owner::Keyboard => {
                let key = self.kb_pressed.take();
                self.kb_repeat = None;
                let turun = press.is_some_and(|(_, py)| y - py > 100);
                match (self.kb_spasi.take(), key) {
                    _ if turun => {
                        if matches!(key, Some(Key::Char(_))) {
                            self.press_key(Key::Backspace);
                        }
                        self.close_keyboard();
                    }
                    (Some((_, false)), _) => self.press_key(Key::Space),
                    (None, Some(k)) => {
                        self.tombol_khusus(k);
                    }
                    _ => {}
                }
            }
            Owner::Slider(kind, sx, sw) => self.set_slider(kind, sx, sw, x, true),
            Owner::Note { id, x: sx, y: sy } => self.release_note(id, x - sx, y - sy),
            Owner::Text { x: sx, y: sy, long } => self.text_release(sx, sy, long, x, y),
            Owner::Viewer { x: sx, y: sy, .. } => self.viewer_release(sx, sy, x, y),
            Owner::RowSwipe { .. } => self.swipe_release(),
            Owner::RowDrag => self.content.reorder = None,
            Owner::TaskView { x: sx, y: sy, .. } => self.release_tasks(x, y, x - sx, y - sy),
            Owner::Gesture => {
                // Runner bisa menahan event Move (app Android), jadi hitung ulang dari titik lepas.
                if press.is_some_and(|(px, py)| (x - px).abs() > 10 || (y - py).abs() > 10) {
                    self.gesture_move(x, y);
                }
                self.content.row_press = None;
                if self.gestures.ikut {
                    self.lepas_ikut();
                    return;
                }
                if std::mem::take(&mut self.content.pull) >= super::content::PULL_PX {
                    self.refresh_content();
                }
                let card = self.drag_card();
                let was_moved = self.gestures.moved;
                let drag = self.gestures.drag;
                if matches!(drag, ActiveDrag::LockSwipe) {
                    // Selagi keypad PIN terbuka, geser tidak berarti apa-apa.
                    let naik = self.gestures.lock_dy < -110;
                    if naik && self.tertutup() {
                        self.rapikan_tumpuk();
                    } else if naik && self.pin.is_some() {
                        self.pin = None;
                    }
                    let unlock = self.pin.is_none() && !self.tertutup() && self.gestures.lock_dy < -110;
                    self.gestures.finish(false, 0);
                    if unlock {
                        self.unlock();
                    } else {
                        self.lock.target = 0.0;
                        if !was_moved {
                            self.tap(x, y);
                        }
                    }
                    return;
                }
                self.lepas_tarik_tumpuk();
                self.scroller.release(self.last_move.elapsed() <= Duration::from_millis(90));
                // Tarik-bawah untuk Search hanya bila daftar sudah di puncak sejak awal.
                let mut cmd = self.gestures.finish(self.in_apps, self.scroll_at_down);
                // Di dalam app mana pun (termasuk Android/DockDroid), swipe atas di pill bawah
                // langsung membuka Task View; tap singkat di pill tetap pulang ke Home.
                if drag == ActiveDrag::BottomPill
                    && was_moved
                    && cmd == super::gestures::GestureCommand::GoHome
                    && self.active_app.is_some()
                {
                    cmd = super::gestures::GestureCommand::OpenTaskSwitcher;
                }
                self.pager.target = if self.in_apps { 1.0 } else { 0.0 };
                if cmd != super::gestures::GestureCommand::None {
                    self.card_from = card;
                    self.apply_gesture(cmd);
                    self.card_from = None;
                } else if !was_moved && !matches!(drag, ActiveDrag::BottomPill | ActiveDrag::EdgeBack(_)) {
                    self.tap(x, y);
                }
            }
        }
    }

    fn tap(&mut self, x: i32, y: i32) {
        let hit = self.hits.iter().rev().find(|h| h.contains(x, y)).copied();
        if let Some(hit) = hit {
            self.tap_rect = Some(Rect::new(hit.x, hit.y, hit.w, hit.h));
            self.dispatch(hit.action);
            self.tap_rect = None;
        }
    }

    /// (posisi, batas) daftar yang sedang tampil.
    pub(super) fn scroll_state(&self) -> (i32, i32) {
        if let Some(g) = self.gulir_kadar() {
            g
        } else if self.active_app.is_some() {
            (self.app_scroll, self.app_max_scroll)
        } else if self.in_apps {
            (self.apps_scroll, self.apps_max_scroll)
        } else {
            (self.start_scroll, self.start_max_scroll)
        }
    }

    pub(super) fn set_scroll(&mut self, value: i32) {
        if self.gulir_kadar().is_some() {
            self.kadar_gulir = value as f32 / mini_view::SKALA;
        } else if self.active_app.is_some() {
            self.app_scroll = value;
        } else if self.in_apps {
            self.apps_scroll = value;
        } else {
            self.start_scroll = value;
        }
    }

    pub(super) fn open_keyboard(&mut self, field: Field) {
        if self.kb_field != Some(field) {
            self.caret = Caret::at_end(self.field_text(field));
            self.edit_bar = false;
            self.kb = Default::default();
        }
        if self.kb_field.is_none() {
            self.kb_sejak = Some(Instant::now());
        }
        self.kb_field = Some(field);
    }

    pub(super) fn close_keyboard(&mut self) {
        self.kb_field = None;
        self.edit_bar = false;
        self.kb_pressed = None;
        self.kb_repeat = None;
        self.kb_spasi = None;
    }

    fn set_slider(&mut self, kind: SliderKind, sx: i32, sw: i32, x: i32, _released: bool) {
        let pct = ((x - sx) * 100 / sw.max(1)).clamp(0, 100);
        match kind {
            SliderKind::QuietFrom | SliderKind::QuietTo => {
                if let Some(range) = self.prefs.quiet.as_mut() {
                    let hour = ((pct * 24 + 50) / 100) as u8;
                    if kind == SliderKind::QuietFrom {
                        range.0 = hour;
                    } else {
                        range.1 = hour;
                    }
                }
            }
            SliderKind::Media => self.media_prog = pct as f32,
        }
    }
}
