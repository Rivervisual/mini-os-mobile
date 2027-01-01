//! Dispatcher request protokol Wayland (`wl_display`, `wl_compositor`, `wl_subcompositor`, `wl_shm`, `zwp_linux_dmabuf_v1`, `xdg_shell`, `wl_seat`).

use std::os::raw::c_void;
use std::ptr;
use std::sync::Arc;

use super::buffer::{DmabufParamsState, ShmBuffer, ShmPool};
use super::client::{Client, ObjKind, Surface};
use super::wire::*;

impl Client {
    pub(super) fn handle_request(
        &mut self,
        obj: u32,
        op: u16,
        p: &[u8],
        out_w: i32,
        out_h: i32,
        now_ms: u32,
    ) -> bool {
        let Some(kind) = self.objects.get(&obj).copied() else {
            return false;
        };
        match (kind, op) {
            // wl_display::sync(callback)
            (ObjKind::Display, 0) if p.len() >= 4 => {
                let cb = r_u32(p, 0);
                self.send_event(cb, 0, &now_ms.to_ne_bytes());
                self.send_delete_id(cb);
            }
            // wl_display::get_registry(registry)
            (ObjKind::Display, 1) if p.len() >= 4 => {
                let reg = r_u32(p, 0);
                self.objects.insert(reg, ObjKind::Registry);
                let globals: &[(u32, &str, u32)] = &[
                    (GLOBAL_COMPOSITOR, "wl_compositor", 4),
                    (GLOBAL_SUBCOMPOSITOR, "wl_subcompositor", 1),
                    (GLOBAL_SHM, "wl_shm", 1),
                    (GLOBAL_XDG_WM_BASE, "xdg_wm_base", 2),
                    (GLOBAL_SEAT, "wl_seat", 5),
                    (GLOBAL_OUTPUT, "wl_output", 2),
                    (GLOBAL_DMABUF, "zwp_linux_dmabuf_v1", 3),
                    (GLOBAL_WLEGL, "android_wlegl", 2),
                    (GLOBAL_PRESENTATION, "wp_presentation", 1),
                ];
                for &(name, iface, ver) in globals {
                    let mut args = Vec::new();
                    args.extend_from_slice(&name.to_ne_bytes());
                    push_wl_str(&mut args, iface);
                    args.extend_from_slice(&ver.to_ne_bytes());
                    self.send_event(reg, 0, &args);
                }
            }
            // wl_registry::bind(name, iface, version, id)
            (ObjKind::Registry, 0) if p.len() >= 12 => {
                let name = r_u32(p, 0);
                if let Some((_, next)) = r_wl_str(p, 4) {
                    if next + 8 <= p.len() {
                        let new_id = r_u32(p, next + 4);
                        match name {
                            GLOBAL_COMPOSITOR => {
                                println!("[wl-comp] bind wl_compositor -> {}", new_id);
                                self.objects.insert(new_id, ObjKind::Compositor);
                            }
                            GLOBAL_SUBCOMPOSITOR => {
                                println!("[wl-comp] bind wl_subcompositor -> {}", new_id);
                                self.objects.insert(new_id, ObjKind::Subcompositor);
                            }
                            GLOBAL_SHM => {
                                println!("[wl-comp] bind wl_shm -> {}", new_id);
                                self.objects.insert(new_id, ObjKind::Shm);
                                for fmt in [
                                    WL_SHM_FORMAT_ARGB8888,
                                    WL_SHM_FORMAT_XRGB8888,
                                    WL_SHM_FORMAT_ABGR8888,
                                    WL_SHM_FORMAT_XBGR8888,
                                ] {
                                    self.send_event(new_id, 0, &fmt.to_ne_bytes());
                                }
                            }
                            GLOBAL_XDG_WM_BASE => {
                                println!("[wl-comp] bind xdg_wm_base -> {}", new_id);
                                self.objects.insert(new_id, ObjKind::XdgWmBase);
                            }
                            GLOBAL_SEAT => {
                                self.objects.insert(new_id, ObjKind::Seat);
                                // capabilities: pointer(1) | keyboard(2) | touch(4)
                                let caps: u32 = 1 | 2 | 4;
                                self.send_event(new_id, 0, &caps.to_ne_bytes());
                                let mut nm = Vec::new();
                                push_wl_str(&mut nm, "seat0");
                                self.send_event(new_id, 1, &nm);
                            }
                            GLOBAL_OUTPUT => {
                                self.objects.insert(new_id, ObjKind::Output);
                                self.output_id = Some(new_id);
                                // geometry(x, y, phys_w, phys_h, subpixel, make, model, transform)
                                let mut g = Vec::new();
                                g.extend_from_slice(&0i32.to_ne_bytes());
                                g.extend_from_slice(&0i32.to_ne_bytes());
                                g.extend_from_slice(&68i32.to_ne_bytes()); // ~5" phone width mm
                                g.extend_from_slice(&121i32.to_ne_bytes());
                                g.extend_from_slice(&0i32.to_ne_bytes());
                                push_wl_str(&mut g, "DockDroid");
                                push_wl_str(&mut g, "Unified-Display");
                                g.extend_from_slice(&0i32.to_ne_bytes());
                                self.send_event(new_id, 0, &g);
                                // mode(flags=3 current|preferred, w, h, refresh=60000mHz)
                                let mut m = Vec::new();
                                m.extend_from_slice(&3u32.to_ne_bytes());
                                m.extend_from_slice(&out_w.to_ne_bytes());
                                m.extend_from_slice(&out_h.to_ne_bytes());
                                m.extend_from_slice(&60000i32.to_ne_bytes());
                                self.send_event(new_id, 1, &m);
                                // scale(1)
                                self.send_event(new_id, 3, &1i32.to_ne_bytes());
                                // done
                                self.send_event(new_id, 2, &[]);
                            }
                            GLOBAL_PRESENTATION => {
                                println!("[wl-comp] bind wp_presentation -> {}", new_id);
                                self.objects.insert(new_id, ObjKind::Presentation);
                                // op 0: clock_id(CLOCK_MONOTONIC)
                                self.send_event(new_id, 0, &(CLOCK_MONOTONIC as u32).to_ne_bytes());
                            }
                            GLOBAL_DMABUF => {
                                println!("[wl-comp] bind zwp_linux_dmabuf_v1 -> {} (Adreno/VirGL zero-copy)", new_id);
                                self.objects.insert(new_id, ObjKind::LinuxDmabuf);
                                for fmt in [
                                    DRM_FORMAT_ARGB8888,
                                    DRM_FORMAT_XRGB8888,
                                    WL_SHM_FORMAT_ABGR8888,
                                    WL_SHM_FORMAT_XBGR8888,
                                ] {
                                    // op 0: format(u32)
                                    self.send_event(new_id, 0, &fmt.to_ne_bytes());
                                    // op 1: modifier(format: u32, mod_hi: u32, mod_lo: u32) -> DRM_FORMAT_MOD_LINEAR (0)
                                    let mut mm = Vec::with_capacity(12);
                                    mm.extend_from_slice(&fmt.to_ne_bytes());
                                    mm.extend_from_slice(&0u32.to_ne_bytes());
                                    mm.extend_from_slice(&0u32.to_ne_bytes());
                                    self.send_event(new_id, 1, &mm);
                                }
                            }
                            GLOBAL_WLEGL => {
                                println!("[wl-comp] bind android_wlegl -> {} (GPU zero-copy)", new_id);
                                self.objects.insert(new_id, ObjKind::Wlegl);
                            }
                            _ => {}
                        }
                    }
                }
            }
            (ObjKind::Wlegl, 0) if p.len() >= 12 => self.wlegl_create_handle(p),
            (ObjKind::Wlegl, 1) if p.len() >= 28 => self.wlegl_create_buffer(p),
            (ObjKind::WleglHandle, 0) => self.wlegl_add_fd(obj),
            (ObjKind::WleglHandle, 1) => {
                self.wlegl_handles.remove(&obj);
                self.objects.remove(&obj);
                self.send_delete_id(obj);
            }
            // wl_compositor::create_surface(id)
            (ObjKind::Compositor, 0) if p.len() >= 4 => {
                let id = r_u32(p, 0);
                self.objects.insert(id, ObjKind::Surface);
                self.surfaces.insert(id, Surface::default());
            }
            // wl_compositor::create_region(id)
            (ObjKind::Compositor, 1) if p.len() >= 4 => {
                let id = r_u32(p, 0);
                self.objects.insert(id, ObjKind::Region);
            }
            // wl_subcompositor::get_subsurface(id, surface, parent)
            (ObjKind::Subcompositor, 1) if p.len() >= 12 => {
                let id = r_u32(p, 0);
                let surf = r_u32(p, 4);
                let parent = r_u32(p, 8);
                self.objects.insert(id, ObjKind::Subsurface);
                self.subsurface_to_wl.insert(id, surf);
                if !self.sub_order.contains(&surf) {
                    self.sub_order.push(surf);
                }
                if let Some(s) = self.surfaces.get_mut(&surf) {
                    s.parent_surface = Some(parent);
                }
            }
            // wl_subsurface::destroy
            (ObjKind::Subsurface, 0) => {
                if let Some(surf) = self.subsurface_to_wl.remove(&obj) {
                    self.sub_order.retain(|&x| x != surf);
                    if let Some(s) = self.surfaces.get_mut(&surf) {
                        s.parent_surface = None;
                    }
                }
                self.objects.remove(&obj);
                self.send_delete_id(obj);
            }
            // wl_subsurface::set_position(x, y)
            (ObjKind::Subsurface, 1) if p.len() >= 8 => {
                let x = r_i32(p, 0);
                let y = r_i32(p, 4);
                if let Some(&surf) = self.subsurface_to_wl.get(&obj) {
                    if let Some(s) = self.surfaces.get_mut(&surf) {
                        s.sub_x = x;
                        s.sub_y = y;
                    }
                }
            }
            // wl_subsurface::place_above(sibling)
            (ObjKind::Subsurface, 2) if p.len() >= 4 => {
                let sibling = r_u32(p, 0);
                if let Some(&surf) = self.subsurface_to_wl.get(&obj) {
                    self.sub_order.retain(|&x| x != surf);
                    if let Some(pos) = self.sub_order.iter().position(|&x| x == sibling) {
                        self.sub_order.insert(pos + 1, surf);
                    } else {
                        self.sub_order.push(surf);
                    }
                }
            }
            // wl_subsurface::place_below(sibling)
            (ObjKind::Subsurface, 3) if p.len() >= 4 => {
                let sibling = r_u32(p, 0);
                if let Some(&surf) = self.subsurface_to_wl.get(&obj) {
                    self.sub_order.retain(|&x| x != surf);
                    if let Some(pos) = self.sub_order.iter().position(|&x| x == sibling) {
                        self.sub_order.insert(pos, surf);
                    } else {
                        self.sub_order.insert(0, surf);
                    }
                }
            }
            // wl_shm::create_pool(id, size) + fd
            (ObjKind::Shm, 0) if p.len() >= 8 => {
                let id = r_u32(p, 0);
                let size = r_i32(p, 4).max(0) as usize;
                let fd = if !self.rx_fds.is_empty() {
                    self.rx_fds.remove(0)
                } else {
                    -1
                };
                let ptr = if fd >= 0 && size > 0 {
                    let mapped = unsafe { mmap(ptr::null_mut(), size, PROT_READ, MAP_SHARED, fd, 0) };
                    if mapped == (-1isize as *mut c_void) {
                        ptr::null_mut()
                    } else {
                        mapped as *mut u8
                    }
                } else {
                    ptr::null_mut()
                };
                self.objects.insert(id, ObjKind::ShmPool);
                self.pools.insert(id, Arc::new(ShmPool { fd, ptr, size }));
            }
            // wl_shm_pool::create_buffer(id, offset, width, height, stride, format)
            (ObjKind::ShmPool, 0) if p.len() >= 24 => {
                let id = r_u32(p, 0);
                let offset = r_i32(p, 4).max(0) as usize;
                let width = r_i32(p, 8);
                let height = r_i32(p, 12);
                let stride = r_i32(p, 16).max(0) as usize;
                let format = r_u32(p, 20);
                if let Some(pool) = self.pools.get(&obj).cloned() {
                    self.objects.insert(id, ObjKind::Buffer);
                    self.buffers.insert(
                        id,
                        ShmBuffer {
                            pool,
                            offset,
                            width,
                            height,
                            stride,
                            format,
                            is_dmabuf: false,
                            handle: None,
                        },
                    );
                }
            }
            // wl_shm_pool::destroy (buffer yang sudah dibuat tetap memegang Arc<ShmPool> sesuai spec Wayland)
            (ObjKind::ShmPool, 1) => {
                self.pools.remove(&obj);
                self.objects.remove(&obj);
                self.send_delete_id(obj);
            }
            // wl_shm_pool::resize(new_size)
            (ObjKind::ShmPool, 2) if p.len() >= 4 => {
                let new_size = r_i32(p, 0).max(0) as usize;
                if let Some(old_pool) = self.pools.get(&obj).cloned() {
                    if old_pool.fd >= 0 && new_size > 0 {
                        let dup_fd = unsafe { libc_dup(old_pool.fd) };
                        if dup_fd >= 0 {
                            let mapped = unsafe { mmap(ptr::null_mut(), new_size, PROT_READ, MAP_SHARED, dup_fd, 0) };
                            let ptr = if mapped == (-1isize as *mut c_void) {
                                ptr::null_mut()
                            } else {
                                mapped as *mut u8
                            };
                            self.pools.insert(obj, Arc::new(ShmPool { fd: dup_fd, ptr, size: new_size }));
                        }
                    }
                }
            }
            // zwp_linux_dmabuf_v1::destroy
            (ObjKind::LinuxDmabuf, 0) => {
                self.objects.remove(&obj);
                self.send_delete_id(obj);
            }
            // zwp_linux_dmabuf_v1::create_params(params_id)
            (ObjKind::LinuxDmabuf, 1) if p.len() >= 4 => {
                let pid = r_u32(p, 0);
                self.objects.insert(pid, ObjKind::DmabufParams);
                self.dmabuf_params.insert(pid, DmabufParamsState::default());
            }
            // zwp_linux_buffer_params_v1::destroy
            (ObjKind::DmabufParams, 0) => {
                self.dmabuf_params.remove(&obj);
                self.objects.remove(&obj);
                self.send_delete_id(obj);
            }
            // zwp_linux_buffer_params_v1::add(fd, plane_idx, offset, stride, mod_hi, mod_lo)
            (ObjKind::DmabufParams, 1) if p.len() >= 20 => {
                let plane_idx = r_u32(p, 0);
                let offset = r_u32(p, 4) as usize;
                let stride = r_u32(p, 8) as usize;
                let fd = if !self.rx_fds.is_empty() {
                    self.rx_fds.remove(0)
                } else {
                    -1
                };
                if plane_idx == 0 {
                    if let Some(st) = self.dmabuf_params.get_mut(&obj) {
                        if let Some(old) = st.fd.replace(fd) {
                            if old >= 0 {
                                unsafe { close(old) };
                            }
                        }
                        st.offset = offset;
                        st.stride = stride;
                    } else if fd >= 0 {
                        unsafe { close(fd) };
                    }
                } else if fd >= 0 {
                    unsafe { close(fd) };
                }
            }
            // zwp_linux_buffer_params_v1::create(width, height, format, flags)
            (ObjKind::DmabufParams, 2) if p.len() >= 16 => {
                let width = r_i32(p, 0);
                let height = r_i32(p, 4);
                let format = r_u32(p, 8);
                let new_id = 0xFF00_0000u32.wrapping_add(self.link().alloc_serial());
                if self.finalize_dmabuf(obj, new_id, width, height, format) {
                    self.send_event(obj, 0, &new_id.to_ne_bytes()); // created(buffer)
                } else {
                    self.send_event(obj, 1, &[]); // failed
                }
            }
            // zwp_linux_buffer_params_v1::create_immed(buffer_id, width, height, format, flags)
            (ObjKind::DmabufParams, 3) if p.len() >= 20 => {
                let buf_id = r_u32(p, 0);
                let width = r_i32(p, 4);
                let height = r_i32(p, 8);
                let format = r_u32(p, 12);
                let _ = self.finalize_dmabuf(obj, buf_id, width, height, format);
            }
            // wl_buffer::destroy
            (ObjKind::Buffer, 0) => {
                self.pending_releases.retain(|&id| id != obj);
                self.buffers.remove(&obj);
                self.objects.remove(&obj);
                self.send_delete_id(obj);
            }
            // wl_surface::destroy
            (ObjKind::Surface, 0) => {
                self.surfaces.remove(&obj);
                if self.active_toplevel == Some(obj) {
                    self.active_toplevel = None;
                }
                {
                    let mut link = self.link();
                    if link.pointer_entered == Some(obj) {
                        link.pointer_entered = None;
                    }
                    if link.keyboard_entered == Some(obj) {
                        link.keyboard_entered = None;
                    }
                }
                self.objects.remove(&obj);
                self.send_delete_id(obj);
                return true;
            }
            // wl_surface::attach(buffer, x, y)
            (ObjKind::Surface, 1) if p.len() >= 12 => {
                let buf = r_u32(p, 0);
                if let Some(s) = self.surfaces.get_mut(&obj) {
                    s.pending_buf = if buf == 0 { None } else { Some(buf) };
                }
            }
            // wl_surface::damage(x, y, width, height) & wl_surface::damage_buffer(x, y, width, height)
            (ObjKind::Surface, 2 | 9) if p.len() >= 16 => {
                let dy = r_i32(p, 4);
                let dh = r_i32(p, 12);
                if dh > 0 {
                    if let Some(s) = self.surfaces.get_mut(&obj) {
                        let y0 = dy.max(0);
                        let y1 = dy.saturating_add(dh);
                        s.pending_damage_y = match s.pending_damage_y {
                            Some((a, b)) => Some((a.min(y0), b.max(y1))),
                            None => Some((y0, y1)),
                        };
                    }
                }
            }
            // wl_surface::frame(callback)
            (ObjKind::Surface, 3) if p.len() >= 4 => {
                let cb = r_u32(p, 0);
                self.objects.insert(cb, ObjKind::Callback);
                if let Some(s) = self.surfaces.get_mut(&obj) {
                    s.pending_cb = Some(cb);
                }
            }
            // wl_surface::commit
            (ObjKind::Surface, 6) => {
                let (prev_buf, new_buf, cb, is_top, parent_surf) =
                    if let Some(s) = self.surfaces.get_mut(&obj) {
                        let prev = s.committed_buf;
                        s.committed_buf = s.pending_buf;
                        let dmg = s.pending_damage_y.take();
                        // Jika buffer berubah untuk pertama kali, paksa full blit.
                        s.committed_damage_y = if prev.is_none() { None } else { dmg };
                        let cb = s.pending_cb.take();
                        self.pending_feedbacks.append(&mut s.pending_feedbacks);
                        (prev, s.committed_buf, cb, s.is_toplevel, s.parent_surface)
                    } else {
                        (None, None, None, false, None)
                    };
                // Kunci toplevel aktif hanya saat surface nyata (>1x1) commit di bawahnya agar multi-app tidak flicker.
                if let Some(bid) = new_buf {
                    if let Some(b) = self.buffers.get(&bid) {
                        if b.width > 1 && b.height > 1 {
                            if is_top {
                                self.active_toplevel = Some(obj);
                            } else if let Some(p) = parent_surf {
                                if self.surfaces.get(&p).map_or(false, |ps| ps.is_toplevel) {
                                    self.active_toplevel = Some(p);
                                }
                            }
                        }
                    }
                } else if is_top {
                    self.active_toplevel = Some(obj);
                }
                // Tunda wl_buffer.release & frame.done sampai SETELAH blit + present selesai
                // (pacing 60 Hz yang benar & mencegah buffer ditimpa saat sedang dibaca).
                if let Some(old) = prev_buf {
                    if Some(old) != new_buf {
                        self.pending_releases.push(old);
                    }
                }
                if let Some(cb_id) = cb {
                    self.pending_frame_cbs.push(cb_id);
                }
                if !self.logged_first_frame {
                    if let Some(bid) = new_buf {
                        if let Some(b) = self.buffers.get(&bid) {
                            if b.width > 1 && b.height > 1 {
                                self.logged_first_frame = true;
                                println!("[wl-comp] first Android frame: {}x{} fmt=0x{:x} subs={}", b.width, b.height, b.format, self.sub_order.len());
                            }
                        }
                    }
                }
                return true;
            }
            // xdg_wm_base::get_xdg_surface(id, surface)
            (ObjKind::XdgWmBase, 2) if p.len() >= 8 => {
                let xdg_id = r_u32(p, 0);
                let wl_id = r_u32(p, 4);
                self.objects.insert(xdg_id, ObjKind::XdgSurface);
                self.xdg_surface_to_wl.insert(xdg_id, wl_id);
            }
            // xdg_wm_base::pong(serial)
            (ObjKind::XdgWmBase, 3) => {}
            // xdg_surface::destroy
            (ObjKind::XdgSurface, 0) => {
                if let Some(wl) = self.xdg_surface_to_wl.remove(&obj) {
                    if let Some(s) = self.surfaces.get_mut(&wl) {
                        s.is_toplevel = false;
                    }
                }
                self.objects.remove(&obj);
                self.send_delete_id(obj);
            }
            // xdg_surface::get_toplevel(id)
            (ObjKind::XdgSurface, 1) if p.len() >= 4 => {
                let top_id = r_u32(p, 0);
                println!("[wl-comp] get_toplevel id={} xdg={} -> configure {}x{}", top_id, obj, out_w, out_h);
                self.objects.insert(top_id, ObjKind::XdgToplevel);
                self.xdg_toplevel_to_xdg.insert(top_id, obj);
                if let Some(&wl) = self.xdg_surface_to_wl.get(&obj) {
                    if let Some(s) = self.surfaces.get_mut(&wl) {
                        s.is_toplevel = true;
                    }
                }
                // Kirim xdg_toplevel.configure(w, h, states=[activated(4), fullscreen(2)])
                let mut tc = Vec::new();
                tc.extend_from_slice(&out_w.to_ne_bytes());
                tc.extend_from_slice(&out_h.to_ne_bytes());
                tc.extend_from_slice(&8u32.to_ne_bytes()); // array size = 2 * u32
                tc.extend_from_slice(&2u32.to_ne_bytes()); // fullscreen
                tc.extend_from_slice(&4u32.to_ne_bytes()); // activated
                self.send_event(top_id, 0, &tc);

                let serial = self.link().alloc_serial();
                self.send_event(obj, 0, &serial.to_ne_bytes()); // xdg_surface.configure
            }
            // xdg_toplevel::destroy
            (ObjKind::XdgToplevel, 0) => {
                self.xdg_toplevel_to_xdg.remove(&obj);
                self.objects.remove(&obj);
                self.send_delete_id(obj);
            }
            // wl_seat::get_pointer / get_keyboard / get_touch
            (ObjKind::Seat, 0) if p.len() >= 4 => {
                let id = r_u32(p, 0);
                self.objects.insert(id, ObjKind::Pointer);
                self.link().pointer_ids.push(id);
            }
            (ObjKind::Seat, 1) if p.len() >= 4 => {
                let id = r_u32(p, 0);
                self.objects.insert(id, ObjKind::Keyboard);
                self.link().keyboard_ids.push(id);
            }
            (ObjKind::Seat, 2) if p.len() >= 4 => {
                let id = r_u32(p, 0);
                self.objects.insert(id, ObjKind::Touch);
                self.link().touch_ids.push(id);
            }
            // wp_presentation::destroy()
            (ObjKind::Presentation, 0) => {
                self.objects.remove(&obj);
            }
            // wp_presentation::feedback(surface, callback)
            (ObjKind::Presentation, 1) if p.len() >= 8 => {
                let surf = r_u32(p, 0);
                let fb_id = r_u32(p, 4);
                self.objects.insert(fb_id, ObjKind::PresentationFeedback);
                if let Some(s) = self.surfaces.get_mut(&surf) {
                    s.pending_feedbacks.push(fb_id);
                } else {
                    self.pending_feedbacks.push(fb_id);
                }
            }
            // Destroy requests for regions/pointer/touch/keyboard
            (ObjKind::Region, 0)
            | (ObjKind::Pointer, 2)
            | (ObjKind::Keyboard, 0)
            | (ObjKind::Touch, 0) => {
                {
                    let mut link = self.link();
                    link.pointer_ids.retain(|&x| x != obj);
                    link.keyboard_ids.retain(|&x| x != obj);
                    link.touch_ids.retain(|&x| x != obj);
                }
                self.objects.remove(&obj);
                self.send_delete_id(obj);
            }
            _ => {}
        }
        false
    }
}
