//! State koneksi client Wayland, transport socket non-blocking, dan pemilihan target surface deterministik.

use std::collections::HashMap;
use std::os::raw::{c_int, c_void};
use std::os::unix::io::{AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::ptr;
use std::sync::{Arc, Mutex, MutexGuard};

use super::buffer::{DmabufParamsState, ShmBuffer, ShmPool};
use super::seat::{lock, Link, SharedLink};
use super::wire::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ObjKind {
    Display,
    Registry,
    Compositor,
    Subcompositor,
    Shm,
    ShmPool,
    Buffer,
    Surface,
    Subsurface,
    Region,
    XdgWmBase,
    XdgSurface,
    XdgToplevel,
    Seat,
    Pointer,
    Touch,
    Keyboard,
    Output,
    Callback,
    LinuxDmabuf,
    DmabufParams,
    Wlegl,
    WleglHandle,
    Presentation,
    PresentationFeedback,
}

#[derive(Default)]
pub(super) struct Surface {
    pub(super) pending_buf: Option<u32>,
    pub(super) committed_buf: Option<u32>,
    pub(super) pending_cb: Option<u32>,
    pub(super) pending_feedbacks: Vec<u32>,
    pub(super) pending_damage_y: Option<(i32, i32)>,
    pub(super) committed_damage_y: Option<(i32, i32)>,
    pub(super) is_toplevel: bool,
    pub(super) parent_surface: Option<u32>,
    pub(super) sub_x: i32,
    pub(super) sub_y: i32,
}

pub(super) struct Client {
    pub(super) stream: UnixStream,
    pub(super) link: SharedLink,
    pub(super) rx_buf: Vec<u8>,
    pub(super) rx_fds: Vec<RawFd>,
    pub(super) pending_frame_cbs: Vec<u32>,
    pub(super) pending_feedbacks: Vec<u32>,
    pub(super) pending_releases: Vec<u32>,
    pub(super) output_id: Option<u32>,
    pub(super) present_seq: u64,
    pub(super) objects: HashMap<u32, ObjKind>,
    pub(super) pools: HashMap<u32, Arc<ShmPool>>,
    pub(super) dmabuf_params: HashMap<u32, DmabufParamsState>,
    pub(super) buffers: HashMap<u32, ShmBuffer>,
    pub(super) wlegl_handles: HashMap<u32, super::wlegl::WleglHandle>,
    pub(super) surfaces: HashMap<u32, Surface>,
    pub(super) sub_order: Vec<u32>,
    pub(super) logged_first_frame: bool,
    pub(super) active_toplevel: Option<u32>,
    pub(super) xdg_surface_to_wl: HashMap<u32, u32>,
    pub(super) xdg_toplevel_to_xdg: HashMap<u32, u32>,
    pub(super) subsurface_to_wl: HashMap<u32, u32>,
    pub(super) alive: bool,
}

impl Client {
    pub(super) fn new(stream: UnixStream) -> std::io::Result<Self> {
        stream.set_nonblocking(true)?;
        let link = Arc::new(Mutex::new(Link::new(stream.try_clone()?)));
        let mut objects = HashMap::new();
        objects.insert(1, ObjKind::Display);
        Ok(Self {
            stream,
            link,
            rx_buf: Vec::with_capacity(8192),
            rx_fds: Vec::new(),
            pending_frame_cbs: Vec::new(),
            pending_feedbacks: Vec::new(),
            pending_releases: Vec::new(),
            output_id: None,
            present_seq: 0,
            objects,
            pools: HashMap::new(),
            dmabuf_params: HashMap::new(),
            buffers: HashMap::new(),
            wlegl_handles: HashMap::new(),
            surfaces: HashMap::new(),
            sub_order: Vec::new(),
            logged_first_frame: false,
            active_toplevel: None,
            xdg_surface_to_wl: HashMap::new(),
            xdg_toplevel_to_xdg: HashMap::new(),
            subsurface_to_wl: HashMap::new(),
            alive: true,
        })
    }

    pub(super) fn link(&self) -> MutexGuard<'_, Link> {
        lock(&self.link)
    }

    pub(super) fn send_event(&mut self, obj: u32, op: u16, payload: &[u8]) {
        self.link().send_event(obj, op, payload);
    }

    pub(super) fn flush_tx(&mut self) {
        self.link().flush_tx();
    }

    /// Beri tahu pengirim masukan surface mana yang sekarang dipakai.
    pub(super) fn publish_focus(&self) {
        let focus = self.primary_surface_id();
        self.link().focus = focus;
    }

    pub(super) fn send_delete_id(&mut self, id: u32) {
        self.send_event(1, 1, &id.to_ne_bytes());
    }

    pub(super) fn recv_into_buf(&mut self) {
        let mut data = [0u8; 4096];
        let mut ctrl = [0u8; 256];
        loop {
            let mut iov = IoVec {
                iov_base: data.as_mut_ptr() as *mut c_void,
                iov_len: data.len(),
            };
            let mut hdr = MsgHdr {
                msg_name: ptr::null_mut(),
                msg_namelen: 0,
                msg_iov: &mut iov,
                msg_iovlen: 1,
                msg_control: ctrl.as_mut_ptr() as *mut c_void,
                msg_controllen: ctrl.len(),
                msg_flags: 0,
            };
            let n = unsafe { recvmsg(self.stream.as_raw_fd(), &mut hdr, MSG_DONTWAIT) };
            if n == 0 {
                self.alive = false;
                break;
            }
            if n < 0 {
                let err = std::io::Error::last_os_error();
                if err.kind() != std::io::ErrorKind::WouldBlock
                    && err.kind() != std::io::ErrorKind::Interrupted
                {
                    self.alive = false;
                }
                break;
            }
            self.rx_buf.extend_from_slice(&data[..n as usize]);

            // Parse SCM_RIGHTS FDs from control buffer
            let cmsg_hdr_sz = std::mem::size_of::<CMsgHdr>();
            let mut off = 0usize;
            while off + cmsg_hdr_sz <= hdr.msg_controllen {
                let ch = unsafe { &*(ctrl.as_ptr().add(off) as *const CMsgHdr) };
                if ch.cmsg_len < cmsg_hdr_sz || off + ch.cmsg_len > hdr.msg_controllen {
                    break;
                }
                if ch.cmsg_level == SOL_SOCKET && ch.cmsg_type == SCM_RIGHTS {
                    let fd_bytes = ch.cmsg_len - cmsg_hdr_sz;
                    let count = fd_bytes / std::mem::size_of::<c_int>();
                    let fd_ptr = unsafe { ctrl.as_ptr().add(off + cmsg_hdr_sz) as *const c_int };
                    for i in 0..count {
                        let fd = unsafe { *fd_ptr.add(i) };
                        self.rx_fds.push(fd);
                    }
                }
                let align = std::mem::size_of::<usize>();
                off += (ch.cmsg_len + align - 1) & !(align - 1);
            }
        }
    }

    pub(super) fn process_messages(&mut self, out_w: i32, out_h: i32, now_ms: u32) -> bool {
        let mut dirty = false;
        let mut pos = 0usize;
        while pos + 8 <= self.rx_buf.len() {
            let obj = u32::from_ne_bytes(self.rx_buf[pos..pos + 4].try_into().unwrap());
            let sz_op = u32::from_ne_bytes(self.rx_buf[pos + 4..pos + 8].try_into().unwrap());
            let size = (sz_op >> 16) as usize;
            let op = (sz_op & 0xffff) as u16;
            if size < 8 || pos + size > self.rx_buf.len() {
                break;
            }
            let payload = self.rx_buf[pos + 8..pos + size].to_vec();
            pos += size;
            if self.handle_request(obj, op, &payload, out_w, out_h, now_ms) {
                dirty = true;
            }
        }
        if pos > 0 {
            self.rx_buf.drain(..pos);
        }
        dirty
    }

    pub(super) fn primary_surface_id(&self) -> Option<u32> {
        // Deterministik: pilih surface ber-area TERBESAR di dalam active_toplevel (+ subsurface anaknya).
        // Layer kecil (mis. kursor 25x32) tidak akan pernah mencuri input dari layer app 720x1148.
        if let Some(tid) = self.active_toplevel.filter(|id| self.surfaces.contains_key(id)) {
            let best_in_top = self
                .surfaces
                .iter()
                .filter(|(&id, s)| id == tid || s.parent_surface == Some(tid))
                .filter_map(|(&id, s)| {
                    let bid = s.committed_buf?;
                    let b = self.buffers.get(&bid)?;
                    if b.width <= 1 || b.height <= 1 {
                        return None;
                    }
                    let area = (b.width as i64) * (b.height as i64);
                    Some((area, id))
                })
                .max()
                .map(|(_, id)| id);
            if best_in_top.is_some() {
                return best_in_top;
            }
        }
        // Fallback: pilih surface dengan area buffer terbesar (abaikan dummy toplevel 1x1 milik HWC).
        self.surfaces
            .iter()
            .filter_map(|(&id, s)| {
                let bid = s.committed_buf?;
                let b = self.buffers.get(&bid)?;
                let area = (b.width.max(0) as i64) * (b.height.max(0) as i64);
                Some((area, id))
            })
            .max()
            .map(|(_, id)| id)
    }
}
