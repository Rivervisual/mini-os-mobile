//! Layar `Settings → Hardware → Gyro Live`: telemetri & visual realtime
//! lewat 1 pintu `os_hal::sensor::stream_accel_gyro(50, ...)`.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
#[cfg(target_os = "linux")]
use std::sync::Once;
#[cfg(target_os = "linux")]
use std::time::Instant;

use super::{Aksi, Jembatan};
use crate::apps::layar::{gyro, GyroAksi as A, GyroData};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAppId, SettingsPage};
use crate::mini::MiniOs;

pub(super) struct L;

static AKTIF: AtomicBool = AtomicBool::new(false);
static AX: AtomicU32 = AtomicU32::new(0);
static AY: AtomicU32 = AtomicU32::new(0);
static AZ: AtomicU32 = AtomicU32::new(0);
static GX: AtomicU32 = AtomicU32::new(0);
static GY: AtomicU32 = AtomicU32::new(0);
static GZ: AtomicU32 = AtomicU32::new(0);
static DT_US: AtomicU32 = AtomicU32::new(0);
static SAMPLES: AtomicU64 = AtomicU64::new(0);
static BACKEND: AtomicU8 = AtomicU8::new(0); // 0=waiting, 1=ADSP QRTR, 2=MTK misc
#[cfg(target_os = "linux")]
static STARTED: Once = Once::new();

#[derive(Default)]
struct State {
    tare_x: f32,
    tare_y: f32,
    tare_set: bool,
    peak_g: f32,
}

fn pastikan_poller() {
    #[cfg(target_os = "linux")]
    STARTED.call_once(|| {
        std::thread::Builder::new()
            .name("gyro-live".into())
            .spawn(|| loop {
                if !AKTIF.load(Ordering::Relaxed) {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    continue;
                }
                let mut last_tick: Option<Instant> = None;
                let res = os_hal::sensor::stream_accel_gyro(50, |backend, accel, gyro| {
                    let b_id = match backend {
                        os_hal::sensor::SensorBackend::QcomAdsp => 1,
                        os_hal::sensor::SensorBackend::MtkMisc => 2,
                    };
                    BACKEND.store(b_id, Ordering::Relaxed);
                    let has_any = accel.is_some() || gyro.is_some();
                    if has_any {
                        let now = Instant::now();
                        if let Some(prev) = last_tick {
                            let us = now.duration_since(prev).as_micros().min(500_000) as u32;
                            DT_US.store(us, Ordering::Relaxed);
                        }
                        last_tick = Some(now);
                        SAMPLES.fetch_add(1, Ordering::Relaxed);
                    }
                    if let Some(a) = accel {
                        AX.store(a.x.to_bits(), Ordering::Relaxed);
                        AY.store(a.y.to_bits(), Ordering::Relaxed);
                        AZ.store(a.z.to_bits(), Ordering::Relaxed);
                    }
                    if let Some(g) = gyro {
                        GX.store(g.x.to_bits(), Ordering::Relaxed);
                        GY.store(g.y.to_bits(), Ordering::Relaxed);
                        GZ.store(g.z.to_bits(), Ordering::Relaxed);
                    }
                    AKTIF.load(Ordering::Relaxed)
                });
                if res.is_none() {
                    BACKEND.store(0, Ordering::Relaxed);
                    std::thread::sleep(std::time::Duration::from_millis(300));
                }
            })
            .ok();
    });
}

fn ld(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

/// Konversi nilai gyro `-3.5..=3.5 rad/s` ke `(offset_pct, len_pct)` berpusat di `0.50`.
fn bar_gyro(v: f32) -> (f32, f32) {
    let frac = (v / 3.5).clamp(-1.0, 1.0) * 0.5;
    if frac >= 0.0 {
        (0.5, frac.max(0.01))
    } else {
        ((0.5 + frac).max(0.0), (-frac).max(0.01))
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        let ya = os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::Gyro;
        AKTIF.store(ya, Ordering::Relaxed);
        if ya {
            pastikan_poller();
        }
        ya
    }

    fn bergerak(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::Gyro
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let ax = ld(&AX);
        let ay = ld(&AY);
        let az = ld(&AZ);
        let gx = ld(&GX);
        let gy = ld(&GY);
        let gz = ld(&GZ);
        let samples = SAMPLES.load(Ordering::Relaxed);
        let dt_us = DT_US.load(Ordering::Relaxed);
        let gmag = (gx * gx + gy * gy + gz * gz).sqrt();
        let amag = (ax * ax + ay * ay + az * az).sqrt();

        let st = os.simpanan::<State>();
        if gmag > st.peak_g {
            st.peak_g = gmag;
        }
        let peak_g = st.peak_g;
        let tare_set = st.tare_set;
        let tx = ax - st.tare_x;
        let ty = ay - st.tare_y;

        let (dot_x, dot_y) = if BACKEND.load(Ordering::Relaxed) == 2 {
            // Pada begonia / MTK portrait standar: X = kiri/kanan, Y = atas/bawah.
            (
                (0.5 + (-tx / 9.81).clamp(-1.0, 1.0) * 0.42).clamp(0.08, 0.92),
                (0.5 + (ty / 9.81).clamp(-1.0, 1.0) * 0.42).clamp(0.08, 0.92),
            )
        } else {
            // Pada Redmi 3S (land): miring kiri/kanan pada -Y, maju/mundur pada X.
            (
                (0.5 + (-ty / 9.81).clamp(-1.0, 1.0) * 0.42).clamp(0.08, 0.92),
                (0.5 + (tx / 9.81).clamp(-1.0, 1.0) * 0.42).clamp(0.08, 0.92),
            )
        };

        let (gx_off, gx_len) = bar_gyro(gx);
        let (gy_off, gy_len) = bar_gyro(gy);
        let (gz_off, gz_len) = bar_gyro(gz);

        let (subjudul, rate_txt) = if samples > 0 && dt_us > 0 {
            let ms = dt_us as f32 / 1000.0;
            let hz = 1_000_000.0 / dt_us as f32;
            let src = if BACKEND.load(Ordering::Relaxed) == 2 { "MTK sensor" } else { "ADSP SNS_SMGR" };
            (format!("{src} live • {:.1} ms", ms), format!("{:.1} Hz", hz))
        } else {
            let src = if BACKEND.load(Ordering::Relaxed) == 2 {
                "Waiting for MTK sensor..."
            } else {
                "Waiting for sensor stream..."
            };
            (src.into(), "0.0 Hz".into())
        };

        let data = GyroData {
            subjudul,
            rate_txt,
            sample_txt: format!("{samples} samples"),
            dot_x,
            dot_y,
            gyro_mag: format!("|ω| {gmag:.2}"),
            gx_off,
            gx_len,
            gx_txt: format!("{gx:+.2}"),
            gy_off,
            gy_len,
            gy_txt: format!("{gy:+.2}"),
            gz_off,
            gz_len,
            gz_txt: format!("{gz:+.2}"),
            acc_mag: format!("|a| {amag:.2}"),
            ax_txt: format!("{ax:+.2}"),
            ay_txt: format!("{ay:+.2}"),
            az_txt: format!("{az:+.2}"),
            peak_txt: format!("Peak |ω| {peak_g:.2}"),
            tare_txt: if tare_set { "Tare: on".into() } else { "Tare: off".into() },
        };
        os.pasang(bb, gyro(&data), (0.0, 0.0), Aksi::Gyro);
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Gyro(a) = aksi else { return };
        match a {
            A::Zero => {
                let st = os.simpanan::<State>();
                st.tare_x = ld(&AX);
                st.tare_y = ld(&AY);
                st.tare_set = true;
            }
            A::Reset => {
                let st = os.simpanan::<State>();
                st.peak_g = 0.0;
                st.tare_x = 0.0;
                st.tare_y = 0.0;
                st.tare_set = false;
                SAMPLES.store(0, Ordering::Relaxed);
            }
            A::Tutup => {
                AKTIF.store(false, Ordering::Relaxed);
                os.settings_page = SettingsPage::Hardware;
            }
        }
    }

    fn kembali(&self, os: &mut MiniOs) -> bool {
        AKTIF.store(false, Ordering::Relaxed);
        os.settings_page = SettingsPage::Hardware;
        true
    }
}
