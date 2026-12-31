//! `wl_seat`: sentuhan, pointer, gulir, dan keyboard ke app Android.
//!
//! `Seat` boleh dipakai dari thread mana pun. Kuncinya hanya dipegang selama menulis satu
//! paket ke socket, jadi pengirim sentuhan tidak pernah menunggu gambar.

use std::os::raw::c_void;
use std::os::unix::io::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard};

use super::wire::*;

/// Sisi kirim satu client. Semua event ke client lewat sini, supaya urutannya tetap utuh.
pub(super) struct Link {
    stream: UnixStream,
    tx_buf: Vec<u8>,
    pub(super) alive: bool,
    next_serial: u32,
    /// Surface yang menerima masukan; diisi compositor sesudah memproses pesan client.
    pub(super) focus: Option<u32>,
    pub(super) pointer_ids: Vec<u32>,
    pub(super) keyboard_ids: Vec<u32>,
    pub(super) touch_ids: Vec<u32>,
    pub(super) pointer_entered: Option<u32>,
    pub(super) keyboard_entered: Option<u32>,
}

pub(super) type SharedLink = Arc<Mutex<Link>>;

/// Thread yang panic tidak boleh ikut mematikan masukan.
pub(super) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Link {
    pub(super) fn new(stream: UnixStream) -> Self {
        Self {
            stream,
            tx_buf: Vec::with_capacity(4096),
            alive: true,
            next_serial: 1,
            focus: None,
            pointer_ids: Vec::new(),
            keyboard_ids: Vec::new(),
            touch_ids: Vec::new(),
            pointer_entered: None,
            keyboard_entered: None,
        }
    }

    pub(super) fn alloc_serial(&mut self) -> u32 {
        let s = self.next_serial;
        self.next_serial = self.next_serial.wrapping_add(1).max(1);
        s
    }

    pub(super) fn has_unsent(&self) -> bool {
        !self.tx_buf.is_empty()
    }

    pub(super) fn send_event(&mut self, obj: u32, op: u16, payload: &[u8]) {
        if !self.alive {
            return;
        }
        let total = 8 + payload.len();
        self.tx_buf.reserve(total);
        self.tx_buf.extend_from_slice(&obj.to_ne_bytes());
        let sz_op = ((total as u32) << 16) | (op as u32);
        self.tx_buf.extend_from_slice(&sz_op.to_ne_bytes());
        self.tx_buf.extend_from_slice(payload);
    }

    pub(super) fn flush_tx(&mut self) {
        if !self.alive || self.tx_buf.is_empty() {
            return;
        }
        let mut written = 0usize;
        while written < self.tx_buf.len() {
            let n = unsafe {
                send(
                    self.stream.as_raw_fd(),
                    self.tx_buf.as_ptr().add(written) as *const c_void,
                    self.tx_buf.len() - written,
                    MSG_DONTWAIT | MSG_NOSIGNAL,
                )
            };
            if n > 0 {
                written += n as usize;
            } else if n < 0 {
                let err = std::io::Error::last_os_error();
                if err.kind() == std::io::ErrorKind::WouldBlock
                    || err.kind() == std::io::ErrorKind::Interrupted
                {
                    break;
                }
                self.alive = false;
                break;
            } else {
                self.alive = false;
                break;
            }
        }
        if written > 0 {
            self.tx_buf.drain(..written);
        }
    }
}

struct Shared {
    links: Vec<SharedLink>,
    cursor: (i32, i32),
}

#[derive(Clone)]
pub struct Seat(Arc<Mutex<Shared>>);

impl Seat {
    pub(super) fn new(cursor: (i32, i32)) -> Self {
        Self(Arc::new(Mutex::new(Shared { links: Vec::new(), cursor })))
    }

    fn shared(&self) -> MutexGuard<'_, Shared> {
        lock(&self.0)
    }

    pub(super) fn add(&self, link: SharedLink) {
        self.shared().links.push(link);
    }

    pub(super) fn remove(&self, link: &SharedLink) {
        self.shared().links.retain(|l| !Arc::ptr_eq(l, link));
    }

    fn links(&self) -> Vec<SharedLink> {
        self.shared().links.clone()
    }

    /// Kirim paket yang tertunda sekarang juga (dipanggil sesudah event masukan).
    pub fn flush(&self) {
        for link in self.links() {
            lock(&link).flush_tx();
        }
    }

    pub fn send_touch_down(&self, x: i32, y: i32) {
        self.send_touch_down_id(0, x, y, now_ms());
        self.send_touch_frame();
    }

    pub fn send_touch_down_id(&self, id: i32, x: i32, y: i32, now_ms: u32) {
        self.shared().cursor = (x, y);
        let fx = (x << 8).to_ne_bytes();
        let fy = (y << 8).to_ne_bytes();
        for link in self.links() {
            let c = &mut *lock(&link);
            let Some(surf) = c.focus else { continue };
            let serial = c.alloc_serial();
            let tids = c.touch_ids.clone();
            if !tids.is_empty() {
                for tid in tids {
                    let mut a = Vec::with_capacity(24);
                    a.extend_from_slice(&serial.to_ne_bytes());
                    a.extend_from_slice(&now_ms.to_ne_bytes());
                    a.extend_from_slice(&surf.to_ne_bytes());
                    a.extend_from_slice(&id.to_ne_bytes());
                    a.extend_from_slice(&fx);
                    a.extend_from_slice(&fy);
                    c.send_event(tid, 0, &a); // wl_touch.down
                }
                // Pastikan wl_pointer tetap punya enter focus (1x) agar hover & scroll wheel berfungsi mulus.
                if c.pointer_entered != Some(surf) {
                    let pids = c.pointer_ids.clone();
                    for pid in pids {
                        let mut e = Vec::with_capacity(16);
                        e.extend_from_slice(&serial.to_ne_bytes());
                        e.extend_from_slice(&surf.to_ne_bytes());
                        e.extend_from_slice(&fx);
                        e.extend_from_slice(&fy);
                        c.send_event(pid, 0, &e); // wl_pointer.enter
                        c.send_event(pid, 5, &[]); // frame
                    }
                    c.pointer_entered = Some(surf);
                }
            } else if id == 0 {
                // Fallback ke wl_pointer hanya jika client tidak bind wl_touch (hindari double-tap).
                let pids = c.pointer_ids.clone();
                for pid in pids {
                    if c.pointer_entered != Some(surf) {
                        let mut e = Vec::with_capacity(16);
                        e.extend_from_slice(&serial.to_ne_bytes());
                        e.extend_from_slice(&surf.to_ne_bytes());
                        e.extend_from_slice(&fx);
                        e.extend_from_slice(&fy);
                        c.send_event(pid, 0, &e); // enter
                    }
                    let mut m = Vec::with_capacity(12);
                    m.extend_from_slice(&now_ms.to_ne_bytes());
                    m.extend_from_slice(&fx);
                    m.extend_from_slice(&fy);
                    c.send_event(pid, 2, &m); // motion (sync posisi tepat sebelum klik)
                    let mut b = Vec::with_capacity(16);
                    b.extend_from_slice(&serial.to_ne_bytes());
                    b.extend_from_slice(&now_ms.to_ne_bytes());
                    b.extend_from_slice(&0x110u32.to_ne_bytes()); // BTN_LEFT
                    b.extend_from_slice(&1u32.to_ne_bytes()); // pressed
                    c.send_event(pid, 3, &b); // button
                    c.send_event(pid, 5, &[]); // frame
                }
                c.pointer_entered = Some(surf);
            }
            // Beri keyboard focus ke surface aktif 1x (jangan reset fokus berulang tiap klik/ketik).
            if c.keyboard_entered != Some(surf) {
                let kids = c.keyboard_ids.clone();
                for kid in kids {
                    let mut ke = Vec::with_capacity(12);
                    ke.extend_from_slice(&serial.to_ne_bytes());
                    ke.extend_from_slice(&surf.to_ne_bytes());
                    ke.extend_from_slice(&0u32.to_ne_bytes()); // empty keys array
                    c.send_event(kid, 1, &ke); // wl_keyboard.enter
                }
                c.keyboard_entered = Some(surf);
            }
        }
    }

    pub fn send_pointer_hover(&self, x: i32, y: i32) {
        self.shared().cursor = (x, y);
        let now_ms = now_ms();
        let fx = (x << 8).to_ne_bytes();
        let fy = (y << 8).to_ne_bytes();
        for link in self.links() {
            let c = &mut *lock(&link);
            let Some(surf) = c.focus else { continue };
            let pids = c.pointer_ids.clone();
            if c.pointer_entered != Some(surf) {
                let serial = c.alloc_serial();
                for &pid in &pids {
                    let mut e = Vec::with_capacity(16);
                    e.extend_from_slice(&serial.to_ne_bytes());
                    e.extend_from_slice(&surf.to_ne_bytes());
                    e.extend_from_slice(&fx);
                    e.extend_from_slice(&fy);
                    c.send_event(pid, 0, &e); // wl_pointer.enter
                }
                c.pointer_entered = Some(surf);
            }
            for pid in pids {
                let mut m = Vec::with_capacity(12);
                m.extend_from_slice(&now_ms.to_ne_bytes());
                m.extend_from_slice(&fx);
                m.extend_from_slice(&fy);
                c.send_event(pid, 2, &m);
                c.send_event(pid, 5, &[]);
            }
        }
    }

    pub fn send_scroll(&self, value120: i32, discrete: i32) {
        if value120 == 0 && discrete == 0 {
            return;
        }
        let now_ms = now_ms();
        let (cx, cy) = self.shared().cursor;
        let fx = (cx << 8).to_ne_bytes();
        let fy = (cy << 8).to_ne_bytes();
        // Standar Wayland: 15.0 wl_fixed_t per notch (120 unit REL_WHEEL_HI_RES).
        // 15 * 256 / 120 = 32 -> negatif = gulir ke atas, positif = gulir ke bawah.
        let axis_fixed = (-(value120 as i64) * 32).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
        let val = axis_fixed.to_ne_bytes();
        let disc_val = (-discrete).to_ne_bytes();
        let source: u32 = if discrete != 0 { 0 } else { 2 }; // 0=wheel, 2=continuous
        for link in self.links() {
            let c = &mut *lock(&link);
            let Some(surf) = c.focus else { continue };
            let pids = c.pointer_ids.clone();
            if c.pointer_entered != Some(surf) {
                let serial = c.alloc_serial();
                for &pid in &pids {
                    let mut e = Vec::with_capacity(16);
                    e.extend_from_slice(&serial.to_ne_bytes());
                    e.extend_from_slice(&surf.to_ne_bytes());
                    e.extend_from_slice(&fx);
                    e.extend_from_slice(&fy);
                    c.send_event(pid, 0, &e); // wl_pointer.enter
                }
                c.pointer_entered = Some(surf);
            }
            for pid in pids {
                c.send_event(pid, 6, &source.to_ne_bytes()); // wl_pointer.axis_source
                if discrete != 0 {
                    let mut ad = Vec::with_capacity(8);
                    ad.extend_from_slice(&0u32.to_ne_bytes()); // axis = vertical_scroll
                    ad.extend_from_slice(&disc_val);
                    c.send_event(pid, 8, &ad); // wl_pointer.axis_discrete (v5)
                }
                let mut ax = Vec::with_capacity(12);
                ax.extend_from_slice(&now_ms.to_ne_bytes());
                ax.extend_from_slice(&0u32.to_ne_bytes()); // vertical scroll
                ax.extend_from_slice(&val);
                c.send_event(pid, 4, &ax); // wl_pointer.axis
                c.send_event(pid, 5, &[]); // wl_pointer.frame
            }
        }
    }

    pub fn send_key(&self, keycode: u16, pressed: bool) {
        let now_ms = now_ms();
        let state: u32 = if pressed { 1 } else { 0 };
        for link in self.links() {
            let c = &mut *lock(&link);
            let Some(surf) = c.focus else { continue };
            let kids = c.keyboard_ids.clone();
            if c.keyboard_entered != Some(surf) {
                let enter_serial = c.alloc_serial();
                for &kid in &kids {
                    let mut ke = Vec::with_capacity(12);
                    ke.extend_from_slice(&enter_serial.to_ne_bytes());
                    ke.extend_from_slice(&surf.to_ne_bytes());
                    ke.extend_from_slice(&0u32.to_ne_bytes());
                    c.send_event(kid, 1, &ke); // wl_keyboard.enter (hanya 1x)
                }
                c.keyboard_entered = Some(surf);
            }
            let serial = c.alloc_serial();
            for kid in kids {
                let mut k = Vec::with_capacity(16);
                k.extend_from_slice(&serial.to_ne_bytes());
                k.extend_from_slice(&now_ms.to_ne_bytes());
                k.extend_from_slice(&(keycode as u32).to_ne_bytes());
                k.extend_from_slice(&state.to_ne_bytes());
                c.send_event(kid, 3, &k); // wl_keyboard.key
            }
        }
    }

    pub fn send_modifiers(&self, mods_depressed: u32) {
        for link in self.links() {
            let c = &mut *lock(&link);
            if c.focus.is_none() {
                continue;
            }
            let serial = c.alloc_serial();
            let kids = c.keyboard_ids.clone();
            for kid in kids {
                let mut m = Vec::with_capacity(20);
                m.extend_from_slice(&serial.to_ne_bytes());
                m.extend_from_slice(&mods_depressed.to_ne_bytes());
                m.extend_from_slice(&0u32.to_ne_bytes()); // latched
                m.extend_from_slice(&0u32.to_ne_bytes()); // locked
                m.extend_from_slice(&0u32.to_ne_bytes()); // group
                c.send_event(kid, 4, &m); // wl_keyboard.modifiers
            }
        }
    }

    /// Kirim satu karakter ASCII cetak lewat `wl_keyboard` (otomatis tekan/lepas Shift bila perlu).
    pub fn send_ascii_char(&self, ch: char) -> bool {
        let Some((code, shift)) = char_to_evdev(ch) else {
            return false;
        };
        if shift {
            self.send_key(42, true); // KEY_LEFTSHIFT
            self.send_modifiers(1);
        }
        self.send_key(code, true);
        self.send_key(code, false);
        if shift {
            self.send_key(42, false);
            self.send_modifiers(0);
        }
        true
    }

    pub fn send_touch_motion(&self, x: i32, y: i32) {
        self.send_touch_motion_id(0, x, y, now_ms());
        self.send_touch_frame();
    }

    pub fn send_touch_motion_id(&self, id: i32, x: i32, y: i32, now_ms: u32) {
        self.shared().cursor = (x, y);
        let fx = (x << 8).to_ne_bytes();
        let fy = (y << 8).to_ne_bytes();
        for link in self.links() {
            let c = &mut *lock(&link);
            if c.focus.is_none() {
                continue;
            }
            let tids = c.touch_ids.clone();
            if !tids.is_empty() {
                for tid in tids {
                    let mut a = Vec::with_capacity(16);
                    a.extend_from_slice(&now_ms.to_ne_bytes());
                    a.extend_from_slice(&id.to_ne_bytes());
                    a.extend_from_slice(&fx);
                    a.extend_from_slice(&fy);
                    c.send_event(tid, 2, &a); // wl_touch.motion
                }
            } else if id == 0 {
                let pids = c.pointer_ids.clone();
                for pid in pids {
                    let mut m = Vec::with_capacity(12);
                    m.extend_from_slice(&now_ms.to_ne_bytes());
                    m.extend_from_slice(&fx);
                    m.extend_from_slice(&fy);
                    c.send_event(pid, 2, &m); // motion
                    c.send_event(pid, 5, &[]); // frame
                }
            }
        }
    }

    pub fn send_touch_up(&self) {
        self.send_touch_up_id(0, now_ms());
        self.send_touch_frame();
    }

    pub fn send_touch_up_id(&self, id: i32, now_ms: u32) {
        for link in self.links() {
            let c = &mut *lock(&link);
            if c.focus.is_none() {
                continue;
            }
            let serial = c.alloc_serial();
            let tids = c.touch_ids.clone();
            if !tids.is_empty() {
                for tid in tids {
                    let mut a = Vec::with_capacity(12);
                    a.extend_from_slice(&serial.to_ne_bytes());
                    a.extend_from_slice(&now_ms.to_ne_bytes());
                    a.extend_from_slice(&id.to_ne_bytes());
                    c.send_event(tid, 1, &a); // wl_touch.up
                }
            } else if id == 0 {
                let pids = c.pointer_ids.clone();
                for pid in pids {
                    let mut b = Vec::with_capacity(16);
                    b.extend_from_slice(&serial.to_ne_bytes());
                    b.extend_from_slice(&now_ms.to_ne_bytes());
                    b.extend_from_slice(&0x110u32.to_ne_bytes());
                    b.extend_from_slice(&0u32.to_ne_bytes()); // released
                    c.send_event(pid, 3, &b); // button
                    c.send_event(pid, 5, &[]); // frame
                }
            }
        }
    }

    /// Semua sentuhan yang sedang berjalan diambil OS: app harus membatalkannya, bukan
    /// menganggapnya ketukan atau lemparan.
    pub fn send_touch_cancel(&self) {
        for link in self.links() {
            let c = &mut *lock(&link);
            let Some(surf) = c.focus else { continue };
            let tids = c.touch_ids.clone();
            for &tid in &tids {
                c.send_event(tid, 4, &[]); // wl_touch.cancel
            }
            if tids.is_empty() {
                let mut a = c.alloc_serial().to_ne_bytes().to_vec();
                a.extend_from_slice(&surf.to_ne_bytes());
                for pid in c.pointer_ids.clone() {
                    c.send_event(pid, 1, &a); // wl_pointer.leave
                    c.send_event(pid, 5, &[]); // frame
                }
                c.pointer_entered = None;
            }
        }
    }

    pub fn send_touch_frame(&self) {
        for link in self.links() {
            let c = &mut *lock(&link);
            if c.focus.is_none() {
                continue;
            }
            let tids = c.touch_ids.clone();
            for tid in tids {
                c.send_event(tid, 3, &[]); // wl_touch.frame
            }
        }
    }
}

/// Peta karakter ASCII (layout US) ke `(linux_evdev_keycode, perlu_shift)`.
pub fn char_to_evdev(ch: char) -> Option<(u16, bool)> {
    let (code, shift) = match ch {
        'a' => (30, false), 'b' => (48, false), 'c' => (46, false), 'd' => (32, false),
        'e' => (18, false), 'f' => (33, false), 'g' => (34, false), 'h' => (35, false),
        'i' => (23, false), 'j' => (36, false), 'k' => (37, false), 'l' => (38, false),
        'm' => (50, false), 'n' => (49, false), 'o' => (24, false), 'p' => (25, false),
        'q' => (16, false), 'r' => (19, false), 's' => (31, false), 't' => (20, false),
        'u' => (22, false), 'v' => (47, false), 'w' => (17, false), 'x' => (45, false),
        'y' => (21, false), 'z' => (44, false),
        'A'..='Z' => return char_to_evdev(ch.to_ascii_lowercase()).map(|(c, _)| (c, true)),
        '1' => (2, false), '2' => (3, false), '3' => (4, false), '4' => (5, false),
        '5' => (6, false), '6' => (7, false), '7' => (8, false), '8' => (9, false),
        '9' => (10, false), '0' => (11, false),
        '!' => (2, true), '@' => (3, true), '#' => (4, true), '$' => (5, true),
        '%' => (6, true), '^' => (7, true), '&' => (8, true), '*' => (9, true),
        '(' => (10, true), ')' => (11, true),
        '-' => (12, false), '_' => (12, true), '=' => (13, false), '+' => (13, true),
        '[' => (26, false), '{' => (26, true), ']' => (27, false), '}' => (27, true),
        ';' => (39, false), ':' => (39, true), '\'' => (40, false), '"' => (40, true),
        '`' => (41, false), '~' => (41, true), '\\' => (43, false), '|' => (43, true),
        ',' => (51, false), '<' => (51, true), '.' => (52, false), '>' => (52, true),
        '/' => (53, false), '?' => (53, true),
        ' ' => (57, false), '\n' | '\r' => (28, false), '\t' => (15, false),
        _ => return None,
    };
    Some((code, shift))
}

#[cfg(test)]
pub mod testing {
    use std::io::Read;

    use super::*;

    pub const TOUCH: u32 = 9;
    pub const KEYBOARD: u32 = 10;

    /// Seat dengan satu app yang punya `wl_touch` dan `wl_keyboard`, dan ujung socket milik app itu.
    pub fn seat_with_app() -> (Seat, UnixStream) {
        let (ours, app) = UnixStream::pair().unwrap();
        app.set_nonblocking(true).unwrap();
        let mut link = Link::new(ours);
        link.focus = Some(5);
        link.touch_ids.push(TOUCH);
        link.keyboard_ids.push(KEYBOARD);
        let seat = Seat::new((0, 0));
        seat.add(Arc::new(Mutex::new(link)));
        (seat, app)
    }

    /// Semua pesan yang sudah sampai ke app: (objek, opcode, isi).
    pub fn sent_all(app: &mut UnixStream) -> Vec<(u32, u32, Vec<u32>)> {
        let mut raw = Vec::new();
        let _ = app.read_to_end(&mut raw);
        let words: Vec<u32> = raw.chunks_exact(4).map(|b| u32::from_ne_bytes(b.try_into().unwrap())).collect();
        let (mut out, mut i) = (Vec::new(), 0);
        while i + 1 < words.len() {
            let len = (words[i + 1] >> 16) as usize / 4;
            out.push((words[i], words[i + 1] & 0xffff, words[i + 2..i + len].to_vec()));
            i += len;
        }
        out
    }

    /// Hanya pesan `wl_touch`: (opcode, isi).
    pub fn sent(app: &mut UnixStream) -> Vec<(u32, Vec<u32>)> {
        sent_all(app).into_iter().filter(|m| m.0 == TOUCH).map(|m| (m.1, m.2)).collect()
    }
}
