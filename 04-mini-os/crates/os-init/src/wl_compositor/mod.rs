//! Pure-Rust Embedded Wayland Compositor (`wl_shm` + `xdg_shell` + `wl_subcompositor` + `wl_seat` + `wl_output`).
//!
//! Menggantikan Weston sepenuhnya agar `os-init` + `os-ui` menjadi compositor tunggal OS:
//! - Android (`hwcomposer.waydroid.so`) konek langsung ke `/run/user/0/wayland-1`.
//! - Frame Android (`wl_shm`) dikomposit langsung ke `Backbuffer` `MiniOs`,
//!   sehingga Status Bar, Nav Bar, animasi buka/tutup, dan Task Manager preview
//!   100% menyatu seperti 1 OS utuh (sekaligus menghemat ~17 MB RAM Weston).

mod buffer;
mod client;
mod protocol;
mod seat;
mod wire;
mod wlegl;

use std::fs;
use std::os::unix::io::{AsRawFd, RawFd};
use std::os::unix::net::UnixListener;
use std::sync::Arc;

pub use buffer::NativeHandle;
use client::Client;
pub use seat::Seat;
pub use wire::now_us;
use wire::{chmod, now_ms, POLLIN, POLLOUT};

#[cfg(test)]
pub mod testing {
    pub use super::seat::testing::{seat_with_app, sent, sent_all, KEYBOARD, TOUCH};
}

/// Satu frame Android yang bisa langsung dipasang ke panel atau di-import ke GPU.
#[derive(Clone)]
pub struct DmaFrame {
    pub fd: std::os::unix::io::RawFd,
    pub offset: usize,
    pub stride: usize,
    pub width: u32,
    pub height: u32,
    /// Urutan byte R,G,B,A (ABGR8888/XBGR8888); selain itu B,G,R,A.
    pub rgba: bool,
    /// Handle gralloc asli (fds + ints) bila berasal dari `android_wlegl`.
    pub handle: Option<Arc<NativeHandle>>,
}

pub struct EmbeddedCompositor {
    pub(super) listener: UnixListener,
    pub(in crate::wl_compositor) clients: Vec<Client>,
    pub(super) width: i32,
    pub(super) height: i32,
    seat: Seat,
}

impl EmbeddedCompositor {
    pub fn bind(socket_path: &str, width: u32, height: u32) -> Result<Self, String> {
        if let Some(parent) = std::path::Path::new(socket_path).parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::remove_file(socket_path);
        let listener = UnixListener::bind(socket_path)
            .map_err(|e| format!("Gagal bind Wayland compositor {}: {}", socket_path, e))?;
        let _ = listener.set_nonblocking(true);
        if let Ok(c) = std::ffi::CString::new(socket_path) {
            unsafe {
                chmod(c.as_ptr(), 0o666);
            }
        }
        Ok(Self {
            listener,
            clients: Vec::new(),
            width: width as i32,
            height: height as i32,
            seat: Seat::new(((width / 2) as i32, (height / 2) as i32)),
        })
    }

    /// Pengirim masukan; boleh dibawa ke thread lain.
    pub fn seat(&self) -> Seat {
        self.seat.clone()
    }

    pub fn poll(&mut self) -> bool {
        let mut dirty = false;
        while let Ok((stream, _)) = self.listener.accept() {
            println!("[wl-comp] Wayland client connected (Android HWC)");
            match Client::new(stream) {
                Ok(c) => {
                    self.seat.add(c.link.clone());
                    self.clients.push(c);
                }
                Err(e) => println!("[wl-comp] client ditolak: {e}"),
            }
        }
        let now_ms = now_ms();
        for c in &mut self.clients {
            c.recv_into_buf();
            if c.process_messages(self.width, self.height, now_ms) {
                dirty = true;
            }
            c.publish_focus();
            c.flush_tx();
            let connected = c.link().alive;
            c.alive &= connected;
            if !c.alive {
                self.seat.remove(&c.link);
            }
        }
        let before = self.clients.len();
        self.clients.retain(|c| c.alive);
        if self.clients.len() != before {
            dirty = true;
        }
        dirty
    }

    /// Kirim semua `wl_buffer.release`, `wl_surface.frame.done`, dan `wp_presentation_feedback.presented`
    /// yang tertunda SETELAH frame selesai di-present ke panel MDP5.
    pub fn finish_frame(&mut self) {
        let now_ms = now_ms();
        let mut ts = wire::TimeSpec { tv_sec: 0, tv_nsec: 0 };
        unsafe { wire::clock_gettime(wire::CLOCK_MONOTONIC, &mut ts) };
        let sec = ts.tv_sec.max(0) as u64;
        let tv_sec_hi = (sec >> 32) as u32;
        let tv_sec_lo = sec as u32;
        let tv_nsec = ts.tv_nsec.max(0) as u32;
        for c in &mut self.clients {
            if !c.pending_releases.is_empty() {
                let rels: Vec<u32> = c.pending_releases.drain(..).collect();
                for bid in rels {
                    if c.objects.contains_key(&bid) {
                        c.send_event(bid, 0, &[]); // wl_buffer.release
                    }
                }
            }
            if !c.pending_frame_cbs.is_empty() {
                let cbs: Vec<u32> = c.pending_frame_cbs.drain(..).collect();
                for cb_id in cbs {
                    if c.objects.remove(&cb_id).is_some() {
                        c.send_event(cb_id, 0, &now_ms.to_ne_bytes()); // wl_callback.done
                        c.send_delete_id(cb_id);
                    }
                }
            }
            if !c.pending_feedbacks.is_empty() {
                c.present_seq = c.present_seq.wrapping_add(1);
                let seq_hi = (c.present_seq >> 32) as u32;
                let seq_lo = c.present_seq as u32;
                let fbs: Vec<u32> = c.pending_feedbacks.drain(..).collect();
                for fb_id in fbs {
                    if c.objects.remove(&fb_id).is_none() {
                        continue;
                    }
                    if let Some(out_id) = c.output_id {
                        c.send_event(fb_id, 0, &out_id.to_ne_bytes()); // sync_output
                    }
                    let mut ev = Vec::with_capacity(28);
                    ev.extend_from_slice(&tv_sec_hi.to_ne_bytes());
                    ev.extend_from_slice(&tv_sec_lo.to_ne_bytes());
                    ev.extend_from_slice(&tv_nsec.to_ne_bytes());
                    ev.extend_from_slice(&wire::PANEL_REFRESH_NS.to_ne_bytes());
                    ev.extend_from_slice(&seq_hi.to_ne_bytes());
                    ev.extend_from_slice(&seq_lo.to_ne_bytes());
                    ev.extend_from_slice(&wire::WP_PRESENT_KIND_VSYNC_HW.to_ne_bytes());
                    c.send_event(fb_id, 1, &ev); // presented
                    c.send_delete_id(fb_id);
                }
            }
            c.flush_tx();
        }
    }

    /// Kumpulkan seluruh fd Wayland (listener + client) untuk `libc::poll()` event-driven.
    pub fn collect_poll_fds(&self, out: &mut Vec<(RawFd, i16)>) {
        out.push((self.listener.as_raw_fd(), POLLIN));
        for c in &self.clients {
            if c.alive {
                let ev = if c.link().has_unsent() { POLLIN | POLLOUT } else { POLLIN };
                out.push((c.stream.as_raw_fd(), ev));
            }
        }
    }

    /// Frame Android bila seluruh tampilannya satu layer dmabuf di (0,0); selain itu `None`
    /// (pemanggil kembali ke komposisi CPU).
    /// Ringkasan layer yang terlihat, untuk diagnosis jalur zero-copy.
    pub fn describe_layers(&self) -> String {
        let mut out = format!("clients={}", self.clients.len());
        for c in &self.clients {
            out += &format!(" [top={:?}", c.active_toplevel);
            for (id, s) in &c.surfaces {
                if let Some(b) = s.committed_buf.and_then(|i| c.buffers.get(&i)) {
                    out += &format!(
                        " {id}:{}x{}@{},{} dma={} parent={:?}",
                        b.width, b.height, s.sub_x, s.sub_y, b.is_dmabuf, s.parent_surface
                    );
                }
            }
            out += "]";
        }
        out
    }

    pub fn single_dma_frame(&self) -> Option<DmaFrame> {
        self.single_frame_inner(true)
    }

    /// Frame Android tunggal (baik `DMA-BUF` maupun `wl_shm`) agar `display_hwc.c`
    /// dapat mem-blit 1:1 langsung ke panel fisik tanpa downscale ke kanvas logis.
    pub fn single_present_frame(&self) -> Option<DmaFrame> {
        self.single_frame_inner(false)
    }

    fn single_frame_inner(&self, require_dmabuf: bool) -> Option<DmaFrame> {
        for c in self.clients.iter().rev() {
            let top = c.active_toplevel.filter(|id| c.surfaces.contains_key(id)).or_else(|| {
                c.surfaces.iter().find(|(_, s)| s.is_toplevel).map(|(&id, _)| id)
            });
            let Some(tid) = top else { continue };
            let visible = |sid: u32, sub: bool| {
                let s = c.surfaces.get(&sid)?;
                if sub && !(s.parent_surface == Some(tid) || s.parent_surface.is_none()) {
                    return None;
                }
                let b = c.buffers.get(&s.committed_buf?)?;
                (b.width > 1 && b.height > 1).then(|| (b, if sub { (s.sub_x, s.sub_y) } else { (0, 0) }))
            };
            let mut layers = visible(tid, false)
                .into_iter()
                .chain(c.sub_order.iter().filter_map(|&sid| visible(sid, true)));
            let Some((b, pos)) = layers.next() else { continue };
            if layers.next().is_some() || pos != (0, 0) || (require_dmabuf && !b.is_dmabuf) {
                return None;
            }
            return Some(DmaFrame {
                fd: b.pool.fd,
                offset: b.offset,
                stride: b.stride,
                width: b.width as u32,
                height: b.height as u32,
                rgba: b.format == wire::WL_SHM_FORMAT_ABGR8888 || b.format == wire::WL_SHM_FORMAT_XBGR8888,
                handle: b.handle.clone(),
            });
        }
        None
    }

    #[allow(dead_code)]
    pub fn has_frame(&self) -> bool {
        self.clients.iter().any(|c| c.primary_surface_id().is_some())
    }

    /// Komposit surface aktif Android (toplevel + subsurfaces sesuai Z-order) ke buffer target `dst` (`dst_w x dst_h`).
    /// Mengembalikan rentang baris kotor `(y_start, y_end)` dalam koordinat `dst` agar loop layar bisa present parsial.
    pub fn composite_into_dirty(
        &mut self,
        dst: &mut [u32],
        dst_w: i32,
        dst_h: i32,
        y_offset: i32,
        force_full: bool,
    ) -> Option<(usize, usize)> {
        for c in self.clients.iter_mut().rev() {
            // Kumpulkan seluruh layer aktif sesuai Z-order Wayland (toplevel + semua subsurfaces).
            // DockDroid HWC menaruh semua layer Android sebagai wl_subsurface di bawah toplevel dummy 1x1,
            // jadi kita tidak boleh hanya mengambil 1 primary_surface_id() dan membuang subsurface lain.
            // Kunci ke toplevel yang terakhir aktif (bukan iterasi HashMap acak) agar multi-app tidak flicker.
            let toplevel_id = c
                .active_toplevel
                .filter(|id| c.surfaces.contains_key(id))
                .or_else(|| {
                    c.surfaces
                        .iter()
                        .find(|(_, s)| s.is_toplevel)
                        .map(|(&id, _)| id)
                });

            let mut layers: Vec<(u32, i32, i32, Option<(i32, i32)>)> = Vec::with_capacity(8);
            if let Some(tid) = toplevel_id {
                if let Some(s) = c.surfaces.get_mut(&tid) {
                    let dmg = s.committed_damage_y.take();
                    if let Some(bid) = s.committed_buf {
                        if let Some(b) = c.buffers.get(&bid) {
                            if b.width > 1 && b.height > 1 {
                                layers.push((bid, 0, 0, dmg));
                            }
                        }
                    }
                }
                for &sid in &c.sub_order {
                    if let Some(s) = c.surfaces.get_mut(&sid) {
                        let dmg = s.committed_damage_y.take();
                        if s.parent_surface == Some(tid) || s.parent_surface.is_none() {
                            if let Some(bid) = s.committed_buf {
                                if let Some(b) = c.buffers.get(&bid) {
                                    if b.width > 1 && b.height > 1 {
                                        layers.push((bid, s.sub_x, s.sub_y, dmg));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if layers.is_empty() {
                if let Some(primary) = c.primary_surface_id() {
                    if let Some(s) = c.surfaces.get_mut(&primary) {
                        let dmg = s.committed_damage_y.take();
                        if let Some(bid) = s.committed_buf {
                            layers.push((bid, 0, 0, dmg));
                        }
                    }
                    for &sid in &c.sub_order {
                        if let Some(s) = c.surfaces.get_mut(&sid) {
                            let dmg = s.committed_damage_y.take();
                            if s.parent_surface == Some(primary) {
                                if let Some(bid) = s.committed_buf {
                                    layers.push((bid, s.sub_x, s.sub_y, dmg));
                                }
                            }
                        }
                    }
                }
            }

            if layers.is_empty() {
                continue;
            }

            // Cari layer dasar opaque (utamakan format XRGB/XBGR atau layer terbesar penuh layar).
            let mut base_idx = 0usize;
            let mut best_area = -1i64;
            for (idx, &(bid, _, _, _)) in layers.iter().enumerate() {
                if let Some(b) = c.buffers.get(&bid) {
                    let is_x = b.format == wire::WL_SHM_FORMAT_XRGB8888
                        || b.format == wire::DRM_FORMAT_XRGB8888
                        || b.format == wire::WL_SHM_FORMAT_XBGR8888;
                    let area = (b.width.max(0) as i64) * (b.height.max(0) as i64)
                        + if is_x { 1_000_000_000 } else { 0 };
                    if area > best_area {
                        best_area = area;
                        base_idx = idx;
                    }
                }
            }

            // Hitung rentang damage gabungan dalam koordinat dst jika partial blit diizinkan.
            // Jika ada layer tanpa damage info (mis. buffer pertama kali / resize), fallback full blit.
            let combined_dst_dmg: Option<(i32, i32)> = if force_full {
                None
            } else {
                let mut acc: Option<(i32, i32)> = None;
                let mut all_have_dmg = true;
                for &(_, _, sy, dmg) in &layers {
                    if let Some((y0, y1)) = dmg {
                        let dy0 = y_offset + sy + y0;
                        let dy1 = y_offset + sy + y1;
                        acc = match acc {
                            Some((a, b)) => Some((a.min(dy0), b.max(dy1))),
                            None => Some((dy0, dy1)),
                        };
                    } else {
                        all_have_dmg = false;
                        break;
                    }
                }
                if all_have_dmg { acc } else { None }
            };

            let mut dirty_range: Option<(usize, usize)> = None;
            // Gambar layer dasar terlebih dahulu (opaque), lalu layer overlay lainnya di atasnya (alpha-blend).
            let (base_bid, base_sx, base_sy, _) = layers[base_idx];
            let base_clip = combined_dst_dmg.map(|(a, b)| (a - (y_offset + base_sy), b - (y_offset + base_sy)));
            if let Some((ry0, ry1)) =
                c.blit_buffer(base_bid, base_sx, y_offset + base_sy, dst, dst_w, dst_h, true, base_clip)
            {
                dirty_range = Some((ry0, ry1));
            }
            for (idx, &(bid, sx, sy, _)) in layers.iter().enumerate() {
                if idx == base_idx {
                    continue;
                }
                let clip = combined_dst_dmg.map(|(a, b)| (a - (y_offset + sy), b - (y_offset + sy)));
                if let Some((ry0, ry1)) =
                    c.blit_buffer(bid, sx, y_offset + sy, dst, dst_w, dst_h, false, clip)
                {
                    dirty_range = match dirty_range {
                        Some((a, b)) => Some((a.min(ry0), b.max(ry1))),
                        None => Some((ry0, ry1)),
                    };
                }
            }
            if dirty_range.is_some() {
                return dirty_range;
            }
        }
        None
    }

    pub fn composite_into(&mut self, dst: &mut [u32], dst_w: i32, dst_h: i32, y_offset: i32) -> bool {
        self.composite_into_dirty(dst, dst_w, dst_h, y_offset, true).is_some()
    }
}
