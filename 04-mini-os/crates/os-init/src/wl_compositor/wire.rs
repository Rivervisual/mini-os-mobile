//! Konstanta protokol Wayland/DRM, binding libc FFI, dan helper wire-format.

use std::os::raw::{c_char, c_int, c_ulong, c_void};

pub(super) const PROT_READ: c_int = 1;
pub(super) const MAP_SHARED: c_int = 1;
pub(super) const SOL_SOCKET: c_int = 1;
pub(super) const SCM_RIGHTS: c_int = 1;
pub(super) const MSG_DONTWAIT: c_int = 0x40;
pub(super) const MSG_NOSIGNAL: c_int = 0x4000;
pub(super) const POLLIN: i16 = 0x0001;
pub(super) const POLLOUT: i16 = 0x0004;

pub(super) const WL_SHM_FORMAT_ARGB8888: u32 = 0;
pub(super) const WL_SHM_FORMAT_XRGB8888: u32 = 1;
// DRM FourCC formats (dipakai zwp_linux_dmabuf_v1 & Android gralloc)
pub(super) const DRM_FORMAT_ARGB8888: u32 = 0x34325241;
pub(super) const DRM_FORMAT_XRGB8888: u32 = 0x34325258;
pub(super) const WL_SHM_FORMAT_ABGR8888: u32 = 0x34324241;
pub(super) const WL_SHM_FORMAT_XBGR8888: u32 = 0x34324258;

// Linux DMA-BUF cache coherency ioctl (penting untuk ARM64 Adreno 505 / ION)
pub(super) const DMA_BUF_IOCTL_SYNC: c_ulong = 0x4008_6200;
pub(super) const DMA_BUF_SYNC_READ: u64 = 1;
pub(super) const DMA_BUF_SYNC_START: u64 = 0;
pub(super) const DMA_BUF_SYNC_END: u64 = 1 << 2;

pub(super) const GLOBAL_COMPOSITOR: u32 = 1;
pub(super) const GLOBAL_SHM: u32 = 2;
pub(super) const GLOBAL_XDG_WM_BASE: u32 = 3;
pub(super) const GLOBAL_SEAT: u32 = 4;
pub(super) const GLOBAL_OUTPUT: u32 = 5;
pub(super) const GLOBAL_SUBCOMPOSITOR: u32 = 6;
pub(super) const GLOBAL_DMABUF: u32 = 7;
pub(super) const GLOBAL_WLEGL: u32 = 8;
pub(super) const GLOBAL_PRESENTATION: u32 = 9;
pub(super) const CLOCK_MONOTONIC: c_int = 1;
pub(super) const PANEL_REFRESH_NS: u32 = 16_666_666; // 60 Hz
pub(super) const WP_PRESENT_KIND_VSYNC_HW: u32 = 0x1 | 0x2; // VSYNC | HW_CLOCK

#[repr(C)]
pub(super) struct TimeSpec {
    pub(super) tv_sec: i64,
    pub(super) tv_nsec: i64,
}

#[repr(C)]
pub(super) struct IoVec {
    pub(super) iov_base: *mut c_void,
    pub(super) iov_len: usize,
}

#[repr(C)]
pub(super) struct MsgHdr {
    pub(super) msg_name: *mut c_void,
    pub(super) msg_namelen: u32,
    pub(super) msg_iov: *mut IoVec,
    pub(super) msg_iovlen: usize,
    pub(super) msg_control: *mut c_void,
    pub(super) msg_controllen: usize,
    pub(super) msg_flags: c_int,
}

#[repr(C)]
pub(super) struct CMsgHdr {
    pub(super) cmsg_len: usize,
    pub(super) cmsg_level: c_int,
    pub(super) cmsg_type: c_int,
}

extern "C" {
    pub(super) fn recvmsg(sockfd: c_int, msg: *mut MsgHdr, flags: c_int) -> isize;
    pub(super) fn send(sockfd: c_int, buf: *const c_void, len: usize, flags: c_int) -> isize;
    pub(super) fn close(fd: c_int) -> c_int;
    #[link_name = "dup"]
    pub(super) fn libc_dup(fd: c_int) -> c_int;
    pub(super) fn mmap(
        addr: *mut c_void,
        length: usize,
        prot: c_int,
        flags: c_int,
        fd: c_int,
        offset: isize,
    ) -> *mut c_void;
    pub(super) fn munmap(addr: *mut c_void, length: usize) -> c_int;
    pub(super) fn chmod(path: *const c_char, mode: u32) -> c_int;
    pub(super) fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    pub(super) fn clock_gettime(clk_id: c_int, tp: *mut TimeSpec) -> c_int;
}

/// Jam semua event Wayland dan evdev: CLOCK_MONOTONIC, dalam mikrodetik.
pub fn now_us() -> u64 {
    let mut ts = TimeSpec { tv_sec: 0, tv_nsec: 0 };
    unsafe { clock_gettime(CLOCK_MONOTONIC, &mut ts) };
    ts.tv_sec as u64 * 1_000_000 + ts.tv_nsec as u64 / 1000
}

pub(super) fn now_ms() -> u32 {
    (now_us() / 1000) as u32
}

#[repr(C)]
pub(super) struct DmaBufSync {
    pub(super) flags: u64,
}

pub(super) fn r_u32(b: &[u8], off: usize) -> u32 {
    if off + 4 <= b.len() {
        u32::from_ne_bytes(b[off..off + 4].try_into().unwrap())
    } else {
        0
    }
}

pub(super) fn r_i32(b: &[u8], off: usize) -> i32 {
    if off + 4 <= b.len() {
        i32::from_ne_bytes(b[off..off + 4].try_into().unwrap())
    } else {
        0
    }
}

pub(super) fn push_wl_str(out: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    let len = (bytes.len() + 1) as u32;
    out.extend_from_slice(&len.to_ne_bytes());
    out.extend_from_slice(bytes);
    out.push(0);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

pub(super) fn r_wl_str(b: &[u8], off: usize) -> Option<(String, usize)> {
    if off + 4 > b.len() {
        return None;
    }
    let len = r_u32(b, off) as usize;
    let start = off + 4;
    if len == 0 || start + len > b.len() {
        return None;
    }
    let s = String::from_utf8_lossy(&b[start..start + len - 1]).into_owned();
    let padded = (len + 3) & !3;
    Some((s, start + padded))
}
