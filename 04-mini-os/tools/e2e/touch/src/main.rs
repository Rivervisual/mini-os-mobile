//! Sentuhan tiruan untuk uji otomatis: menulis event MT ke node evdev layar sentuh.
//! `touch tap X Y` | `touch swipe X1 Y1 X2 Y2 MS`  (koordinat layar 720x1280) | `touch power` | `touch watch DETIK`

use std::ffi::{c_int, c_ulong};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::fd::AsRawFd;
use std::thread::sleep;
use std::time::Duration;

extern "C" {
    fn ioctl(fd: c_int, req: c_int, ...) -> c_int;
}

/// EVIOCGABS(axis): _IOR('E', 0x40 + axis, struct input_absinfo /* 24 byte */)
fn abs_max(f: &File, axis: c_ulong) -> Option<i32> {
    let mut info = [0i32; 6];
    let req = 0x8018_4540u32 + axis as u32;
    let rc = unsafe { ioctl(f.as_raw_fd(), req as c_int, info.as_mut_ptr()) };
    (rc == 0 && info[2] > 0).then_some(info[2])
}

fn emit(f: &mut File, kind: u16, code: u16, value: i32) {
    let mut e = [0u8; 24];
    e[16..18].copy_from_slice(&kind.to_ne_bytes());
    e[18..20].copy_from_slice(&code.to_ne_bytes());
    e[20..24].copy_from_slice(&value.to_ne_bytes());
    f.write_all(&e).expect("tulis evdev");
}

/// Tekan tombol Power (KEY_POWER=116) pada perangkat PON.
fn power() {
    let mut f = (0..16)
        .find_map(|i| {
            let name = std::fs::read_to_string(format!("/sys/class/input/event{i}/device/name")).ok()?;
            name.contains("pon").then(|| OpenOptions::new().write(true).open(format!("/dev/input/event{i}")).ok())?
        })
        .expect("tombol power tidak ditemukan");
    for v in [1, 0] {
        emit(&mut f, 1, 116, v);
        emit(&mut f, 0, 0, 0);
        sleep(Duration::from_millis(80));
    }
}

/// Potret saat layar macet: thread yang sedang jalan (R) atau tertahan di kernel (D), plus beban GPU.
fn snapshot() {
    let rd = |p: String| std::fs::read_to_string(p).unwrap_or_default().trim().to_string();
    let mut list = Vec::new();
    for p in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let pid = p.file_name().to_string_lossy().into_owned();
        if !pid.bytes().all(|b| b.is_ascii_digit()) || pid == std::process::id().to_string() {
            continue;
        }
        for t in std::fs::read_dir(format!("/proc/{pid}/task")).into_iter().flatten().flatten() {
            let dir = t.path().display().to_string();
            let stat = rd(format!("{dir}/stat"));
            let state = stat.rsplit(") ").next().and_then(|r| r.chars().next()).unwrap_or('?');
            if state == 'R' || state == 'D' {
                list.push(format!("{state}:{}/{}:{}", rd(format!("/proc/{pid}/comm")), rd(format!("{dir}/comm")), rd(format!("{dir}/wchan"))));
            }
        }
    }
    let avail = rd("/proc/meminfo".into()).lines().find(|l| l.starts_with("MemAvailable")).unwrap_or("").to_string();
    println!("   gpu={} {avail} [{}]", rd("/sys/class/kgsl/kgsl-3d0/gpubusy".into()), list.join(" | "));
}

/// Rekam jari vs layar: kapan jari bergerak, dan kapan isi halaman fb yang tampil berubah.
fn watch(secs: u64) {
    use std::io::Read;
    use std::os::unix::fs::{FileExt, OpenOptionsExt};
    const O_NONBLOCK: i32 = 0x800;
    let mut ev = (0..16)
        .find_map(|i| {
            let f = OpenOptions::new().read(true).custom_flags(O_NONBLOCK).open(format!("/dev/input/event{i}")).ok()?;
            abs_max(&f, 53).map(|_| f)
        })
        .expect("layar sentuh tidak ditemukan");
    let fb = File::open("/dev/fb0").expect("fb0");
    let start = std::time::Instant::now();
    let (mut down, mut last_move, mut last_change, mut hash) = (false, 0u128, 0u128, 0u64);
    let (mut worst, mut stalls, mut changes, mut touched) = (0u128, 0u32, 0u32, 0u128);
    let mut prev = 0u128;
    let mut row = [0u8; 2880];
    let mut buf = [0u8; 24 * 64];
    while start.elapsed().as_secs() < secs {
        sleep(Duration::from_millis(12));
        let now = start.elapsed().as_millis();
        while let Ok(n) = ev.read(&mut buf) {
            if n == 0 {
                break;
            }
            for e in buf[..n].chunks_exact(24) {
                let kind = u16::from_ne_bytes([e[16], e[17]]);
                let code = u16::from_ne_bytes([e[18], e[19]]);
                let value = i32::from_ne_bytes([e[20], e[21], e[22], e[23]]);
                match (kind, code) {
                    (3, 57) => down = value >= 0,
                    (3, 54) => last_move = now,
                    _ => {}
                }
            }
        }
        let pan = std::fs::read_to_string("/sys/class/graphics/fb0/pan").unwrap_or_default();
        let y: u64 = pan.trim().split(',').nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
        let mut h = 0xcbf29ce484222325u64;
        for r in (60..1180).step_by(16) {
            if fb.read_exact_at(&mut row, (y + r) * 2944).is_ok() {
                for px in row.chunks_exact(32) {
                    h = (h ^ u32::from_ne_bytes([px[0], px[1], px[2], px[3]]) as u64).wrapping_mul(0x100000001b3);
                }
            }
        }
        let moving = down && now.saturating_sub(last_move) < 60;
        if moving {
            touched += now - prev;
        }
        if h != hash {
            hash = h;
            last_change = now;
            changes += 1;
        } else if moving && now - last_change > 150 {
            if now - last_change > worst {
                worst = now - last_change;
            }
            println!("t={now}ms diam={}ms jari-bergerak", now - last_change);
            snapshot();
            stalls += 1;
            sleep(Duration::from_millis(100));
        }
        if !moving {
            // Jeda tanpa gerakan jari tidak dihitung sebagai macet.
            last_change = last_change.max(now.saturating_sub(30));
        }
        prev = now;
    }
    println!("RINGKAS jari_bergerak={touched}ms gambar_berubah={changes}x macet={stalls} terlama={worst}ms");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("watch") {
        return watch(std::env::args().nth(2).and_then(|v| v.parse().ok()).unwrap_or(30));
    }
    if std::env::args().nth(1).as_deref() == Some("power") {
        return power();
    }
    let (mut dev, mx, my) = (0..16)
        .find_map(|i| {
            let f = OpenOptions::new().read(true).write(true).open(format!("/dev/input/event{i}")).ok()?;
            let (x, y) = (abs_max(&f, 53)?, abs_max(&f, 54)?);
            Some((f, x, y))
        })
        .expect("layar sentuh tidak ditemukan");
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| a[i].parse::<i32>().expect("angka");
    let (from, to, ms) = match a.first().map(String::as_str) {
        Some("tap") => ((n(1), n(2)), (n(1), n(2)), 60),
        Some("swipe") => ((n(1), n(2)), (n(3), n(4)), n(5)),
        _ => panic!("pakai: tap X Y | swipe X1 Y1 X2 Y2 MS"),
    };
    let put = |dev: &mut File, x: i32, y: i32| {
        emit(dev, 3, 53, x * mx / 720);
        emit(dev, 3, 54, y * my / 1280);
    };
    emit(&mut dev, 3, 47, 0);
    emit(&mut dev, 3, 57, std::process::id() as i32);
    put(&mut dev, from.0, from.1);
    emit(&mut dev, 1, 330, 1);
    emit(&mut dev, 0, 0, 0);
    let steps = (ms / 8).max(1);
    for s in 1..=steps {
        sleep(Duration::from_millis(8));
        put(&mut dev, from.0 + (to.0 - from.0) * s / steps, from.1 + (to.1 - from.1) * s / steps);
        emit(&mut dev, 0, 0, 0);
    }
    emit(&mut dev, 3, 57, -1);
    emit(&mut dev, 1, 330, 0);
    emit(&mut dev, 0, 0, 0);
}
