//! Koneksi socket Wayland WSLg, alokasi ID/SHM, pengiriman SCM_RIGHTS, dan present frame.

use std::collections::HashMap;
use std::os::raw::{c_int, c_void};
use std::os::unix::io::{AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::ptr;
use std::time::Instant;

use super::shm::ShmFrame;
use super::wire::{
    poll, push_wl_str, recv, sendmsg, syscall, CMsgHdr, IoVec, KernelMsgHdr, MsgHdr, PollFd,
    INIT_WIN_H, INIT_WIN_W, MIN_WIN_H, MIN_WIN_W, MSG_DONTWAIT, MSG_NOSIGNAL, POLLIN, SCM_RIGHTS,
    SOL_SOCKET, SYS_SENDMSG, WL_SHM_FORMAT_XRGB8888,
};

pub(super) enum HostInput {
    Move { x: i32, y: i32 },
    Down { x: i32, y: i32 },
    Up { x: i32, y: i32 },
    Scroll { value120: i32, discrete: i32 },
    Key { code: u16, pressed: bool },
    Home,
    Quit,
}

pub(super) struct WslgClient {
    pub(super) stream: UnixStream,
    rx: Vec<u8>,
    tx: Vec<u8>,
    next_id: u32,
    pub(super) free_ids: Vec<u32>,
    pub(super) registry: u32,
    pub(super) compositor: u32,
    pub(super) compositor_ver: u32,
    pub(super) shm: u32,
    pub(super) wm_base: u32,
    pub(super) seat: u32,
    pub(super) pointer: u32,
    pub(super) keyboard: u32,
    surface: u32,
    xdg_surface: u32,
    pub(super) xdg_toplevel: u32,
    shm_pool: u32,
    pub(super) frame_cb: u32,
    last_present: Instant,
    pub(super) win_w: i32,
    pub(super) win_h: i32,
    pub(super) os_w: i32,
    pub(super) os_h: i32,
    pub(super) pending_resize: Option<(i32, i32)>,
    pub(super) configured: bool,
    pub(super) alive: bool,
    pub(super) cursor: (i32, i32),
    pub(super) win_cursor: (i32, i32),
    pub(super) hover_btn: u8,
    pub(super) hover_dirty: bool,
    pub(super) maximized: bool,
    pub(super) btn_down: bool,
    pub(super) pending_axis_fixed: i32,
    pub(super) pending_axis_discrete: i32,
    pub(super) objects: HashMap<u32, &'static str>,
}

impl WslgClient {
    pub(super) fn connect(sock_path: &str, os_w: i32, os_h: i32) -> Result<Self, String> {
        let stream = UnixStream::connect(sock_path)
            .map_err(|e| format!("Gagal konek ke WSLg {}: {}", sock_path, e))?;
        let _ = stream.set_nonblocking(true);
        Ok(Self {
            stream,
            rx: Vec::with_capacity(8192),
            tx: Vec::with_capacity(4096),
            next_id: 2,
            free_ids: Vec::with_capacity(16),
            registry: 0,
            compositor: 0,
            compositor_ver: 1,
            shm: 0,
            wm_base: 0,
            seat: 0,
            pointer: 0,
            keyboard: 0,
            surface: 0,
            xdg_surface: 0,
            xdg_toplevel: 0,
            shm_pool: 0,
            frame_cb: 0,
            last_present: Instant::now(),
            win_w: INIT_WIN_W,
            win_h: INIT_WIN_H,
            os_w,
            os_h,
            pending_resize: None,
            configured: false,
            alive: true,
            cursor: (os_w / 2, os_h / 2),
            win_cursor: (INIT_WIN_W / 2, INIT_WIN_H / 2),
            hover_btn: 0,
            hover_dirty: false,
            maximized: false,
            btn_down: false,
            pending_axis_fixed: 0,
            pending_axis_discrete: 0,
            objects: HashMap::new(),
        })
    }

    pub(super) fn alloc_id(&mut self, tag: &'static str) -> u32 {
        let id = self.free_ids.pop().unwrap_or_else(|| {
            let n = self.next_id;
            self.next_id += 1;
            n
        });
        self.objects.insert(id, tag);
        id
    }

    pub(super) fn send_req(&mut self, obj: u32, op: u16, payload: &[u8]) {
        let total = 8 + payload.len();
        self.tx.extend_from_slice(&obj.to_ne_bytes());
        let sz_op = ((total as u32) << 16) | (op as u32);
        self.tx.extend_from_slice(&sz_op.to_ne_bytes());
        self.tx.extend_from_slice(payload);
    }

    pub(super) fn bind_global(&mut self, name: u32, iface: &str, ver: u32, new_id: u32) {
        let mut a = Vec::new();
        a.extend_from_slice(&name.to_ne_bytes());
        push_wl_str(&mut a, iface);
        a.extend_from_slice(&ver.to_ne_bytes());
        a.extend_from_slice(&new_id.to_ne_bytes());
        self.send_req(self.registry, 0, &a);
    }

    fn flush_with_fd(&mut self, fd: Option<RawFd>) {
        if self.tx.is_empty() {
            return;
        }
        let mut iov = IoVec {
            iov_base: self.tx.as_ptr() as *mut c_void,
            iov_len: self.tx.len(),
        };
        #[repr(C, align(8))]
        struct AlignedCtrl([u8; 64]);
        let mut ctrl = AlignedCtrl([0u8; 64]);
        let mut khdr = KernelMsgHdr {
            msg_name: ptr::null_mut(),
            msg_namelen: 0,
            _pad1: 0,
            msg_iov: &mut iov,
            msg_iovlen: 1,
            msg_control: ptr::null_mut(),
            msg_controllen: 0,
            msg_flags: 0,
        };
        let _ = std::mem::size_of::<MsgHdr>();
        if let Some(f) = fd {
            let hdr_sz = std::mem::size_of::<CMsgHdr>();
            let fd_sz = std::mem::size_of::<c_int>();
            let align = std::mem::size_of::<usize>();
            let cmsg_len = hdr_sz + fd_sz;
            let space = (cmsg_len + align - 1) & !(align - 1);
            unsafe {
                let ch = ctrl.0.as_mut_ptr() as *mut CMsgHdr;
                (*ch).cmsg_len = cmsg_len;
                (*ch).cmsg_level = SOL_SOCKET;
                (*ch).cmsg_type = SCM_RIGHTS;
                let fp = ctrl.0.as_mut_ptr().add(hdr_sz) as *mut c_int;
                ptr::write_unaligned(fp, f);
            }
            khdr.msg_control = ctrl.0.as_mut_ptr() as *mut c_void;
            khdr.msg_controllen = space;
        }
        let n = unsafe {
            syscall(
                SYS_SENDMSG,
                self.stream.as_raw_fd(),
                &khdr as *const KernelMsgHdr,
                MSG_DONTWAIT | MSG_NOSIGNAL,
            )
        } as isize;
        let _ = sendmsg;
        if n > 0 {
            self.tx.drain(..(n as usize));
        } else if n < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() != std::io::ErrorKind::WouldBlock
                && err.kind() != std::io::ErrorKind::Interrupted
            {
                self.alive = false;
            }
        }
    }

    pub(super) fn flush(&mut self) {
        while !self.tx.is_empty() && self.alive {
            let before = self.tx.len();
            self.flush_with_fd(None);
            if self.tx.len() == before {
                break;
            }
        }
    }

    pub(super) fn recv_and_dispatch(&mut self, shm: &mut Option<ShmFrame>, out: &mut Vec<HostInput>) {
        let mut buf = [0u8; 8192];
        loop {
            let n = unsafe { recv(self.stream.as_raw_fd(), buf.as_mut_ptr() as *mut c_void, buf.len(), MSG_DONTWAIT) };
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
            self.rx.extend_from_slice(&buf[..n as usize]);
        }

        let mut pos = 0usize;
        while pos + 8 <= self.rx.len() {
            let obj = u32::from_ne_bytes(self.rx[pos..pos + 4].try_into().unwrap());
            let sz_op = u32::from_ne_bytes(self.rx[pos + 4..pos + 8].try_into().unwrap());
            let size = (sz_op >> 16) as usize;
            let op = (sz_op & 0xffff) as u16;
            if size < 8 || pos + size > self.rx.len() {
                break;
            }
            let p = self.rx[pos + 8..pos + size].to_vec();
            pos += size;
            self.handle_event(obj, op, &p, shm, out);
        }
        if pos > 0 {
            self.rx.drain(..pos);
        }
    }

    fn roundtrip_once(&mut self, shm: &mut Option<ShmFrame>, out: &mut Vec<HostInput>) {
        self.flush();
        let mut pfd = [PollFd {
            fd: self.stream.as_raw_fd(),
            events: POLLIN,
            revents: 0,
        }];
        unsafe { poll(pfd.as_mut_ptr(), 1, 200) };
        self.recv_and_dispatch(shm, out);
        self.flush();
    }

    pub(super) fn create_window(&mut self, shm_out: &mut Option<ShmFrame>) -> Result<(), String> {
        let reg = self.alloc_id("registry");
        self.registry = reg;
        self.send_req(1, 1, &reg.to_ne_bytes()); // get_registry
        let mut tmp = Vec::new();
        for _ in 0..4 {
            self.roundtrip_once(shm_out, &mut tmp);
            if self.compositor != 0 && self.shm != 0 && self.wm_base != 0 {
                break;
            }
        }
        if self.compositor == 0 || self.shm == 0 || self.wm_base == 0 {
            return Err("WSLg tidak menyediakan wl_compositor/wl_shm/xdg_wm_base".into());
        }

        let surf = self.alloc_id("surface");
        self.surface = surf;
        self.send_req(self.compositor, 0, &surf.to_ne_bytes()); // create_surface

        let xdg_s = self.alloc_id("xdg_surface");
        self.xdg_surface = xdg_s;
        let mut gs = Vec::new();
        gs.extend_from_slice(&xdg_s.to_ne_bytes());
        gs.extend_from_slice(&surf.to_ne_bytes());
        self.send_req(self.wm_base, 2, &gs); // get_xdg_surface

        let xdg_t = self.alloc_id("xdg_toplevel");
        self.xdg_toplevel = xdg_t;
        self.send_req(xdg_s, 1, &xdg_t.to_ne_bytes()); // get_toplevel

        let mut title = Vec::new();
        push_wl_str(&mut title, "Mini OS + DockDroid (WSL2 Native)");
        self.send_req(xdg_t, 2, &title); // set_title
        let mut app_id = Vec::new();
        push_wl_str(&mut app_id, "os-project-wslg");
        self.send_req(xdg_t, 3, &app_id); // set_app_id
        let mut min_sz = Vec::with_capacity(8);
        min_sz.extend_from_slice(&MIN_WIN_W.to_ne_bytes());
        min_sz.extend_from_slice(&MIN_WIN_H.to_ne_bytes());
        self.send_req(xdg_t, 8, &min_sz); // set_min_size

        // Initial empty commit to trigger xdg_surface.configure
        self.send_req(surf, 6, &[]);
        self.flush();

        self.alloc_shm(shm_out, self.win_w, self.win_h)?;

        for _ in 0..10 {
            if self.configured {
                break;
            }
            self.roundtrip_once(shm_out, &mut tmp);
        }
        Ok(())
    }

    pub(super) fn alloc_shm(&mut self, shm_out: &mut Option<ShmFrame>, w: i32, h: i32) -> Result<(), String> {
        if let Some(old) = shm_out.take() {
            for &bid in &old.buf_ids {
                self.send_req(bid, 0, &[]); // wl_buffer.destroy
                self.objects.remove(&bid);
            }
            if self.shm_pool != 0 {
                self.send_req(self.shm_pool, 1, &[]); // wl_shm_pool.destroy
                self.objects.remove(&self.shm_pool);
            }
            self.flush();
        }
        // Alokasikan pool_id SEBELUM buffer id (libwayland-server mewajibkan new_id berurutan!).
        let pool_id = self.alloc_id("shm_pool");
        self.shm_pool = pool_id;
        let bufs = [
            self.alloc_id("buffer"),
            self.alloc_id("buffer"),
            self.alloc_id("buffer"),
            self.alloc_id("buffer"),
        ];
        let frame = ShmFrame::new(w, h, bufs)?;
        let mut cp = Vec::new();
        cp.extend_from_slice(&pool_id.to_ne_bytes());
        cp.extend_from_slice(&(frame.size as i32).to_ne_bytes());
        self.send_req(self.shm, 0, &cp); // wl_shm.create_pool
        self.flush_with_fd(Some(frame.fd));

        let stride = w * 4;
        for (i, &bid) in bufs.iter().enumerate() {
            let mut cb = Vec::new();
            cb.extend_from_slice(&bid.to_ne_bytes());
            cb.extend_from_slice(&((i as i32) * h * stride).to_ne_bytes());
            cb.extend_from_slice(&w.to_ne_bytes());
            cb.extend_from_slice(&h.to_ne_bytes());
            cb.extend_from_slice(&stride.to_ne_bytes());
            cb.extend_from_slice(&WL_SHM_FORMAT_XRGB8888.to_ne_bytes());
            self.send_req(pool_id, 0, &cb); // wl_shm_pool.create_buffer
        }
        self.flush();
        self.win_w = w;
        self.win_h = h;
        *shm_out = Some(frame);
        Ok(())
    }

    pub(super) fn can_present(&self, shm: &Option<ShmFrame>) -> bool {
        let Some(s) = shm.as_ref() else {
            return false;
        };
        if !s.has_free_buf() {
            return false;
        }
        self.frame_cb == 0 || self.last_present.elapsed().as_millis() >= 17
    }

    pub(super) fn present(&mut self, buf_id: u32) {
        let mut att = Vec::with_capacity(12);
        att.extend_from_slice(&buf_id.to_ne_bytes());
        att.extend_from_slice(&0i32.to_ne_bytes());
        att.extend_from_slice(&0i32.to_ne_bytes());
        self.send_req(self.surface, 1, &att); // attach
        let mut dmg = Vec::with_capacity(16);
        dmg.extend_from_slice(&0i32.to_ne_bytes());
        dmg.extend_from_slice(&0i32.to_ne_bytes());
        dmg.extend_from_slice(&self.win_w.to_ne_bytes());
        dmg.extend_from_slice(&self.win_h.to_ne_bytes());
        let dmg_op = if self.compositor_ver >= 4 { 9 } else { 2 }; // damage_buffer (v4) vs damage
        self.send_req(self.surface, dmg_op, &dmg);
        if self.frame_cb == 0 {
            let cb = self.alloc_id("callback");
            self.frame_cb = cb;
            self.send_req(self.surface, 3, &cb.to_ne_bytes()); // wl_surface.frame
        }
        self.send_req(self.surface, 6, &[]); // commit
        self.last_present = Instant::now();
        self.flush();
    }
}
