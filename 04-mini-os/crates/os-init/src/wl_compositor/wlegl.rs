//! `android_wlegl`: HWC Android menyerahkan native handle gralloc (fd ION + int) apa adanya,
//! sehingga frame GPU tidak perlu disalin CPU ke `wl_shm`.

use std::os::raw::c_void;
use std::os::unix::io::RawFd;
use std::ptr;
use std::sync::Arc;

use super::buffer::{ShmBuffer, ShmPool};
use super::client::{Client, ObjKind};
use super::wire::*;

const HAL_RGBA_8888: u32 = 1;
const HAL_RGBX_8888: u32 = 2;
const HAL_BGRA_8888: u32 = 5;

#[derive(Default)]
pub(super) struct WleglHandle {
    num_fds: usize,
    ints: Vec<i32>,
    fds: Vec<RawFd>,
}

impl Drop for WleglHandle {
    fn drop(&mut self) {
        for &fd in &self.fds {
            unsafe { close(fd) };
        }
    }
}

impl Client {
    /// android_wlegl::create_handle(id, num_fds, ints)
    pub(super) fn wlegl_create_handle(&mut self, p: &[u8]) {
        let id = r_u32(p, 0);
        let num_fds = r_i32(p, 4).clamp(0, 16) as usize;
        let len = (r_u32(p, 8) as usize).min(p.len().saturating_sub(12));
        let ints = p[12..12 + len].chunks_exact(4).map(|c| i32::from_ne_bytes(c.try_into().unwrap())).collect();
        self.objects.insert(id, ObjKind::WleglHandle);
        self.wlegl_handles.insert(id, WleglHandle { num_fds, ints, fds: Vec::new() });
    }

    /// android_wlegl_handle::add_fd(fd)
    pub(super) fn wlegl_add_fd(&mut self, id: u32) {
        if self.rx_fds.is_empty() {
            return;
        }
        let fd = self.rx_fds.remove(0);
        match self.wlegl_handles.get_mut(&id) {
            Some(h) if h.fds.len() < h.num_fds => h.fds.push(fd),
            _ => unsafe {
                close(fd);
            },
        }
    }

    /// android_wlegl::create_buffer(id, width, height, stride, format, usage, handle)
    pub(super) fn wlegl_create_buffer(&mut self, p: &[u8]) {
        let id = r_u32(p, 0);
        let width = r_i32(p, 4);
        let height = r_i32(p, 8);
        let stride = r_i32(p, 12).max(0) as usize * 4; // gralloc melaporkan stride dalam piksel
        let hal = r_u32(p, 16);
        self.objects.insert(id, ObjKind::Buffer);
        let Some(h) = self.wlegl_handles.get(&r_u32(p, 24)) else { return };
        let format = match hal {
            HAL_RGBA_8888 => WL_SHM_FORMAT_ABGR8888,
            HAL_RGBX_8888 => WL_SHM_FORMAT_XBGR8888,
            HAL_BGRA_8888 => WL_SHM_FORMAT_ARGB8888,
            _ => {
                println!("[wl-comp] wlegl: format HAL {hal} belum didukung");
                return;
            }
        };
        if !self.logged_first_frame {
            let info = format!("wlegl {width}x{height} stride={stride} hal={hal} fds={} ints={:?}\n", h.fds.len(), h.ints);
            print!("[wl-comp] {info}");
            let _ = std::fs::write("/run/os-wlegl.log", info);
        }
        if h.fds.is_empty() || width <= 0 || height <= 0 || stride < width as usize * 4 {
            return;
        }
        let size = stride * height as usize;
        // MediaTek gralloc.mt6785 mengirim beberapa FD (metadata/share_fd/ion); cari FD pertama
        // yang benar-benar dapat di-mmap sebesar `stride * height` (sama seperti gpu.c).
        let mut chosen = None;
        for (idx, &raw_fd) in h.fds.iter().enumerate() {
            let fd = unsafe { libc_dup(raw_fd) };
            if fd < 0 {
                continue;
            }
            let mapped = unsafe { mmap(ptr::null_mut(), size, PROT_READ, MAP_SHARED, fd, 0) };
            if mapped != (-1isize as *mut c_void) {
                if !self.logged_first_frame {
                    let _ = std::fs::write("/run/os-wlegl-fd.log", format!("picked fd[{idx}] size={size}\n"));
                }
                chosen = Some((fd, mapped));
                break;
            }
            unsafe { close(fd) };
        }
        let Some((fd, mapped)) = chosen else {
            println!("[wl-comp] wlegl: mmap gagal untuk semua {} fd: {}", h.fds.len(), std::io::Error::last_os_error());
            return;
        };
        let pool = Arc::new(ShmPool { fd, ptr: mapped as *mut u8, size });
        // Duplikasi seluruh FD asli + salin ints untuk import GPU AHardwareBuffer_createFromHandle.
        let mut nh_fds = Vec::with_capacity(h.fds.len());
        for &raw in &h.fds {
            let dfd = unsafe { libc_dup(raw) };
            if dfd >= 0 {
                nh_fds.push(dfd);
            }
        }
        let handle = if nh_fds.len() == h.fds.len() && nh_fds.len() <= 8 {
            Some(Arc::new(super::buffer::NativeHandle { fds: nh_fds, ints: h.ints.clone() }))
        } else {
            for dfd in nh_fds {
                unsafe { close(dfd) };
            }
            None
        };
        self.buffers.insert(id, ShmBuffer { pool, offset: 0, width, height, stride, format, is_dmabuf: true, handle });
    }
}
