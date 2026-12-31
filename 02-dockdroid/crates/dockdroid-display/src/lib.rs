//! Jembatan fokus Single-App.
//!
//! Runner TIDAK memproxy piksel. HWC guest adalah klien Wayland langsung ke compositor
//! host (socket di-bind ke /run/host/wayland-0); buffer gralloc/ION dikirim lewat
//! `zwp_linux_dmabuf_v1` (zero-copy). Crate ini hanya mengurus kanal kontrol fokus.
use dockdroid_core::protocol::{launch_line, parse_focus};
use dockdroid_core::FocusEvent;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::io::{AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::path::Path;

pub struct Bridge {
    rd: BufReader<UnixStream>,
    wr: UnixStream,
}

impl Bridge {
    pub fn connect(path: &Path) -> io::Result<Self> {
        let s = UnixStream::connect(path)?;
        s.set_nonblocking(true)?;
        Ok(Self { rd: BufReader::new(s.try_clone()?), wr: s })
    }

    pub fn as_raw_fd(&self) -> RawFd {
        self.rd.get_ref().as_raw_fd()
    }

    pub fn launch(&mut self, pkg: &str) -> io::Result<()> {
        self.wr.write_all(launch_line(pkg).as_bytes())
    }

    /// Non-blocking.
    pub fn next_event(&mut self) -> Option<FocusEvent> {
        let mut line = String::new();
        match self.rd.read_line(&mut line) {
            Ok(n) if n > 0 => parse_focus(&line),
            _ => None,
        }
    }
}
