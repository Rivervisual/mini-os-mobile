//! Manajemen buffer Wayland: `wl_shm` pool, `zwp_linux_dmabuf_v1`, dan blitting ke framebuffer.

use std::os::raw::c_void;
use std::os::unix::io::RawFd;
use std::ptr;
use std::sync::Arc;

use super::client::{Client, ObjKind};
use super::wire::*;

#[derive(Default)]
pub(super) struct DmabufParamsState {
    pub(super) fd: Option<RawFd>,
    pub(super) offset: usize,
    pub(super) stride: usize,
}

impl Drop for DmabufParamsState {
    fn drop(&mut self) {
        if let Some(fd) = self.fd.take() {
            if fd >= 0 {
                unsafe { close(fd) };
            }
        }
    }
}

pub(super) struct ShmPool {
    pub(super) fd: RawFd,
    pub(super) ptr: *mut u8,
    pub(super) size: usize,
}

unsafe impl Send for ShmPool {}
unsafe impl Sync for ShmPool {}

impl Drop for ShmPool {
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

/// Handle asli gralloc (`android_wlegl`) agar compositor GPU dapat melakukan
/// `AHardwareBuffer_createFromHandle` tanpa hardcode layout vendor.
pub struct NativeHandle {
    pub fds: Vec<RawFd>,
    pub ints: Vec<i32>,
}

impl Drop for NativeHandle {
    fn drop(&mut self) {
        for &fd in &self.fds {
            if fd >= 0 {
                unsafe { close(fd) };
            }
        }
    }
}

unsafe impl Send for NativeHandle {}
unsafe impl Sync for NativeHandle {}

#[derive(Clone)]
pub(super) struct ShmBuffer {
    pub(super) pool: Arc<ShmPool>,
    pub(super) offset: usize,
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) stride: usize,
    pub(super) format: u32,
    pub(super) is_dmabuf: bool,
    pub(super) handle: Option<Arc<NativeHandle>>,
}

impl Client {
    pub(super) fn finalize_dmabuf(&mut self, params_id: u32, buf_id: u32, width: i32, height: i32, format: u32) -> bool {
        let Some(st) = self.dmabuf_params.get_mut(&params_id) else {
            return false;
        };
        let Some(fd) = st.fd.take() else {
            return false;
        };
        if fd < 0 || width <= 0 || height <= 0 || st.stride < (width as usize) * 4 {
            if fd >= 0 {
                unsafe { close(fd) };
            }
            return false;
        }
        let size = st.offset.saturating_add(st.stride.saturating_mul(height as usize));
        let mapped = unsafe { mmap(ptr::null_mut(), size, PROT_READ, MAP_SHARED, fd, 0) };
        if mapped == (-1isize as *mut c_void) {
            let err = std::io::Error::last_os_error();
            println!("[wl-comp] dmabuf mmap FAILED ({}x{} stride={} fmt=0x{:x}): {}", width, height, st.stride, format, err);
            unsafe { close(fd) };
            return false;
        }
        if !self.logged_first_frame {
            println!("[wl-comp] dmabuf mmap OK ({}x{} stride={} fmt=0x{:x})", width, height, st.stride, format);
        }
        let pool = Arc::new(ShmPool {
            fd,
            ptr: mapped as *mut u8,
            size,
        });
        self.objects.insert(buf_id, ObjKind::Buffer);
        self.buffers.insert(
            buf_id,
            ShmBuffer {
                pool,
                offset: st.offset,
                width,
                height,
                stride: st.stride,
                format,
                is_dmabuf: true,
                handle: None,
            },
        );
        true
    }

    pub(super) fn blit_buffer(
        &self,
        buf_id: u32,
        off_x: i32,
        off_y: i32,
        dst: &mut [u32],
        dst_w: i32,
        dst_h: i32,
        opaque_base: bool,
        clip_y: Option<(i32, i32)>,
    ) -> Option<(usize, usize)> {
        let buf = self.buffers.get(&buf_id)?;
        let pool = &buf.pool;
        if pool.ptr.is_null() || buf.width <= 0 || buf.height <= 0 || buf.stride < (buf.width as usize) * 4 {
            return None;
        }
        let needed = buf.offset.saturating_add(buf.stride.saturating_mul(buf.height as usize));
        if needed > pool.size {
            return None;
        }
        let swap_rb = buf.format == WL_SHM_FORMAT_ABGR8888 || buf.format == WL_SHM_FORMAT_XBGR8888;
        let has_alpha = !opaque_base
            && (buf.format == WL_SHM_FORMAT_ARGB8888
                || buf.format == DRM_FORMAT_ARGB8888
                || buf.format == WL_SHM_FORMAT_ABGR8888);
        if buf.is_dmabuf && pool.fd >= 0 {
            let sync = DmaBufSync { flags: DMA_BUF_SYNC_START | DMA_BUF_SYNC_READ };
            unsafe { ioctl(pool.fd, DMA_BUF_IOCTL_SYNC, &sync as *const DmaBufSync) };
        }
        let mut start_y = (-off_y).max(0);
        let mut max_y = buf.height.min(dst_h - off_y);
        if buf.width > dst_w && off_x == 0 && dst_w > 0 {
            let vp_h = (dst_h - off_y).max(1);
            let scaled_h = ((buf.height as i64 * dst_w as i64) / buf.width as i64) as i32;
            let draw_h = scaled_h.clamp(1, vp_h);
            for dy_rel in 0..draw_h {
                let dy = (off_y + dy_rel) as usize;
                let sy = ((dy_rel as i64 * buf.height as i64) / draw_h as i64)
                    .clamp(0, (buf.height - 1) as i64) as usize;
                let src_row = unsafe {
                    let row_ptr = pool.ptr.add(buf.offset + sy * buf.stride) as *const u32;
                    std::slice::from_raw_parts(row_ptr, buf.width as usize)
                };
                let dst_row = &mut dst[dy * (dst_w as usize)..(dy + 1) * (dst_w as usize)];
                for dx in 0..dst_w as usize {
                    let sx = (dx * buf.width as usize) / dst_w as usize;
                    let raw = src_row[sx];
                    if !has_alpha {
                        dst_row[dx] = if !swap_rb {
                            0xFF00_0000 | (raw & 0x00FF_FFFF)
                        } else {
                            0xFF00_0000
                                | ((raw & 0x0000_00FF) << 16)
                                | (raw & 0x0000_FF00)
                                | ((raw >> 16) & 0x0000_00FF)
                        };
                    } else {
                        let a = (raw >> 24) & 0xFF;
                        if a == 0 {
                            continue;
                        }
                        let (sr, sg, sb) = if !swap_rb {
                            ((raw >> 16) & 0xFF, (raw >> 8) & 0xFF, raw & 0xFF)
                        } else {
                            (raw & 0xFF, (raw >> 8) & 0xFF, (raw >> 16) & 0xFF)
                        };
                        if a == 255 {
                            dst_row[dx] = 0xFF00_0000 | (sr << 16) | (sg << 8) | sb;
                        } else {
                            let dp = dst_row[dx];
                            let dr = (dp >> 16) & 0xFF;
                            let dg = (dp >> 8) & 0xFF;
                            let db = dp & 0xFF;
                            let inv = 255 - a;
                            let tr = dr * inv + 128;
                            let tg = dg * inv + 128;
                            let tb = db * inv + 128;
                            let r = (sr + ((tr + (tr >> 8)) >> 8)).min(255);
                            let g = (sg + ((tg + (tg >> 8)) >> 8)).min(255);
                            let b = (sb + ((tb + (tb >> 8)) >> 8)).min(255);
                            dst_row[dx] = 0xFF00_0000 | (r << 16) | (g << 8) | b;
                        }
                    }
                }
            }
            if buf.is_dmabuf && pool.fd >= 0 {
                let sync = DmaBufSync { flags: DMA_BUF_SYNC_END | DMA_BUF_SYNC_READ };
                unsafe { ioctl(pool.fd, DMA_BUF_IOCTL_SYNC, &sync as *const DmaBufSync) };
            }
            return Some((off_y.max(0) as usize, (off_y.max(0) + draw_h) as usize));
        }
        if let Some((cy0, cy1)) = clip_y {
            start_y = start_y.max(cy0);
            max_y = max_y.min(cy1);
        }
        let max_x = buf.width.min(dst_w - off_x);
        if max_x <= 0 || max_y <= start_y {
            return None;
        }
        let start_x = (-off_x).max(0);
        let span = (max_x - start_x) as usize;
        let d0 = (off_x + start_x) as usize;
        let s0 = start_x as usize;

        for sy in start_y..max_y {
            let dy = (off_y + sy) as usize;
            let src_row = unsafe {
                let row_ptr = pool.ptr.add(buf.offset + (sy as usize) * buf.stride) as *const u32;
                std::slice::from_raw_parts(row_ptr, buf.width as usize)
            };
            let dst_row = &mut dst[dy * (dst_w as usize)..(dy + 1) * (dst_w as usize)];
            if !has_alpha && !swap_rb {
                // Fast-path 1: memcpy baris langsung (XRGB/ARGB opaque).
                dst_row[d0..d0 + span].copy_from_slice(&src_row[s0..s0 + span]);
                continue;
            }
            if !has_alpha && swap_rb {
                // Fast-path 2: 64-bit (2 piksel/iterasi) RGBA/ABGR -> ARGB tanpa cabang alpha.
                let s_slice = &src_row[s0..s0 + span];
                let d_slice = &mut dst_row[d0..d0 + span];
                let pairs = span / 2;
                let s64 = s_slice.as_ptr() as *const u64;
                let d64 = d_slice.as_mut_ptr() as *mut u64;
                for i in 0..pairs {
                    let v = unsafe { s64.add(i).read_unaligned() };
                    let swapped = 0xFF00_0000_FF00_0000u64
                        | ((v & 0x0000_00FF_0000_00FFu64) << 16)
                        | (v & 0x0000_FF00_0000_FF00u64)
                        | ((v >> 16) & 0x0000_00FF_0000_00FFu64);
                    unsafe { d64.add(i).write_unaligned(swapped) };
                }
                if span % 2 == 1 {
                    let raw = s_slice[span - 1];
                    d_slice[span - 1] = 0xFF00_0000
                        | ((raw & 0x0000_00FF) << 16)
                        | (raw & 0x0000_FF00)
                        | ((raw >> 16) & 0x0000_00FF);
                }
                continue;
            }
            for sx in start_x..max_x {
                let raw = src_row[sx as usize];
                let a = if has_alpha { (raw >> 24) & 0xFF } else { 0xFF };
                if a == 0 {
                    continue;
                }
                let (sr, sg, sb) = if !swap_rb {
                    ((raw >> 16) & 0xFF, (raw >> 8) & 0xFF, raw & 0xFF)
                } else {
                    (raw & 0xFF, (raw >> 8) & 0xFF, (raw >> 16) & 0xFF)
                };
                let di = (off_x + sx) as usize;
                if a == 255 {
                    dst_row[di] = 0xFF00_0000 | (sr << 16) | (sg << 8) | sb;
                } else {
                    let dp = dst_row[di];
                    let dr = (dp >> 16) & 0xFF;
                    let dg = (dp >> 8) & 0xFF;
                    let db = dp & 0xFF;
                    let inv = 255 - a;
                    // Wayland wl_shm memakai premultiplied alpha; fast div255 tanpa udiv.
                    let tr = dr * inv + 128;
                    let tg = dg * inv + 128;
                    let tb = db * inv + 128;
                    let r = (sr + ((tr + (tr >> 8)) >> 8)).min(255);
                    let g = (sg + ((tg + (tg >> 8)) >> 8)).min(255);
                    let b = (sb + ((tb + (tb >> 8)) >> 8)).min(255);
                    dst_row[di] = 0xFF00_0000 | (r << 16) | (g << 8) | b;
                }
            }
        }
        if buf.is_dmabuf && pool.fd >= 0 {
            let sync = DmaBufSync { flags: DMA_BUF_SYNC_END | DMA_BUF_SYNC_READ };
            unsafe { ioctl(pool.fd, DMA_BUF_IOCTL_SYNC, &sync as *const DmaBufSync) };
        }
        Some(((off_y + start_y) as usize, (off_y + max_y) as usize))
    }
}
