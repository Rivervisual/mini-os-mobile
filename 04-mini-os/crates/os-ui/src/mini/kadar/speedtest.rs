//! Layar `Settings → Wi-Fi → Speed test`: uji Ping, Jitter, Packet Loss, Download, dan Upload
//! murni di Rust (`std::net::TcpStream` HTTP/1.1 ke `speed.cloudflare.com:80`).
//! Seluruh I/O jaringan berjalan di thread background; `gambar()` hanya membaca snapshot atomik.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::{Aksi, Jembatan};
use crate::apps::layar::{speedtest, SpeedtestAksi as A, SpeedtestData};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId, SettingsPage};
use crate::mini::MiniOs;

pub(super) struct L;

const HOST: &str = "speed.cloudflare.com";
const PORT: u16 = 80;
const PING_COUNT: usize = 5;
const DOWN_BYTES: usize = 10_000_000;
const UP_BYTES: usize = 4_000_000;
const CHUNK_SIZE: usize = 64 * 1024;
const MAX_PHASE_SECS: f32 = 8.0;

// Fase: 0=Idle, 1=Ping, 2=Download, 3=Upload, 4=Done, 5=Error, 6=Cancelled
const PHASE_IDLE: u8 = 0;
const PHASE_PING: u8 = 1;
const PHASE_DOWN: u8 = 2;
const PHASE_UP: u8 = 3;
const PHASE_DONE: u8 = 4;
const PHASE_ERR: u8 = 5;
const PHASE_CANCEL: u8 = 6;

static RUNNING: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);
static PHASE: AtomicU8 = AtomicU8::new(PHASE_IDLE);
static LIVE_MBPS: AtomicU32 = AtomicU32::new(0);
static PING_MS: AtomicU32 = AtomicU32::new(0);
static JITTER_MS: AtomicU32 = AtomicU32::new(0);
static LOSS_PCT: AtomicU32 = AtomicU32::new(0);
static DL_MBPS: AtomicU32 = AtomicU32::new(0);
static UL_MBPS: AtomicU32 = AtomicU32::new(0);
static PROGRESS: AtomicU32 = AtomicU32::new(0);
static HAS_PING: AtomicBool = AtomicBool::new(false);
static HAS_DL: AtomicBool = AtomicBool::new(false);
static HAS_UL: AtomicBool = AtomicBool::new(false);

#[derive(Default, Clone)]
struct Meta {
    server: String,
    public_ip: String,
    status: String,
}

fn meta() -> &'static Mutex<Meta> {
    static M: OnceLock<Mutex<Meta>> = OnceLock::new();
    M.get_or_init(|| {
        Mutex::new(Meta {
            server: "Cloudflare".into(),
            public_ip: "--".into(),
            status: "Tap Start to run test".into(),
        })
    })
}

fn set_meta_status(s: impl Into<String>) {
    if let Ok(mut m) = meta().lock() {
        m.status = s.into();
    }
}

fn set_f32(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}

fn get_f32(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

fn reset_metrics() {
    PHASE.store(PHASE_IDLE, Ordering::Relaxed);
    set_f32(&LIVE_MBPS, 0.0);
    set_f32(&PING_MS, 0.0);
    set_f32(&JITTER_MS, 0.0);
    set_f32(&LOSS_PCT, 0.0);
    set_f32(&DL_MBPS, 0.0);
    set_f32(&UL_MBPS, 0.0);
    set_f32(&PROGRESS, 0.0);
    HAS_PING.store(false, Ordering::Relaxed);
    HAS_DL.store(false, Ordering::Relaxed);
    HAS_UL.store(false, Ordering::Relaxed);
    if let Ok(mut m) = meta().lock() {
        m.server = "Cloudflare".into();
        m.public_ip = "--".into();
        m.status = "Tap Start to run test".into();
    }
}

fn parse_headers(buf: &[u8]) -> (usize, Option<String>, Option<String>) {
    let mut header_end = 0usize;
    for i in 0..buf.len().saturating_sub(3) {
        if &buf[i..i + 4] == b"\r\n\r\n" {
            header_end = i + 4;
            break;
        }
    }
    let mut colo = None;
    let mut ip = None;
    if header_end > 0 {
        let txt = String::from_utf8_lossy(&buf[..header_end]);
        for line in txt.lines() {
            if let Some((k, v)) = line.split_once(':') {
                let kl = k.trim().to_ascii_lowercase();
                let vl = v.trim();
                if kl == "cf-meta-colo" && !vl.is_empty() {
                    colo = Some(vl.to_string());
                } else if kl == "cf-meta-ip" && !vl.is_empty() {
                    ip = Some(vl.to_string());
                }
            }
        }
    }
    (header_end, colo, ip)
}

fn run_speed_test() {
    let addr_res = (HOST, PORT).to_socket_addrs();
    let Some(addr) = addr_res.ok().and_then(|mut it| it.find(|a| a.is_ipv4()).or_else(|| (HOST, PORT).to_socket_addrs().ok().and_then(|mut i| i.next()))) else {
        PHASE.store(PHASE_ERR, Ordering::Relaxed);
        set_meta_status("DNS lookup failed");
        RUNNING.store(false, Ordering::Relaxed);
        return;
    };

    // 1. Ping, Jitter, Packet Loss (5x TCP connect RTT)
    PHASE.store(PHASE_PING, Ordering::Relaxed);
    set_meta_status("Measuring latency...");
    let mut rtts = Vec::with_capacity(PING_COUNT);
    let mut failed = 0usize;
    for i in 0..PING_COUNT {
        if CANCEL.load(Ordering::Relaxed) {
            PHASE.store(PHASE_CANCEL, Ordering::Relaxed);
            set_meta_status("Test stopped");
            RUNNING.store(false, Ordering::Relaxed);
            return;
        }
        let t0 = Instant::now();
        match TcpStream::connect_timeout(&addr, Duration::from_secs(2)) {
            Ok(s) => {
                let ms = t0.elapsed().as_secs_f32() * 1000.0;
                rtts.push(ms);
                drop(s);
            }
            Err(_) => {
                failed += 1;
            }
        }
        set_f32(&PROGRESS, ((i + 1) as f32 / PING_COUNT as f32) * 0.15);
        std::thread::sleep(Duration::from_millis(80));
    }

    if rtts.is_empty() {
        PHASE.store(PHASE_ERR, Ordering::Relaxed);
        set_meta_status("Cannot reach server");
        set_f32(&LOSS_PCT, 100.0);
        HAS_PING.store(true, Ordering::Relaxed);
        RUNNING.store(false, Ordering::Relaxed);
        return;
    }

    let avg_ping = rtts.iter().sum::<f32>() / rtts.len() as f32;
    let jitter = if rtts.len() >= 2 {
        let mut diffs = 0.0f32;
        for w in rtts.windows(2) {
            diffs += (w[1] - w[0]).abs();
        }
        diffs / (rtts.len() - 1) as f32
    } else {
        0.0
    };
    let loss = (failed as f32 / PING_COUNT as f32) * 100.0;
    set_f32(&PING_MS, avg_ping);
    set_f32(&JITTER_MS, jitter);
    set_f32(&LOSS_PCT, loss);
    HAS_PING.store(true, Ordering::Relaxed);

    // 2. Download (HTTP GET /__down?bytes=10000000)
    PHASE.store(PHASE_DOWN, Ordering::Relaxed);
    set_meta_status("Testing download speed...");
    set_f32(&LIVE_MBPS, 0.0);
    let dl_ok = (|| -> Result<(), ()> {
        let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(4)).map_err(|_| ())?;
        stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
        stream.set_write_timeout(Some(Duration::from_secs(5))).ok();
        let req = format!(
            "GET /__down?bytes={DOWN_BYTES} HTTP/1.1\r\nHost: {HOST}\r\nUser-Agent: MiniOS-SpeedTest/1.0\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(req.as_bytes()).map_err(|_| ())?;

        let mut buf = vec![0u8; CHUNK_SIZE];
        let mut hdr_buf = Vec::with_capacity(2048);
        let mut hdr_done = false;
        let mut body_bytes = 0u64;
        let start = Instant::now();

        loop {
            if CANCEL.load(Ordering::Relaxed) {
                return Err(());
            }
            if start.elapsed().as_secs_f32() > MAX_PHASE_SECS {
                break;
            }
            match stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if !hdr_done {
                        hdr_buf.extend_from_slice(&buf[..n]);
                        let (end, colo, ip) = parse_headers(&hdr_buf);
                        if end > 0 {
                            hdr_done = true;
                            body_bytes += (hdr_buf.len() - end) as u64;
                            if let Ok(mut m) = meta().lock() {
                                if let Some(c) = colo {
                                    m.server = format!("Cloudflare ({c})");
                                }
                                if let Some(p) = ip {
                                    m.public_ip = p;
                                }
                            }
                        } else if hdr_buf.len() > 16 * 1024 {
                            return Err(());
                        }
                    } else {
                        body_bytes += n as u64;
                    }
                    let elapsed = start.elapsed().as_secs_f32().max(0.05);
                    let mbps = (body_bytes as f32 * 8.0) / (elapsed * 1_000_000.0);
                    set_f32(&LIVE_MBPS, mbps);
                    set_f32(&DL_MBPS, mbps);
                    HAS_DL.store(true, Ordering::Relaxed);
                    let frac = (body_bytes as f32 / DOWN_BYTES as f32)
                        .max(elapsed / MAX_PHASE_SECS)
                        .clamp(0.0, 1.0);
                    set_f32(&PROGRESS, 0.15 + frac * 0.45);
                }
                Err(_) => break,
            }
        }
        if body_bytes == 0 {
            return Err(());
        }
        Ok(())
    })();

    if CANCEL.load(Ordering::Relaxed) {
        PHASE.store(PHASE_CANCEL, Ordering::Relaxed);
        set_meta_status("Test stopped");
        RUNNING.store(false, Ordering::Relaxed);
        return;
    }
    if dl_ok.is_err() {
        PHASE.store(PHASE_ERR, Ordering::Relaxed);
        set_meta_status("Download test failed");
        RUNNING.store(false, Ordering::Relaxed);
        return;
    }

    // 3. Upload (HTTP POST /__up)
    PHASE.store(PHASE_UP, Ordering::Relaxed);
    set_meta_status("Testing upload speed...");
    set_f32(&LIVE_MBPS, 0.0);
    let ul_ok = (|| -> Result<(), ()> {
        let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(4)).map_err(|_| ())?;
        stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
        stream.set_write_timeout(Some(Duration::from_secs(5))).ok();
        let req = format!(
            "POST /__up HTTP/1.1\r\nHost: {HOST}\r\nUser-Agent: MiniOS-SpeedTest/1.0\r\nContent-Type: application/octet-stream\r\nContent-Length: {UP_BYTES}\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(req.as_bytes()).map_err(|_| ())?;

        let payload = vec![0x5Au8; CHUNK_SIZE];
        let mut sent = 0usize;
        let start = Instant::now();
        while sent < UP_BYTES {
            if CANCEL.load(Ordering::Relaxed) {
                return Err(());
            }
            if start.elapsed().as_secs_f32() > MAX_PHASE_SECS {
                break;
            }
            let n = (UP_BYTES - sent).min(CHUNK_SIZE);
            match stream.write(&payload[..n]) {
                Ok(0) => break,
                Ok(w) => {
                    sent += w;
                    let elapsed = start.elapsed().as_secs_f32().max(0.05);
                    let mbps = (sent as f32 * 8.0) / (elapsed * 1_000_000.0);
                    set_f32(&LIVE_MBPS, mbps);
                    set_f32(&UL_MBPS, mbps);
                    HAS_UL.store(true, Ordering::Relaxed);
                    let frac = (sent as f32 / UP_BYTES as f32)
                        .max(elapsed / MAX_PHASE_SECS)
                        .clamp(0.0, 1.0);
                    set_f32(&PROGRESS, 0.60 + frac * 0.40);
                }
                Err(_) => break,
            }
        }
        let mut resp = [0u8; 256];
        let _ = stream.read(&mut resp);
        if sent == 0 {
            return Err(());
        }
        Ok(())
    })();

    if CANCEL.load(Ordering::Relaxed) {
        PHASE.store(PHASE_CANCEL, Ordering::Relaxed);
        set_meta_status("Test stopped");
    } else if ul_ok.is_err() {
        PHASE.store(PHASE_ERR, Ordering::Relaxed);
        set_meta_status("Upload test failed");
    } else {
        PHASE.store(PHASE_DONE, Ordering::Relaxed);
        set_f32(&PROGRESS, 1.0);
        set_f32(&LIVE_MBPS, get_f32(&DL_MBPS));
        set_meta_status("Complete");
    }
    RUNNING.store(false, Ordering::Relaxed);
}

fn mulai_tes() {
    if RUNNING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return;
    }
    CANCEL.store(false, Ordering::Relaxed);
    reset_metrics();
    PHASE.store(PHASE_PING, Ordering::Relaxed);
    set_meta_status("Connecting to server...");
    std::thread::Builder::new()
        .name("wifi-speedtest".into())
        .spawn(run_speed_test)
        .ok();
}

fn hentikan_tes() {
    CANCEL.store(true, Ordering::Relaxed);
}

fn bar_mbps(v: f32) -> f32 {
    if v <= 0.0 {
        return 0.0;
    }
    // Skala logaritmik ringan: 1 Mbps ~ 0.14, 10 Mbps ~ 0.45, 100 Mbps ~ 1.0
    ((v + 1.0).log10() / 101.0f32.log10()).clamp(0.03, 1.0)
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::SpeedTest
    }

    fn bergerak(&self, os: &MiniOs) -> bool {
        self.aktif(os) && RUNNING.load(Ordering::Relaxed)
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let phase = PHASE.load(Ordering::Relaxed);
        let running = RUNNING.load(Ordering::Relaxed);
        let live = get_f32(&LIVE_MBPS);
        let ping = get_f32(&PING_MS);
        let jitter = get_f32(&JITTER_MS);
        let loss = get_f32(&LOSS_PCT);
        let dl = get_f32(&DL_MBPS);
        let ul = get_f32(&UL_MBPS);
        let prog = get_f32(&PROGRESS).clamp(0.0, 1.0);
        let (server, public_ip, status_txt) = meta()
            .lock()
            .map(|m| (m.server.clone(), m.public_ip.clone(), m.status.clone()))
            .unwrap_or_else(|_| ("Cloudflare".into(), "--".into(), String::new()));

        let phase_txt = match phase {
            PHASE_PING => "PING",
            PHASE_DOWN => "DOWNLOAD",
            PHASE_UP => "UPLOAD",
            PHASE_DONE => "DONE",
            PHASE_ERR => "ERROR",
            PHASE_CANCEL => "STOPPED",
            _ => "READY",
        };

        let ssid = os.hw.wifi_connected_ssid.as_deref();
        let conn_txt = match (os.wifi, ssid) {
            (true, Some(s)) => s.trim().to_string(),
            (true, None) => "Wi-Fi (ready)".into(),
            (false, _) => "Wi-Fi off".into(),
        };
        let subjudul = match ssid {
            Some(s) if os.wifi => format!("{} • {HOST}", s.trim()),
            _ => format!("No SSID • {HOST}"),
        };

        let data = SpeedtestData {
            subjudul,
            phase_txt: phase_txt.into(),
            speed_big: format!("{live:.1}"),
            prog_pct: prog,
            server_txt: format!("Server: {server}"),
            loss_txt: if HAS_PING.load(Ordering::Relaxed) {
                format!("Loss: {loss:.0}%")
            } else {
                "Loss: --".into()
            },
            ping_txt: if HAS_PING.load(Ordering::Relaxed) && ping > 0.0 {
                format!("{ping:.1} ms")
            } else {
                "-- ms".into()
            },
            jitter_txt: if HAS_PING.load(Ordering::Relaxed) {
                format!("{jitter:.1} ms")
            } else {
                "-- ms".into()
            },
            dl_txt: if HAS_DL.load(Ordering::Relaxed) {
                format!("{dl:.1} Mbps")
            } else {
                "-- Mbps".into()
            },
            ul_txt: if HAS_UL.load(Ordering::Relaxed) {
                format!("{ul:.1} Mbps")
            } else {
                "-- Mbps".into()
            },
            dl_bar: if HAS_DL.load(Ordering::Relaxed) { bar_mbps(dl) } else { 0.0 },
            ul_bar: if HAS_UL.load(Ordering::Relaxed) { bar_mbps(ul) } else { 0.0 },
            conn_txt,
            ip_txt: public_ip,
            status_txt,
            btn_txt: if running {
                "Stop"
            } else if phase == PHASE_DONE {
                "Run again"
            } else {
                "Start"
            }
            .into(),
        };
        os.pasang(bb, speedtest(&data), (0.0, 0.0), Aksi::Speedtest);
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Speedtest(a) = aksi else { return };
        match a {
            A::Mulai => {
                if RUNNING.load(Ordering::Relaxed) {
                    hentikan_tes();
                } else {
                    mulai_tes();
                }
            }
            A::Reset => {
                if RUNNING.load(Ordering::Relaxed) {
                    hentikan_tes();
                } else {
                    reset_metrics();
                }
            }
            A::Kembali => {
                if RUNNING.load(Ordering::Relaxed) {
                    hentikan_tes();
                }
                os.dispatch(MiniAction::NavBack);
            }
        }
    }
}
