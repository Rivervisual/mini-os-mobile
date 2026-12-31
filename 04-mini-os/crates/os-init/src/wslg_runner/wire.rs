//! Konstanta syscall/Wayland, struct ABI C, dan helper encoding wire protocol.

use std::os::raw::{c_int, c_long, c_void};

pub(super) const DEFAULT_OS_W: i32 = 720;
pub(super) const DEFAULT_OS_H: i32 = 1280;
pub(super) const INIT_WIN_W: i32 = 450;
pub(super) const INIT_WIN_H: i32 = 832;
pub(super) const MIN_WIN_W: i32 = 270;
pub(super) const MIN_WIN_H: i32 = 512;
pub(super) const TITLE_H: i32 = 32;
pub(super) const BTN_W: i32 = 46;
pub(super) const EDGE_PAD: i32 = 6;
pub(super) const NAV_H: i32 = 84;
pub(super) const STATUS_H: i32 = 48;
pub(super) const BTN_LEFT: u32 = 0x110;
pub(super) const KEY_HOME: u32 = 102;
pub(super) const KEY_LEFTMETA: u32 = 125;
pub(super) const KEY_F1: u32 = 59;

pub(super) const PROT_READ: c_int = 1;
pub(super) const PROT_WRITE: c_int = 2;
pub(super) const MAP_SHARED: c_int = 1;
pub(super) const SOL_SOCKET: c_int = 1;
pub(super) const SCM_RIGHTS: c_int = 1;
pub(super) const MSG_DONTWAIT: c_int = 0x40;
pub(super) const MSG_NOSIGNAL: c_int = 0x4000;
pub(super) const POLLIN: i16 = 0x0001;
pub(super) const SYS_MEMFD_CREATE: c_long = 319; // x86_64 Linux
pub(super) const SYS_SENDMSG: c_long = 46; // x86_64 Linux
pub(super) const WL_SHM_FORMAT_XRGB8888: u32 = 1;

#[repr(C)]
pub(super) struct IoVec {
    pub(super) iov_base: *mut c_void,
    pub(super) iov_len: usize,
}

#[repr(C)]
pub(super) struct KernelMsgHdr {
    pub(super) msg_name: *mut c_void,
    pub(super) msg_namelen: u32,
    pub(super) _pad1: u32,
    pub(super) msg_iov: *mut IoVec,
    pub(super) msg_iovlen: usize,
    pub(super) msg_control: *mut c_void,
    pub(super) msg_controllen: usize,
    pub(super) msg_flags: c_int,
}

#[repr(C)]
pub(super) struct MsgHdr {
    pub(super) msg_name: *mut c_void,
    pub(super) msg_namelen: u32,
    pub(super) _pad1: u32,
    pub(super) msg_iov: *mut IoVec,
    pub(super) msg_iovlen: c_int,
    pub(super) _pad2: c_int,
    pub(super) msg_control: *mut c_void,
    pub(super) msg_controllen: u32,
    pub(super) _pad3: u32,
    pub(super) msg_flags: c_int,
}

#[repr(C)]
pub(super) struct CMsgHdr {
    pub(super) cmsg_len: usize,
    pub(super) cmsg_level: c_int,
    pub(super) cmsg_type: c_int,
}

#[repr(C)]
pub(super) struct PollFd {
    pub(super) fd: c_int,
    pub(super) events: i16,
    pub(super) revents: i16,
}

extern "C" {
    pub(super) fn syscall(num: c_long, ...) -> c_long;
    pub(super) fn ftruncate(fd: c_int, length: i64) -> c_int;
    pub(super) fn mmap(
        addr: *mut c_void,
        length: usize,
        prot: c_int,
        flags: c_int,
        fd: c_int,
        offset: isize,
    ) -> *mut c_void;
    pub(super) fn munmap(addr: *mut c_void, length: usize) -> c_int;
    pub(super) fn close(fd: c_int) -> c_int;
    pub(super) fn sendmsg(sockfd: c_int, msg: *const c_void, flags: c_int) -> isize;
    pub(super) fn recv(sockfd: c_int, buf: *mut c_void, len: usize, flags: c_int) -> isize;
    pub(super) fn poll(fds: *mut PollFd, nfds: usize, timeout: c_int) -> c_int;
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
