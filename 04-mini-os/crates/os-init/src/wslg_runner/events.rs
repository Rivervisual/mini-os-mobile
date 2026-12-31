//! Dispatch event Wayland masuk (display, registry, xdg, buffer, seat, pointer, keyboard).

use super::client::{HostInput, WslgClient};
use super::shm::{map_to_os, resize_edges, titlebar_btn, ShmFrame};
use super::wire::{r_i32, r_u32, r_wl_str, BTN_LEFT, KEY_F1, KEY_HOME, KEY_LEFTMETA, MIN_WIN_H, MIN_WIN_W, TITLE_H};

impl WslgClient {
    pub(super) fn handle_event(
        &mut self,
        obj: u32,
        op: u16,
        p: &[u8],
        shm: &mut Option<ShmFrame>,
        out: &mut Vec<HostInput>,
    ) {
        if obj == 1 && op == 0 && p.len() >= 12 {
            let msg = r_wl_str(p, 8).map(|(s, _)| s).unwrap_or_default();
            println!("[wslg] Wayland error on obj={} code={}: {}", r_u32(p, 0), r_u32(p, 4), msg);
            self.alive = false;
            return;
        }
        if obj == 1 && op == 1 && p.len() >= 4 {
            let dead = r_u32(p, 0);
            self.objects.remove(&dead);
            if self.frame_cb == dead {
                self.frame_cb = 0;
            }
            if dead >= 2 {
                self.free_ids.push(dead);
            }
            return;
        }
        let Some(&tag) = self.objects.get(&obj) else {
            return;
        };
        match (tag, op) {
            ("registry", 0) if p.len() >= 12 => {
                let name = r_u32(p, 0);
                if let Some((iface, next)) = r_wl_str(p, 4) {
                    let ver = r_u32(p, next);
                    match iface.as_str() {
                        "wl_compositor" if self.compositor == 0 => {
                            let id = self.alloc_id("compositor");
                            let cv = ver.min(4);
                            self.bind_global(name, &iface, cv, id);
                            self.compositor = id;
                            self.compositor_ver = cv;
                        }
                        "wl_shm" if self.shm == 0 => {
                            let id = self.alloc_id("shm");
                            self.bind_global(name, &iface, ver.min(1), id);
                            self.shm = id;
                        }
                        "xdg_wm_base" if self.wm_base == 0 => {
                            let id = self.alloc_id("wm_base");
                            self.bind_global(name, &iface, ver.min(2), id);
                            self.wm_base = id;
                        }
                        "wl_seat" if self.seat == 0 => {
                            let id = self.alloc_id("seat");
                            self.bind_global(name, &iface, ver.min(5), id);
                            self.seat = id;
                        }
                        _ => {}
                    }
                }
            }
            ("wm_base", 0) if p.len() >= 4 => {
                self.send_req(obj, 3, &p[..4]); // pong
            }
            ("xdg_surface", 0) if p.len() >= 4 => {
                self.send_req(obj, 4, &p[..4]); // ack_configure
                self.configured = true;
            }
            ("xdg_toplevel", 0) if p.len() >= 12 => {
                let w = r_i32(p, 0);
                let h = r_i32(p, 4);
                let arr_len = r_u32(p, 8) as usize;
                let mut is_max = false;
                let mut off = 12usize;
                while off + 4 <= 12 + arr_len && off + 4 <= p.len() {
                    if r_u32(p, off) == 1 {
                        is_max = true; // XDG_TOPLEVEL_STATE_MAXIMIZED
                    }
                    off += 4;
                }
                if self.maximized != is_max {
                    self.maximized = is_max;
                    self.hover_dirty = true;
                }
                if w > 0 && h > 0 {
                    let nw = w.max(MIN_WIN_W);
                    let nh = h.max(MIN_WIN_H);
                    if nw != self.win_w || nh != self.win_h {
                        self.pending_resize = Some((nw, nh));
                    }
                }
            }
            ("xdg_toplevel", 1) => out.push(HostInput::Quit),
            ("buffer", 0) => {
                if let Some(s) = shm.as_mut() {
                    s.release_buf(obj);
                }
            }
            ("callback", 0) => {
                if self.frame_cb == obj {
                    self.frame_cb = 0;
                }
            }
            ("seat", 0) if p.len() >= 4 => {
                let caps = r_u32(p, 0);
                if (caps & 1) != 0 && self.pointer == 0 {
                    let pid = self.alloc_id("pointer");
                    self.send_req(obj, 0, &pid.to_ne_bytes()); // get_pointer
                    self.pointer = pid;
                }
                if (caps & 2) != 0 && self.keyboard == 0 {
                    let kid = self.alloc_id("keyboard");
                    self.send_req(obj, 1, &kid.to_ne_bytes()); // get_keyboard
                    self.keyboard = kid;
                }
            }
            ("pointer", 0) if p.len() >= 16 => {
                let wx = r_i32(p, 8) >> 8;
                let wy = r_i32(p, 12) >> 8;
                self.win_cursor = (wx, wy);
                self.cursor = map_to_os(wx, wy, self.win_w, self.win_h, self.os_w, self.os_h);
                let hb = titlebar_btn(wx, wy, self.win_w);
                if hb != self.hover_btn {
                    self.hover_btn = hb;
                    self.hover_dirty = true;
                }
            }
            ("pointer", 2) if p.len() >= 12 => {
                let wx = r_i32(p, 4) >> 8;
                let wy = r_i32(p, 8) >> 8;
                self.win_cursor = (wx, wy);
                let hb = titlebar_btn(wx, wy, self.win_w);
                if hb != self.hover_btn {
                    self.hover_btn = hb;
                    self.hover_dirty = true;
                }
                let (x, y) = map_to_os(wx, wy, self.win_w, self.win_h, self.os_w, self.os_h);
                self.cursor = (x, y);
                if wy >= TITLE_H || self.btn_down {
                    out.push(HostInput::Move { x, y });
                }
            }
            ("pointer", 3) if p.len() >= 16 => {
                let serial = r_u32(p, 0);
                let button = r_u32(p, 8);
                let state = r_u32(p, 12);
                if button == BTN_LEFT {
                    let (wx, wy) = self.win_cursor;
                    if state == 1 && !self.btn_down {
                        if !self.maximized {
                            let edges = resize_edges(wx, wy, self.win_w, self.win_h);
                            if edges != 0 && self.seat != 0 && self.xdg_toplevel != 0 {
                                let mut a = Vec::with_capacity(12);
                                a.extend_from_slice(&self.seat.to_ne_bytes());
                                a.extend_from_slice(&serial.to_ne_bytes());
                                a.extend_from_slice(&edges.to_ne_bytes());
                                self.send_req(self.xdg_toplevel, 6, &a); // resize
                                self.flush();
                                return;
                            }
                        }
                        if wy >= 0 && wy < TITLE_H {
                            match titlebar_btn(wx, wy, self.win_w) {
                                3 => out.push(HostInput::Quit),
                                2 => {
                                    let op = if self.maximized { 10 } else { 9 }; // unset/set_maximized
                                    self.send_req(self.xdg_toplevel, op, &[]);
                                    self.flush();
                                }
                                1 => {
                                    self.send_req(self.xdg_toplevel, 13, &[]); // set_minimized
                                    self.flush();
                                }
                                _ => {
                                    if self.seat != 0 && self.xdg_toplevel != 0 {
                                        let mut a = Vec::with_capacity(8);
                                        a.extend_from_slice(&self.seat.to_ne_bytes());
                                        a.extend_from_slice(&serial.to_ne_bytes());
                                        self.send_req(self.xdg_toplevel, 5, &a); // move
                                        self.flush();
                                    }
                                }
                            }
                            return;
                        }
                        let (x, y) = self.cursor;
                        self.btn_down = true;
                        out.push(HostInput::Down { x, y });
                    } else if state == 0 && self.btn_down {
                        let (x, y) = self.cursor;
                        self.btn_down = false;
                        out.push(HostInput::Up { x, y });
                    }
                }
            }
            ("pointer", 4) if p.len() >= 12 => {
                let axis = r_u32(p, 4);
                let val = r_i32(p, 8);
                if axis == 0 {
                    self.pending_axis_fixed += val;
                }
            }
            ("pointer", 8) if p.len() >= 8 => {
                let axis = r_u32(p, 0);
                let disc = r_i32(p, 4);
                if axis == 0 {
                    self.pending_axis_discrete += disc;
                }
            }
            ("pointer", 5) => {
                if self.pending_axis_fixed != 0 || self.pending_axis_discrete != 0 {
                    let disc = -self.pending_axis_discrete;
                    let value120 = if disc != 0 {
                        disc * 120
                    } else {
                        -(self.pending_axis_fixed as i64 * 120 / 3840) as i32
                    };
                    self.pending_axis_fixed = 0;
                    self.pending_axis_discrete = 0;
                    if value120 != 0 || disc != 0 {
                        out.push(HostInput::Scroll { value120, discrete: disc });
                    }
                }
            }
            ("keyboard", 3) if p.len() >= 16 => {
                let key = r_u32(p, 8);
                let state = r_u32(p, 12);
                if (key == KEY_HOME || key == KEY_LEFTMETA || key == KEY_F1) && state == 1 {
                    out.push(HostInput::Home);
                } else if key < 0x100 && (state == 0 || state == 1) {
                    out.push(HostInput::Key {
                        code: key as u16,
                        pressed: state == 1,
                    });
                }
            }
            _ => {}
        }
    }
}
