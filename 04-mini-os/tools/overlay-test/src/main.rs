//! Uji tahap 1a & 2a (Redmi 3S): tampilkan buffer ION lewat overlay hardware MDSS
//! tanpa menulis ke framebuffer, lalu tanya kemampuan node dekoder video.
//! Ukuran/offset struct dihitung dari header kernel 4.19 Mi8937 (msm_mdp.h, ion.h).

use std::ffi::{c_int, c_void};
use std::fs::OpenOptions;
use std::io::Error;
use std::os::fd::AsRawFd;
use std::thread::sleep;
use std::time::{Duration, Instant};

extern "C" {
    fn ioctl(fd: c_int, req: c_int, ...) -> c_int;
    fn mmap(addr: *mut c_void, len: usize, prot: c_int, flags: c_int, fd: c_int, off: i64) -> *mut c_void;
    fn close(fd: c_int) -> c_int;
}

const ION_IOC_ALLOC: u32 = 0xC018_4900;
const ION_SYSTEM_HEAP: u32 = 1 << 25;
// MSMFB_ATOMIC_COMMIT. Kernel ini menolak ioctl overlay lama (OVERLAY_SET/PLAY).
const ATOMIC_COMMIT: u32 = 3_221_771_136;
/// Pipe RGB yang menurut /sys/class/graphics/fb0/mdp/caps tidak dipakai display (ndx 16).
const PIPE_NDX: u32 = 16;
const MDP_RGBA_8888: u32 = 13;
const VIDIOC_QUERYCAP: u32 = 0x8068_5600;

const W: usize = 640;
const H: usize = 360;

fn call<T>(fd: c_int, req: u32, arg: *mut T, name: &str) -> Result<(), String> {
    if unsafe { ioctl(fd, req as c_int, arg) } < 0 {
        return Err(format!("{name}: {}", Error::last_os_error()));
    }
    Ok(())
}

fn put(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_ne_bytes());
}

/// Satu frame atomic. `layer` kosong berarti semua overlay kita dilepas.
fn commit(fb: c_int, layer: Option<&mut [u8; 192]>) -> Result<(), String> {
    // struct mdp_layer_commit (112 byte)
    let mut c = [0u8; 112];
    put(&mut c, 0, 0x0001_0000); // MDP_COMMIT_VERSION_1_0
    put(&mut c, 12, u32::MAX); // release_fence
    put(&mut c, 72, u32::MAX); // retire_fence
    let count = layer.is_some() as u32;
    let ptr = layer.as_ref().map_or(0, |l| l.as_ptr() as u64);
    c[48..56].copy_from_slice(&ptr.to_ne_bytes());
    put(&mut c, 56, count);
    let t = Instant::now();
    let res = call(fb, ATOMIC_COMMIT, c.as_mut_ptr(), "ATOMIC_COMMIT");
    if let Some(l) = layer {
        let code = i32::from_ne_bytes(l[160..164].try_into().unwrap());
        if code != 0 {
            println!("error_code layer: {code}");
        }
    }
    res?;
    println!("commit {:.2} ms", t.elapsed().as_secs_f64() * 1000.0);
    for off in [12, 72] {
        let fence = i32::from_ne_bytes(c[off..off + 4].try_into().unwrap());
        if fence >= 0 {
            unsafe { close(fence) };
        }
    }
    Ok(())
}

fn overlay(seconds: u64) -> Result<(), String> {
    let open = |p: &str| OpenOptions::new().read(true).write(true).open(p).map_err(|e| format!("{p}: {e}"));
    let (ion, fb) = (open("/dev/ion")?, open("/dev/fb0")?);
    let len = W * H * 4;

    // struct ion_allocation_data { u64 len; u32 heap_mask, flags, fd, unused; }
    let mut alloc = [len as u32, 0, ION_SYSTEM_HEAP, 0, 0, 0];
    call(ion.as_raw_fd(), ION_IOC_ALLOC, alloc.as_mut_ptr(), "ION_IOC_ALLOC")?;
    let buf_fd = alloc[4] as c_int;
    let map = unsafe { mmap(std::ptr::null_mut(), len, 3, 1, buf_fd, 0) };
    if map as isize == -1 {
        return Err(format!("mmap ION: {}", Error::last_os_error()));
    }
    let px = unsafe { std::slice::from_raw_parts_mut(map as *mut u32, W * H) };
    // Garis warna vertikal + bingkai putih (urutan byte R,G,B,A).
    let bars = [0xFF00_00FFu32, 0xFF00_FF00, 0xFFFF_0000, 0xFF00_FFFF, 0xFFFF_00FF, 0xFFFF_FF00];
    for y in 0..H {
        for x in 0..W {
            let edge = x < 8 || y < 8 || x >= W - 8 || y >= H - 8;
            px[y * W + x] = if edge { 0xFFFF_FFFF } else { bars[x * bars.len() / W] };
        }
    }

    // struct mdp_input_layer (192 byte); buffer mulai di offset 72.
    let mut l = [0u8; 192];
    put(&mut l, 4, PIPE_NDX);
    l[10] = 0xFF; // alpha
    l[12] = 1; // z_order di atas framebuffer
    put(&mut l, 16, u32::MAX); // tanpa color key
    put(&mut l, 24, 1); // BLEND_OP_OPAQUE
    for (base, x, y) in [(32usize, 0u32, 0u32), (48, 40, 460)] {
        put(&mut l, base, x);
        put(&mut l, base + 4, y);
        put(&mut l, base + 8, W as u32);
        put(&mut l, base + 12, H as u32);
    }
    let buf = 72;
    put(&mut l, buf, W as u32);
    put(&mut l, buf + 4, H as u32);
    put(&mut l, buf + 8, MDP_RGBA_8888);
    put(&mut l, buf + 12, buf_fd as u32); // planes[0].fd
    put(&mut l, buf + 20, (W * 4) as u32); // planes[0].stride
    put(&mut l, buf + 60, 1); // plane_count
    put(&mut l, buf + 64, 1); // comp_ratio 1/1
    put(&mut l, buf + 68, 1);
    put(&mut l, buf + 72, u32::MAX); // tanpa acquire fence

    let shown = commit(fb.as_raw_fd(), Some(&mut l)).map(|()| {
        println!("tampil selama {seconds} detik (fb0 tidak ditulis)");
        sleep(Duration::from_secs(seconds));
    });
    // Selalu lepaskan pipe, walaupun commit pertama gagal.
    let unset = commit(fb.as_raw_fd(), None);
    unsafe { close(buf_fd) };
    shown.and(unset)
}

fn video(path: &str) {
    let text = |b: &[u8]| String::from_utf8_lossy(b.split(|&c| c == 0).next().unwrap_or(b"")).into_owned();
    match OpenOptions::new().read(true).write(true).open(path) {
        Err(e) => println!("{path}: gagal dibuka: {e}"),
        Ok(f) => {
            let mut cap = [0u8; 104];
            match call(f.as_raw_fd(), VIDIOC_QUERYCAP, cap.as_mut_ptr(), "QUERYCAP") {
                Ok(()) => println!("{path}: driver={} card={}", text(&cap[0..16]), text(&cap[16..48])),
                Err(e) => println!("{path}: {e}"),
            }
        }
    }
}

/// `overlay-test video` atau `overlay-test overlay [detik]`, dipisah karena membuka
/// dekoder bisa menunggu lama bila firmware venus belum tersedia.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("video") {
        video("/dev/video32");
        video("/dev/video33");
        return;
    }
    let seconds = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(15u64).min(60);
    if let Err(e) = overlay(seconds) {
        println!("overlay GAGAL: {e}");
        std::process::exit(1);
    }
}
