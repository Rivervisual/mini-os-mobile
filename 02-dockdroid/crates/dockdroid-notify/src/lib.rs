//! Notifikasi guest -> host. FCM diterima microG di guest, diposting ke NotificationManager,
//! lalu `NotifBridge` di stub SystemUI menulis ke /run/xdg/notif.sock.
//! Bila shell (`os-init`) sudah mendengarkan di socket itu, runner tidak ikut campur.
use dockdroid_core::protocol::{parse_notification, Notification};
use std::io::{self, Read};
use std::os::unix::io::{AsRawFd, RawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;

pub struct Bridge {
    /// `None`: socket milik shell.
    l: Option<UnixListener>,
}

impl Bridge {
    pub fn open(path: &Path) -> io::Result<Self> {
        if UnixStream::connect(path).is_ok() {
            return Ok(Self { l: None });
        }
        let _ = std::fs::remove_file(path);
        let l = UnixListener::bind(path)?;
        l.set_nonblocking(true)?;
        Ok(Self { l: Some(l) })
    }

    /// -1 (diabaikan `poll`) bila socket milik shell.
    pub fn as_raw_fd(&self) -> RawFd {
        self.l.as_ref().map_or(-1, |l| l.as_raw_fd())
    }

    pub fn pump(&mut self) -> io::Result<Vec<Notification>> {
        let mut out = Vec::new();
        let Some(l) = &self.l else { return Ok(out) };
        loop {
            match l.accept() {
                Ok((s, _)) => {
                    s.set_nonblocking(false).ok();
                    let mut buf = String::new();
                    s.take(8192).read_to_string(&mut buf).ok();
                    out.extend(buf.lines().filter_map(parse_notification));
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        Ok(out)
    }
}

/// Teruskan ke daemon notifikasi host. TODO: org.freedesktop.Notifications via D-Bus.
pub fn forward(n: &Notification) {
    eprintln!("notif [{}] {}: {}", n.pkg, n.title, n.text);
}
