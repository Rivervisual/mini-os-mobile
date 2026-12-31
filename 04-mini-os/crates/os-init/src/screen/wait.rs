//! `poll()` pada event shell dan Wayland: bangun begitu ada sentuhan untuk shell atau frame Android.

use std::os::raw::c_int;
use std::time::Instant;

use super::input::Input;
use crate::wl_compositor::EmbeddedCompositor;

#[repr(C)]
pub(super) struct PollFd {
    pub(super) fd: c_int,
    pub(super) events: i16,
    pub(super) revents: i16,
}

pub(super) const POLLIN: i16 = 0x0001;

extern "C" {
    pub(super) fn poll(fds: *mut PollFd, nfds: usize, timeout: c_int) -> c_int;
}

pub fn wait(input: &Input, compositor: Option<&EmbeddedCompositor>, until: Instant) {
    let mut wl_fds = Vec::with_capacity(8);
    if let Some(comp) = compositor {
        comp.collect_poll_fds(&mut wl_fds);
    }
    let mut pfds: Vec<PollFd> = std::iter::once(PollFd { fd: input.bell_fd(), events: POLLIN, revents: 0 })
        .chain(wl_fds.iter().map(|&(fd, events)| PollFd { fd, events, revents: 0 }))
        .collect();
    let timeout = until.saturating_duration_since(Instant::now());
    unsafe {
        poll(pfds.as_mut_ptr(), pfds.len(), timeout.as_millis() as c_int);
    }
}
