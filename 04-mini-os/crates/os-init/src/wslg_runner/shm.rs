//! Shared-memory Wayland buffer (4-slot), SWAR bilinear scaling, titlebar, dan pemetaan koordinat.

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};
use std::os::unix::io::RawFd;
use std::ptr;

use super::wire::{
    close, ftruncate, mmap, munmap, syscall, BTN_W, EDGE_PAD, MAP_SHARED, PROT_READ, PROT_WRITE,
    SYS_MEMFD_CREATE, TITLE_H,
};

pub(super) const SHM_BUFS: usize = 4;

pub(super) fn fit_aspect(win_w: i32, win_h: i32, os_w: i32, os_h: i32) -> (i32, i32, i32, i32) {
    let w = win_w.max(1);
    let h = (win_h - TITLE_H).max(1);
    let ow = os_w.max(1) as i64;
    let oh = os_h.max(1) as i64;
    if (w as i64) * oh > (h as i64) * ow {
        let vh = h;
        let vw = ((h as i64) * ow / oh).max(1) as i32;
        ((w - vw) / 2, TITLE_H, vw, vh)
    } else {
        let vw = w;
        let vh = ((w as i64) * oh / ow).max(1) as i32;
        (0, TITLE_H + (h - vh) / 2, vw, vh)
    }
}

pub(super) fn titlebar_btn(wx: i32, wy: i32, win_w: i32) -> u8 {
    if wy < 0 || wy >= TITLE_H {
        return 0;
    }
    if wx >= win_w - BTN_W {
        3 // Close
    } else if wx >= win_w - BTN_W * 2 {
        2 // Maximize/Restore
    } else if wx >= win_w - BTN_W * 3 {
        1 // Minimize
    } else {
        0
    }
}

pub(super) fn resize_edges(wx: i32, wy: i32, win_w: i32, win_h: i32) -> u32 {
    let left = wx < EDGE_PAD;
    let right = wx >= win_w - EDGE_PAD;
    let top = wy < EDGE_PAD;
    let bottom = wy >= win_h - EDGE_PAD;
    let mut e = 0u32;
    if top { e |= 1; }
    if bottom { e |= 2; }
    if left { e |= 4; }
    if right { e |= 8; }
    e
}

fn draw_line_rect(dst: &mut [u32], dw: i32, dh: i32, x: i32, y: i32, w: i32, h: i32, color: u32) {
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w).min(dw);
    let y1 = (y + h).min(dh);
    for py in y0..y1 {
        let row = (py as usize) * (dw as usize);
        for px in x0..x1 {
            dst[row + px as usize] = color;
        }
    }
}

fn draw_titlebar(dst: &mut [u32], dw: i32, dh: i32, hover_btn: u8, maximized: bool) {
    draw_line_rect(dst, dw, dh, 0, 0, dw, TITLE_H, 0xFF1B_1B1B);
    draw_line_rect(dst, dw, dh, 0, TITLE_H - 1, dw, 1, 0xFF33_3333);

    // Accent bar icon on the left
    draw_line_rect(dst, dw, dh, 12, 11, 10, 10, 0xFF00_78D4);

    if hover_btn == 1 {
        draw_line_rect(dst, dw, dh, dw - BTN_W * 3, 0, BTN_W, TITLE_H - 1, 0xFF2D_2D2D);
    } else if hover_btn == 2 {
        draw_line_rect(dst, dw, dh, dw - BTN_W * 2, 0, BTN_W, TITLE_H - 1, 0xFF2D_2D2D);
    } else if hover_btn == 3 {
        draw_line_rect(dst, dw, dh, dw - BTN_W, 0, BTN_W, TITLE_H - 1, 0xFFC4_2B1C);
    }

    let fg = 0xFFE8_E8E8;
    // Minimize (─)
    let mx = dw - BTN_W * 3 + (BTN_W - 10) / 2;
    draw_line_rect(dst, dw, dh, mx, TITLE_H / 2, 10, 1, fg);

    // Maximize (□) / Restore (❐)
    let bx = dw - BTN_W * 2 + (BTN_W - 10) / 2;
    let by = (TITLE_H - 10) / 2;
    if maximized {
        draw_line_rect(dst, dw, dh, bx + 2, by, 8, 1, fg);
        draw_line_rect(dst, dw, dh, bx + 9, by, 1, 8, fg);
        draw_line_rect(dst, dw, dh, bx, by + 2, 8, 1, fg);
        draw_line_rect(dst, dw, dh, bx, by + 9, 8, 1, fg);
        draw_line_rect(dst, dw, dh, bx, by + 2, 1, 8, fg);
        draw_line_rect(dst, dw, dh, bx + 7, by + 2, 1, 8, fg);
    } else {
        draw_line_rect(dst, dw, dh, bx, by, 10, 1, fg);
        draw_line_rect(dst, dw, dh, bx, by + 9, 10, 1, fg);
        draw_line_rect(dst, dw, dh, bx, by, 1, 10, fg);
        draw_line_rect(dst, dw, dh, bx + 9, by, 1, 10, fg);
    }

    // Close (×)
    let cx = dw - BTN_W + (BTN_W - 10) / 2;
    let cy = (TITLE_H - 10) / 2;
    for i in 0..10 {
        draw_line_rect(dst, dw, dh, cx + i, cy + i, 1, 1, fg);
        draw_line_rect(dst, dw, dh, cx + 9 - i, cy + i, 1, 1, fg);
    }
}

pub(super) fn map_to_os(
    wx: i32,
    wy: i32,
    win_w: i32,
    win_h: i32,
    os_w: i32,
    os_h: i32,
) -> (i32, i32) {
    let (vx, vy, vw, vh) = fit_aspect(win_w, win_h, os_w, os_h);
    let ox = ((wx - vx) * os_w / vw.max(1)).clamp(0, os_w - 1);
    let oy = ((wy - vy) * os_h / vh.max(1)).clamp(0, os_h - 1);
    (ox, oy)
}

pub(super) struct ShmFrame {
    pub(super) fd: RawFd,
    ptr: *mut u8,
    pub(super) size: usize,
    width: i32,
    height: i32,
    pub(super) buf_ids: [u32; SHM_BUFS],
    busy: [bool; SHM_BUFS],
    next_idx: usize,
}

impl Drop for ShmFrame {
    fn drop(&mut self) {
        unsafe {
            if !self.ptr.is_null() && self.size > 0 {
                munmap(self.ptr as *mut c_void, self.size);
            }
            if self.fd >= 0 {
                close(self.fd);
            }
        }
    }
}

impl ShmFrame {
    pub(super) fn new(w: i32, h: i32, buf_ids: [u32; SHM_BUFS]) -> Result<Self, String> {
        let frame_bytes = (w as usize) * (h as usize) * 4;
        let total = frame_bytes * SHM_BUFS;
        let name = CString::new("os-ui-wslg").unwrap();
        const MFD_CLOEXEC: c_int = 0x0001;
        let fd = unsafe { syscall(SYS_MEMFD_CREATE, name.as_ptr() as *const c_char, MFD_CLOEXEC) } as c_int;
        if fd < 0 {
            return Err(format!("memfd_create gagal: {}", std::io::Error::last_os_error()));
        }
        if unsafe { ftruncate(fd, total as i64) } != 0 {
            unsafe { close(fd) };
            return Err(format!("ftruncate gagal: {}", std::io::Error::last_os_error()));
        }
        let ptr = unsafe { mmap(ptr::null_mut(), total, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0) };
        if ptr == (-1isize as *mut c_void) {
            unsafe { close(fd) };
            return Err(format!("mmap shm gagal: {}", std::io::Error::last_os_error()));
        }
        Ok(Self {
            fd,
            ptr: ptr as *mut u8,
            size: total,
            width: w,
            height: h,
            buf_ids,
            busy: [false; SHM_BUFS],
            next_idx: 0,
        })
    }

    pub(super) fn has_free_buf(&self) -> bool {
        self.busy.iter().any(|&b| !b)
    }

    pub(super) fn write_frame_scaled(
        &mut self,
        src: &[u32],
        src_w: i32,
        src_h: i32,
        hover_btn: u8,
        maximized: bool,
    ) -> Option<u32> {
        // JANGAN PERNAH menimpa buffer MAP_SHARED yang masih busy dibaca WSLg!
        let mut chosen = None;
        for k in 0..SHM_BUFS {
            let cand = (self.next_idx + k) % SHM_BUFS;
            if !self.busy[cand] {
                chosen = Some(cand);
                break;
            }
        }
        let idx = chosen?;

        let dw = self.width;
        let dh = self.height;
        let frame_px = (dw as usize) * (dh as usize);
        let frame_bytes = frame_px * 4;
        let off = idx * frame_bytes;
        let (vx, vy, vw, vh) = fit_aspect(dw, dh, src_w, src_h);
        let dst = unsafe { std::slice::from_raw_parts_mut(self.ptr.add(off) as *mut u32, frame_px) };

        draw_titlebar(dst, dw, dh, hover_btn, maximized);

        // Hanya cat hitam area letterbox di luar viewport OS (JANGAN dst.fill full-screen!).
        if vy > TITLE_H {
            draw_line_rect(dst, dw, dh, 0, TITLE_H, dw, vy - TITLE_H, 0xFF00_0000);
        }
        if vy + vh < dh {
            draw_line_rect(dst, dw, dh, 0, vy + vh, dw, dh - (vy + vh), 0xFF00_0000);
        }
        if vx > 0 {
            draw_line_rect(dst, dw, dh, 0, vy, vx, vh, 0xFF00_0000);
        }
        if vx + vw < dw {
            draw_line_rect(dst, dw, dh, vx + vw, vy, dw - (vx + vw), vh, 0xFF00_0000);
        }

        let sw = src_w as usize;
        let dw_us = dw as usize;
        let vw_us = vw as usize;
        if vw == src_w && vh == src_h {
            for py in 0..vh as usize {
                let srow = &src[py * sw..(py + 1) * sw];
                let dy = (vy as usize) + py;
                let drow = &mut dst[dy * dw_us + vx as usize..dy * dw_us + vx as usize + vw_us];
                drow.copy_from_slice(srow);
            }
        } else {
            // Fast 2-stage SWAR bilinear scaling (bebas patah garis 1px & bebas flicker).
            let mut x_lut: Vec<(usize, usize, u32)> = Vec::with_capacity(vw_us);
            let denom_x = (vw - 1).max(1) as i64;
            let max_sx = (src_w - 1).max(0) as usize;
            for px in 0..vw {
                let gx = ((px as i64) * ((src_w - 1) as i64) * 256) / denom_x;
                let sx0 = ((gx >> 8) as usize).min(max_sx);
                let sx1 = (sx0 + 1).min(max_sx);
                let fx = (gx & 255) as u32;
                x_lut.push((sx0, sx1, fx));
            }
            let denom_y = (vh - 1).max(1) as i64;
            let max_sy = (src_h - 1).max(0) as usize;
            for py in 0..vh {
                let gy = ((py as i64) * ((src_h - 1) as i64) * 256) / denom_y;
                let sy0 = ((gy >> 8) as usize).min(max_sy);
                let sy1 = (sy0 + 1).min(max_sy);
                let fy = (gy & 255) as u32;
                let ify = 256 - fy;
                let row0 = &src[sy0 * sw..(sy0 + 1) * sw];
                let row1 = &src[sy1 * sw..(sy1 + 1) * sw];
                let dy = (vy + py) as usize;
                let drow = &mut dst[dy * dw_us + vx as usize..dy * dw_us + vx as usize + vw_us];
                for (px, &(sx0, sx1, fx)) in x_lut.iter().enumerate() {
                    let ifx = 256 - fx;
                    let p00 = row0[sx0];
                    let p10 = row0[sx1];
                    let p01 = row1[sx0];
                    let p11 = row1[sx1];

                    let rb0 = (((p00 & 0x00FF_00FF) * ifx + (p10 & 0x00FF_00FF) * fx) >> 8) & 0x00FF_00FF;
                    let rb1 = (((p01 & 0x00FF_00FF) * ifx + (p11 & 0x00FF_00FF) * fx) >> 8) & 0x00FF_00FF;
                    let rb = (((rb0 * ify + rb1 * fy) >> 8) & 0x00FF_00FF) | 0xFF00_0000;

                    let g0 = (((p00 & 0x0000_FF00) * ifx + (p10 & 0x0000_FF00) * fx) >> 8) & 0x0000_FF00;
                    let g1 = (((p01 & 0x0000_FF00) * ifx + (p11 & 0x0000_FF00) * fx) >> 8) & 0x0000_FF00;
                    let g = ((g0 * ify + g1 * fy) >> 8) & 0x0000_FF00;

                    drow[px] = rb | g;
                }
            }
        }
        self.busy[idx] = true;
        self.next_idx = (idx + 1) % SHM_BUFS;
        Some(self.buf_ids[idx])
    }

    pub(super) fn release_buf(&mut self, bid: u32) {
        for i in 0..SHM_BUFS {
            if self.buf_ids[i] == bid {
                self.busy[i] = false;
                break;
            }
        }
    }
}
