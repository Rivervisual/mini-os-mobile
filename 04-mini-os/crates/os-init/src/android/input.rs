//! Sentuhan, tombol, dan gulir yang diteruskan ke app Android di depan. Yang tidak
//! diambil di sini (status bar, zona gestur) tetap milik shell.

use os_ui::mini::gestures::EdgeSide;

use crate::input::PointerEvent;
use crate::wl_compositor::Seat;

/// Pointer (mouse) diperlakukan sebagai satu jari.
const POINTER_ID: i32 = 0;
const KEY_BACK: u16 = 158;

/// Jari yang turun di tepi layar. App menerimanya sejak awal; bila ternyata usapan
/// Kembali, sentuhan di app dibatalkan dan sisanya milik OS.
struct Edge {
    id: i32,
    start: (i32, i32),
    side: EdgeSide,
    /// Sudah pasti usapan Kembali.
    claimed: bool,
    /// Kembali akan dijalankan bila jari dilepas sekarang.
    ready: bool,
}

pub struct AndroidInput {
    /// Tinggi status bar: area app mulai di sini.
    top: i32,
    nav_y: i32,
    width: i32,
    /// Ukuran surface Wayland Android tujuan (mis. 1080x2142 di panel 1080p).
    out_w: i32,
    out_h: i32,
    pointer_down: bool,
    /// Jari yang sedang menekan app.
    active_ids: Vec<i32>,
    /// Menandai apakah `wl_touch.frame` perlu dikirim di akhir siklus SYN_REPORT.
    frame_dirty: bool,
    edge: Option<Edge>,
}

impl AndroidInput {
    pub fn new(width: i32, nav_y: i32) -> Self {
        let top = os_ui::mini::STATUS_H;
        Self {
            top,
            nav_y,
            width,
            out_w: width,
            out_h: (nav_y - top).max(1),
            pointer_down: false,
            active_ids: Vec::new(),
            frame_dirty: false,
            edge: None,
        }
    }

    /// Atur ukuran surface Wayland Android tujuan bila berbeda dari kanvas UI.
    pub fn with_output(mut self, out_w: i32, out_h: i32) -> Self {
        if out_w > 0 && out_h > 0 {
            self.out_w = out_w;
            self.out_h = out_h;
        }
        self
    }

    /// Pointer (bukan jari) yang turun di app belum diangkat.
    pub fn holds_pointer(&self) -> bool {
        self.pointer_down
    }

    /// `true` bila peristiwa sudah habis dipakai untuk app.
    /// `at` = waktu kernel (ms); `hover` = gerak pointer tanpa tekan boleh diteruskan.
    pub fn handle(&mut self, ev: PointerEvent, at: u32, seat: Option<&Seat>, hover: bool) -> bool {
        let app_area = |y: i32| y >= self.top && y < self.nav_y - 16;
        match ev {
            PointerEvent::TouchDown { id, x, y } if app_area(y) => self.down(id, x, y, at, seat),
            PointerEvent::TouchMove { id, x, y } => return self.motion(id, x, y, at, seat),
            PointerEvent::TouchUp { id, .. } => return self.up(id, at, seat),
            PointerEvent::TouchFrame => return self.frame(seat),
            PointerEvent::Down { x, y } if app_area(y) => {
                self.pointer_down = true;
                self.down(POINTER_ID, x, y, at, seat);
                self.frame(seat);
            }
            PointerEvent::Move { x, y } if self.pointer_down => {
                self.motion(POINTER_ID, x, y, at, seat);
                self.frame(seat);
            }
            PointerEvent::Up { .. } if self.pointer_down => {
                self.pointer_down = false;
                self.up(POINTER_ID, at, seat);
                self.frame(seat);
            }
            PointerEvent::Move { x, y } if app_area(y) && hover => {
                if let Some(c) = seat {
                    let (ax, ay) = self.app_xy(x, y);
                    c.send_pointer_hover(ax, ay);
                }
            }
            PointerEvent::Scroll { value120, discrete } => {
                if let Some(c) = seat {
                    c.send_scroll(value120, discrete);
                }
            }
            PointerEvent::Key { code, pressed } => {
                if let Some(c) = seat {
                    c.send_key(code, pressed);
                }
            }
            _ => return false,
        }
        true
    }

    /// Koordinat layar kanvas ke koordinat surface Wayland Android.
    fn app_xy(&self, x: i32, y: i32) -> (i32, i32) {
        let vp_h = (self.nav_y - self.top).max(1);
        let cx = x.clamp(0, self.width.max(1) - 1);
        let cy = (y - self.top).clamp(0, vp_h - 1);
        let ax = ((cx as i64 * self.out_w as i64) / self.width.max(1) as i64) as i32;
        let ay = ((cy as i64 * self.out_h as i64) / vp_h as i64) as i32;
        (ax, ay)
    }

    fn down(&mut self, id: i32, x: i32, y: i32, at: u32, seat: Option<&Seat>) {
        // Usapan Kembali memegang layar sampai jarinya lepas.
        if self.edge.as_ref().is_some_and(|e| e.claimed) || self.active_ids.contains(&id) {
            return;
        }
        // Jari kedua berarti gestur app (cubit, dua jari), bukan usapan Kembali.
        let side = EdgeSide::at(x, self.width).filter(|_| self.active_ids.is_empty());
        self.edge = side.map(|side| Edge { id, start: (x, y), side, claimed: false, ready: false });
        self.active_ids.push(id);
        if let Some(c) = seat {
            let (ax, ay) = self.app_xy(x, y);
            c.send_touch_down_id(id, ax, ay, at);
            self.frame_dirty = true;
        }
    }

    fn motion(&mut self, id: i32, x: i32, y: i32, at: u32, seat: Option<&Seat>) -> bool {
        if let Some(e) = self.edge.as_mut().filter(|e| e.id == id) {
            let (dx, dy) = (x - e.start.0, y - e.start.1);
            if !e.claimed {
                match e.side.is_back(dx, dy) {
                    Some(true) => {
                        e.claimed = true;
                        self.active_ids.clear();
                        self.frame_dirty = false;
                        if let Some(c) = seat {
                            c.send_touch_cancel();
                        }
                    }
                    Some(false) => self.edge = None,
                    None => {}
                }
            }
            if let Some(e) = self.edge.as_mut().filter(|e| e.claimed) {
                e.ready = e.side.ready(dx);
                return true;
            }
        }
        if !self.active_ids.contains(&id) {
            return false;
        }
        if let Some(c) = seat {
            let (ax, ay) = self.app_xy(x, y);
            c.send_touch_motion_id(id, ax, ay, at);
            self.frame_dirty = true;
        }
        true
    }

    fn up(&mut self, id: i32, at: u32, seat: Option<&Seat>) -> bool {
        if let Some(e) = self.edge.take_if(|e| e.id == id) {
            if e.claimed {
                if let Some(c) = seat.filter(|_| e.ready) {
                    c.send_key(KEY_BACK, true);
                    c.send_key(KEY_BACK, false);
                }
                return true;
            }
        }
        let Some(pos) = self.active_ids.iter().position(|&aid| aid == id) else { return false };
        self.active_ids.swap_remove(pos);
        if let Some(c) = seat {
            c.send_touch_up_id(id, at);
            self.frame_dirty = true;
        }
        true
    }

    fn frame(&mut self, seat: Option<&Seat>) -> bool {
        if !std::mem::take(&mut self.frame_dirty) {
            return false;
        }
        if let Some(c) = seat {
            c.send_touch_frame();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wl_compositor::testing::{seat_with_app, sent_all, KEYBOARD, TOUCH};
    use PointerEvent::{TouchDown, TouchFrame, TouchMove, TouchUp};

    const DOWN: u32 = 0;
    const UP: u32 = 1;
    const MOTION: u32 = 2;
    const FRAME: u32 = 3;
    const CANCEL: u32 = 4;

    /// Jalankan peristiwa, tiap langkah satu frame. Hasil: opcode sentuhan, dan tombol yang ditekan.
    fn play(steps: &[PointerEvent]) -> (Vec<u32>, Vec<u32>) {
        let (seat, mut app) = seat_with_app();
        let mut input = AndroidInput::new(720, 1200);
        for (i, &ev) in steps.iter().enumerate() {
            input.handle(ev, i as u32, Some(&seat), true);
            input.handle(TouchFrame, i as u32, Some(&seat), true);
        }
        seat.flush();
        assert!(input.active_ids.is_empty() && input.edge.is_none(), "tidak ada jari tertinggal");
        let all = sent_all(&mut app);
        let touch = all.iter().filter(|m| m.0 == TOUCH && m.1 != FRAME).map(|m| m.1).collect();
        let keys = all.iter().filter(|m| m.0 == KEYBOARD && m.1 == 3 && m.2[3] == 1).map(|m| m.2[2]).collect();
        (touch, keys)
    }

    fn swipe(from: (i32, i32), to: (i32, i32)) -> Vec<PointerEvent> {
        let at = |i: i32| (from.0 + (to.0 - from.0) * i / 5, from.1 + (to.1 - from.1) * i / 5);
        let mut v = vec![TouchDown { id: 0, x: from.0, y: from.1 }];
        v.extend((1..=5).map(|i| TouchMove { id: 0, x: at(i).0, y: at(i).1 }));
        v.push(TouchUp { id: 0, x: to.0, y: to.1 });
        v
    }

    #[test]
    fn scroll_from_either_edge_reaches_the_app() {
        for x in [5, 715] {
            let (touch, keys) = play(&swipe((x, 900), (x, 400)));
            assert_eq!(touch, [DOWN, MOTION, MOTION, MOTION, MOTION, MOTION, UP]);
            assert!(keys.is_empty());
        }
    }

    #[test]
    fn inward_swipe_cancels_the_app_touch_and_goes_back_once() {
        for (from, to) in [(5, 205), (715, 515)] {
            let (touch, keys) = play(&swipe((from, 600), (to, 620)));
            assert_eq!(touch, [DOWN, CANCEL]);
            assert_eq!(keys, [KEY_BACK as u32]);
        }
    }

    #[test]
    fn pulling_back_out_does_nothing() {
        let mut v = swipe((5, 600), (205, 600));
        v.insert(6, TouchMove { id: 0, x: 20, y: 600 });
        assert_eq!(play(&v), (vec![DOWN, CANCEL], vec![]));
    }

    #[test]
    fn a_scroll_stays_a_scroll_after_turning_inward() {
        let mut v = swipe((5, 900), (5, 700));
        v.insert(6, TouchMove { id: 0, x: 300, y: 700 });
        let (touch, keys) = play(&v);
        assert!(!touch.contains(&CANCEL) && touch.last() == Some(&UP));
        assert!(keys.is_empty());
    }

    #[test]
    fn tap_on_the_edge_is_a_tap() {
        let tap = [TouchDown { id: 0, x: 5, y: 600 }, TouchMove { id: 0, x: 9, y: 603 }, TouchUp { id: 0, x: 9, y: 603 }];
        assert_eq!(play(&tap), (vec![DOWN, MOTION, UP], vec![]));
    }

    #[test]
    fn second_finger_makes_it_an_app_gesture() {
        let v = [
            TouchDown { id: 0, x: 5, y: 600 },
            TouchDown { id: 1, x: 400, y: 600 },
            TouchMove { id: 0, x: 200, y: 600 },
            TouchUp { id: 1, x: 400, y: 600 },
            TouchUp { id: 0, x: 200, y: 600 },
        ];
        assert_eq!(play(&v), (vec![DOWN, DOWN, MOTION, UP, UP], vec![]));
    }

    #[test]
    fn fingers_landing_during_a_back_swipe_are_ignored() {
        let mut v = swipe((5, 600), (205, 600));
        v.insert(4, TouchDown { id: 1, x: 400, y: 600 });
        v.push(TouchUp { id: 1, x: 400, y: 600 });
        assert_eq!(play(&v), (vec![DOWN, CANCEL], vec![KEY_BACK as u32]));
    }

    #[test]
    fn mouse_follows_the_same_rule() {
        use PointerEvent::{Down, Move, Up};
        let back = [Down { x: 5, y: 600 }, Move { x: 100, y: 600 }, Up { x: 100, y: 600 }];
        assert_eq!(play(&back), (vec![DOWN, CANCEL], vec![KEY_BACK as u32]));
        let drag = [Down { x: 300, y: 600 }, Move { x: 300, y: 500 }, Up { x: 300, y: 500 }];
        assert_eq!(play(&drag), (vec![DOWN, MOTION, UP], vec![]));
    }
}
