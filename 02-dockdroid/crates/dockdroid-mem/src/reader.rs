//! Pembaca memori proses read-only menggunakan `process_vm_readv` (Linux).

use std::io;

use crate::maps::{parse_maps, MapRegion};

pub trait MemReader {
    fn read_at(&self, addr: u64, len: usize) -> io::Result<Vec<u8>>;
}

pub struct ProcessReader {
    pub pid: i32,
}

impl ProcessReader {
    pub fn new(pid: i32) -> Self {
        Self { pid }
    }

    #[cfg(target_os = "linux")]
    pub fn maps(&self) -> io::Result<Vec<MapRegion>> {
        let text = std::fs::read_to_string(format!("/proc/{}/maps", self.pid))?;
        Ok(parse_maps(&text))
    }

    #[cfg(not(target_os = "linux"))]
    pub fn maps(&self) -> io::Result<Vec<MapRegion>> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "hanya tersedia di Linux"))
    }
}

impl MemReader for ProcessReader {
    fn read_at(&self, addr: u64, len: usize) -> io::Result<Vec<u8>> {
        read_process_mem(self.pid, addr, len)
    }
}

#[cfg(target_os = "linux")]
pub fn read_process_mem(pid: i32, addr: u64, len: usize) -> io::Result<Vec<u8>> {
    if len == 0 {
        return Ok(Vec::new());
    }
    let mut buf = vec![0u8; len];
    let local = libc::iovec {
        iov_base: buf.as_mut_ptr() as *mut libc::c_void,
        iov_len: len,
    };
    let remote = libc::iovec {
        iov_base: addr as *mut libc::c_void,
        iov_len: len,
    };
    // SAFETY: local buffer hidup & valid sepanjang syscall, read-only ke proses target.
    let n = unsafe { libc::process_vm_readv(pid, &local, 1, &remote, 1, 0) };
    if n < 0 {
        return Err(io::Error::last_os_error());
    }
    buf.truncate(n as usize);
    Ok(buf)
}

#[cfg(not(target_os = "linux"))]
pub fn read_process_mem(_pid: i32, _addr: u64, _len: usize) -> io::Result<Vec<u8>> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "process_vm_readv hanya tersedia di Linux"))
}
