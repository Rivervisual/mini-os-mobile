//! UI digambar GPU: `os-init` mengirim daftar gambar ke compositor (compositor/) lewat
//! socket; program itu menggambar di GPU dan memasangnya ke panel. Protokol: `mini_gfx::protocol`.

use std::io::{Read, Write};
use std::os::raw::{c_int, c_void};
use std::os::unix::io::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use crate::sys;
use crate::wl_compositor::{DmaFrame, NativeHandle};
use mini_gfx::protocol as gfx;
use os_hal::device::Device;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const SCRIPT: &str = "/root/gpu/start.sh";
const IMAGES: &str = "/var/lib/dockdroid/images/vendor.img";
const LOG: &str = "/run/os-renderer.log";

#[repr(C)]
struct Iovec {
    base: *const c_void,
    len: usize,
}

/// `struct msghdr` musl 64-bit.
#[repr(C)]
struct Msghdr {
    name: *const c_void,
    namelen: u32,
    iov: *const Iovec,
    iovlen: c_int,
    pad1: c_int,
    control: *const c_void,
    controllen: u32,
    pad2: c_int,
    flags: c_int,
}

extern "C" {
    fn sendmsg(fd: c_int, msg: *const c_void, flags: c_int) -> isize;
}

/// Kirim `data` beserta satu atau lebih file descriptor (SCM_RIGHTS, maksimal 8).
fn send_with_fds(sock: &UnixStream, data: &[u8], fds: &[RawFd]) -> bool {
    let n = fds.len();
    if n == 0 || n > 8 {
        return false;
    }
    // cmsghdr header = 16 byte di musl 64-bit; align(8) untuk payload int[].
    let fd_bytes = n * std::mem::size_of::<c_int>();
    let cmsg_len = 16 + fd_bytes;
    let space = (cmsg_len + 7) & !7;
    #[repr(C, align(8))]
    struct Control([u8; 64]);
    let mut ctrl = Control([0u8; 64]);
    if space > ctrl.0.len() {
        return false;
    }
    ctrl.0[0..8].copy_from_slice(&(cmsg_len as u64).to_ne_bytes());
    ctrl.0[8..12].copy_from_slice(&1i32.to_ne_bytes()); // SOL_SOCKET
    ctrl.0[12..16].copy_from_slice(&1i32.to_ne_bytes()); // SCM_RIGHTS
    for (i, &fd) in fds.iter().enumerate() {
        let off = 16 + i * 4;
        ctrl.0[off..off + 4].copy_from_slice(&fd.to_ne_bytes());
    }
    let iov = Iovec { base: data.as_ptr().cast(), len: data.len() };
    let msg = Msghdr {
        name: std::ptr::null(),
        namelen: 0,
        iov: &iov,
        iovlen: 1,
        pad1: 0,
        control: ctrl.0.as_ptr().cast(),
        controllen: space as u32,
        pad2: 0,
        flags: 0,
    };
    unsafe { sendmsg(sock.as_raw_fd(), (&msg as *const Msghdr).cast(), 0) == data.len() as isize }
}

struct Request {
    frame: Vec<u8>,
    app: Option<([u32; 11], RawFd, Option<Arc<NativeHandle>>)>,
    /// `frame` berisi deretan frame yang diputar program GPU sendiri.
    sequence: bool,
    /// Buffer app tidak berubah sejak frame lalu.
    app_same: bool,
}

fn write_request(sock: &mut UnixStream, r: &Request) -> bool {
    let mut head = Vec::with_capacity(8);
    head.extend_from_slice(&(r.frame.len() as u32).to_le_bytes());
    let app = if r.app.is_some() { gfx::REQ_APP } else { 0 };
    let sequence = if r.sequence { gfx::REQ_SEQUENCE } else { 0 };
    let same = if r.app_same { gfx::REQ_APP_SAME } else { 0 };
    let has_handle = r.app.as_ref().is_some_and(|(_, _, h)| h.as_ref().is_some_and(|nh| !nh.fds.is_empty() && nh.fds.len() <= 8));
    let hflag = if has_handle { gfx::REQ_APP_HANDLE } else { 0 };
    head.extend_from_slice(&(app | sequence | same | hflag).to_le_bytes());
    let ok = match &r.app {
        Some((params, fd, handle)) => {
            let p: Vec<u8> = params.iter().flat_map(|v| v.to_le_bytes()).collect();
            if has_handle {
                let nh = handle.as_ref().unwrap();
                let mut hbytes = Vec::with_capacity(8 + nh.ints.len() * 4);
                hbytes.extend_from_slice(&(nh.fds.len() as u32).to_le_bytes());
                hbytes.extend_from_slice(&(nh.ints.len() as u32).to_le_bytes());
                for &v in &nh.ints {
                    hbytes.extend_from_slice(&v.to_le_bytes());
                }
                send_with_fds(sock, &head, &nh.fds)
                    && sock.write_all(&p).is_ok()
                    && sock.write_all(&hbytes).is_ok()
            } else {
                send_with_fds(sock, &head, &[*fd]) && sock.write_all(&p).is_ok()
            }
        }
        None => sock.write_all(&head).is_ok(),
    };
    ok && sock.write_all(&r.frame).is_ok()
}

enum State {
    /// Menunggu image tersedia atau layanan siap.
    Waiting(Instant),
    /// Menunggu jeda sebelum mencoba menyalakan ulang compositor.
    RetryAt(Instant),
    Ready,
    Dead,
}

const MAX_RETRIES: u8 = 3;

pub struct GpuUi {
    device: Device,
    canvas: (u32, u32),
    state: State,
    child: Option<Child>,
    tx: Option<Sender<Request>>,
    rx: Option<Receiver<u8>>,
    app_shown: bool,
    app_retry: Option<Instant>,
    retries: u8,
    pub frames: u64,
    build: (Duration, Duration, usize, u32),
}

/// Satu baris per penentuan jalur, supaya jelas UI digambar apa dan mengapa.
pub fn log(line: &str) {
    println!("[penggambar] {line}");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(LOG) {
        let _ = writeln!(f, "{line}");
    }
}

impl GpuUi {
    pub fn new(device: Device, canvas: (u32, u32)) -> Self {
        log("CPU: menunggu GPU siap");
        Self { device, canvas, state: State::Waiting(Instant::now()), child: None, tx: None, rx: None, app_shown: false, app_retry: None, retries: 0, frames: 0, build: Default::default() }
    }

    fn kill_child(&mut self) {
        self.tx = None;
        self.rx = None;
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    fn fail(&mut self, why: &str) {
        self.kill_child();
        if self.retries < MAX_RETRIES {
            self.retries += 1;
            log(&format!("GPU restart ({}/{MAX_RETRIES}): {why}", self.retries));
            self.state = State::RetryAt(Instant::now() + Duration::from_secs(1));
            self.frames = 0;
            mini_gfx::DrawList::reset_cache();
        } else {
            log(&format!("CPU (darurat): {why}"));
            self.state = State::Dead;
        }
    }

    fn spawn(&mut self) -> std::io::Result<()> {
        let err = std::fs::File::create("/run/os-gpu.log")?;
        // Socket, bukan pipa: fd buffer app dioper lewat sini.
        let (mut input, theirs) = UnixStream::pair()?;
        let mut child = Command::new("/bin/sh")
            .arg(SCRIPT)
            .env("GFX_CANVAS", format!("{}x{}", self.canvas.0, self.canvas.1))
            .env("GFX_EGL", &self.device.egl)
            .env("GFX_NODES", &self.device.gpu_nodes)
            .env("GFX_PROPS", &self.device.gpu_props)
            .env("GFX_UI_PIPE", self.device.ui_pipe.to_string())
            .env("GFX_APP_PIPE", self.device.app_pipe.to_string())
            .env("GFX_PRIO", sys::PRIO_DISPLAY.to_string())
            .stdin(Stdio::from(OwnedFd::from(theirs)))
            .stdout(Stdio::piped())
            .stderr(err)
            .spawn()?;
        let mut output = child.stdout.take().unwrap();
        // Menulis di thread sendiri: server macet tidak boleh membekukan UI.
        let (tx, requests) = channel::<Request>();
        thread::spawn(move || {
            sys::realtime(sys::PRIO_DISPLAY);
            for r in requests {
                if !write_request(&mut input, &r) {
                    break;
                }
            }
        });
        let (ack, rx) = channel();
        thread::spawn(move || {
            sys::realtime(sys::PRIO_DISPLAY);
            let mut b = [0u8];
            while output.read_exact(&mut b).is_ok() && ack.send(b[0]).is_ok() {}
        });
        (self.child, self.tx, self.rx) = (Some(child), Some(tx), Some(rx));
        Ok(())
    }

    /// Dipanggil tiap putaran loop. `true` sekali, saat GPU baru saja siap.
    pub fn poll(&mut self) -> bool {
        match self.state {
            State::RetryAt(at) => {
                if Instant::now() >= at {
                    self.state = State::Waiting(Instant::now());
                }
                return false;
            }
            State::Waiting(since) => {
                if self.child.is_none() {
                    if !Path::new(SCRIPT).exists() {
                        self.retries = MAX_RETRIES;
                        self.fail("program GPU tidak ada di image");
                    } else if Path::new(IMAGES).exists() {
                        if let Err(e) = self.spawn() {
                            self.fail(&format!("program GPU gagal dijalankan: {e}"));
                        } else {
                            self.state = State::Waiting(Instant::now());
                        }
                    } else if since.elapsed() > Duration::from_secs(120) {
                        self.retries = MAX_RETRIES;
                        self.fail("image driver tidak ditemukan");
                    }
                    return false;
                }
                match self.rx.as_ref().map(|r| r.try_recv()) {
                    Some(Ok(gfx::REPLY_READY)) => {
                        let version = self.rx.as_ref().and_then(|r| r.recv_timeout(Duration::from_secs(1)).ok());
                        if version != Some(gfx::VERSION) {
                            self.retries = MAX_RETRIES;
                            self.fail("versi compositor tidak cocok dengan os-init");
                            return false;
                        }
                        self.state = State::Ready;
                        self.retries = 0;
                        log("GPU: compositor siap, UI digambar GPU");
                        true
                    }
                    Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                        self.fail("program GPU berhenti saat mulai (lihat /run/os-gpu.log)");
                        false
                    }
                    _ => {
                        if since.elapsed() > Duration::from_secs(30) {
                            self.fail("GPU tidak siap dalam 30 detik");
                        }
                        false
                    }
                }
            }
            _ => false,
        }
    }

    pub fn ready(&self) -> bool {
        matches!(self.state, State::Ready)
    }

    fn send(&mut self, request: Request, wait: Duration) -> Option<u8> {
        self.tx.as_ref()?.send(request).ok()?;
        self.rx.as_ref()?.recv_timeout(wait).ok()
    }

    /// Catat lama menyusun frame di CPU; ringkasannya ditulis tiap 120 frame.
    pub fn note_build(&mut self, took: Duration, bytes: usize) {
        let (sum, worst, size, n) = &mut self.build;
        *sum += took;
        *worst = (*worst).max(took);
        *size += bytes;
        *n += 1;
        if *n == 120 {
            log(&format!("WAKTU cpu: susun {} us, terburuk {} us, {} KB/frame", sum.as_micros() / 120, worst.as_micros(), *size / 120 / 1024));
            self.build = Default::default();
        }
    }

    /// Bidang app sedang terpasang di panel.
    pub fn app_active(&self) -> bool {
        self.app_shown
    }

    /// `false` sebentar setelah panel menolak bidang app.
    pub fn app_ok(&self) -> bool {
        self.app_retry.map_or(true, |t| Instant::now() >= t)
    }

    /// Tampilkan UI (`frame` kosong = gambar terakhir) dan, bila ada, buffer app di `y`.
    /// `false` = tidak tampil.
    /// `rect` = potongan sumber dan tujuan di layar (x, y, w, h).
    pub fn present(&mut self, frame: Vec<u8>, app: Option<(DmaFrame, [[i32; 4]; 2])>, app_same: bool) -> bool {
        // fd milik compositor tetap terbuka karena kita menunggu jawabannya.
        let app = app.map(|(f, [src, dst])| {
            let mut p = [f.offset as u32, f.stride as u32, u32::from(f.rgba), 0, 0, 0, 0, 0, 0, 0, 0];
            for (out, v) in p[3..].iter_mut().zip(src.into_iter().chain(dst)) {
                *out = v.max(0) as u32;
            }
            // Jangan membaca di luar buffer app.
            p[5] = p[5].min(f.width.saturating_sub(p[3]));
            p[6] = p[6].min(f.height.saturating_sub(p[4]));
            (p, f.fd, f.handle)
        });
        let with_app = app.is_some();
        // Frame pertama ikut mengunggah semua tekstur; beri napas saat app pertama kali mengalokasi buffer.
        let wait = Duration::from_millis(if self.frames == 0 { 3000 } else if with_app && !self.app_shown { 1500 } else { 1200 });
        // Hanya bila bidang itu memang sudah terpasang.
        let app_same = app_same && self.app_shown;
        self.answer(Request { frame, app, sequence: false, app_same }, wait, with_app)
    }

    /// Serahkan seluruh animasi; dijawab setelah frame pertama tampil.
    pub fn play(&mut self, frames: Vec<u8>) -> bool {
        self.answer(Request { frame: frames, app: None, sequence: true, app_same: false }, Duration::from_millis(3000), false)
    }

    fn answer(&mut self, request: Request, wait: Duration, with_app: bool) -> bool {
        match self.send(request, wait) {
            Some(gfx::REPLY_SHOWN) => {
                mini_gfx::DrawList::commit_layers();
                self.frames += 1;
                self.app_shown = with_app;
                true
            }
            Some(gfx::REPLY_REJECTED) => {
                mini_gfx::DrawList::rollback_layers();
                if with_app {
                    log("panel menolak bidang app; app disalin ke gambar UI selama 5 detik");
                    self.app_retry = Some(Instant::now() + Duration::from_secs(5));
                }
                self.app_shown = false;
                false
            }
            _ => {
                mini_gfx::DrawList::rollback_layers();
                self.app_shown = false;
                self.fail("GPU berhenti menjawab (lihat /run/os-gpu.log)");
                false
            }
        }
    }
}
