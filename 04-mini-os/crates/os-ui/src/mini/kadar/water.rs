use super::{Aksi, Jembatan};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;
use crate::apps::layar::{water, WaterAksi as A};
use crate::apps::water::{self as logika, catat, ringkas_minggu, target};
use crate::mini::modal::{pilihan, Pilihan};
use crate::mini::state::MiniAction;
use mini_ui_kit::MiniIcon;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
#[cfg(target_os = "linux")]
use std::sync::Once;

pub(super) struct L;

static SENSOR_AKTIF: AtomicBool = AtomicBool::new(false);
static TILT_X_BITS: AtomicU32 = AtomicU32::new(0);
static GRAV_Y_BITS: AtomicU32 = AtomicU32::new(0x411c_f5c3); // 9.81f32
static GYRO_MAG_BITS: AtomicU32 = AtomicU32::new(0);
#[cfg(target_os = "linux")]
static SENSOR_START: Once = Once::new();

fn pastikan_poller() {
    #[cfg(target_os = "linux")]
    SENSOR_START.call_once(|| {
        std::thread::Builder::new()
            .name("water-gyro".into())
            .spawn(|| loop {
                if !SENSOR_AKTIF.load(Ordering::Relaxed) {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                    continue;
                }
                let res = os_hal::sensor::stream_accel_gyro(50, |_backend, accel, gyro| {
                    if let Some(a) = accel {
                        let (mx, my) = os_hal::device::Device::get().map_accel_dot(a.x, a.y);
                        TILT_X_BITS.store((mx * 9.81).to_bits(), Ordering::Relaxed);
                        GRAV_Y_BITS.store((my * 9.81).to_bits(), Ordering::Relaxed);
                    }
                    if let Some(g) = gyro {
                        let mag = (g.x * g.x + g.y * g.y + g.z * g.z).sqrt();
                        GYRO_MAG_BITS.store(mag.to_bits(), Ordering::Relaxed);
                    }
                    SENSOR_AKTIF.load(Ordering::Relaxed)
                });
                if res.is_none() {
                    std::thread::sleep(std::time::Duration::from_millis(300));
                }
            })
            .ok();
    });
}

fn lembar_target(os: &mut MiniOs) {
    let kini = target(&os.prefs.kv);
    let pasang = |os: &mut MiniOs, n: u32| {
        os.prefs.kv.insert(logika::KUNCI_TARGET.into(), n.to_string());
        os.prefs.water = os.prefs.water.min(n);
    };
    let items = [6, 8, 10, 12]
        .map(|n| Pilihan { nilai: if n == kini { "Now" } else { "" }, ..pilihan(MiniIcon::Water, format!("{n} cups"), MiniAction::Fungsi(pasang, n)) })
        .into();
    let pesan = ringkas_minggu(&os.prefs.kv);
    os.tanya("Daily goal", pesan, items);
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        let ya = os.active_app == Some(MiniAppId::Health);
        SENSOR_AKTIF.store(ya, Ordering::Relaxed);
        if ya {
            pastikan_poller();
        }
        ya
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let hari = os.local_secs().div_euclid(86_400);
        os.prefs.water = catat(&mut os.prefs.kv, hari, os.prefs.water);
        os.water.target = target(&os.prefs.kv);
        let tx = f32::from_bits(TILT_X_BITS.load(Ordering::Relaxed));
        let gy = f32::from_bits(GRAV_Y_BITS.load(Ordering::Relaxed));
        let gm = f32::from_bits(GYRO_MAG_BITS.load(Ordering::Relaxed));
        os.water.set_motion_2d(tx, gy, gm);
        let geser = os.water.gerak.geser();
        os.pasang(bb, water(&os.water.data(os.prefs.water)), geser, Aksi::Water);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.water.gerak.jalan() || os.prefs.water > 0
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        if aksi.is_none() {
            os.water.pegang(os.prefs.water);
        }
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, _dx: i32, dy: i32) -> bool {
        if aksi.is_some() {
            return false;
        }
        os.water.tarik(&mut os.prefs.water, dy as f32 * super::TINGGI_DESAIN / os.height as f32);
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        os.water.lepas();
        false
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Water(A::Tambah) => os.water.ubah(&mut os.prefs.water, 1),
            Aksi::Water(A::Kurang) => os.water.ubah(&mut os.prefs.water, -1),
            Aksi::Water(A::Goal) => lembar_target(os),
            _ => {}
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.dispatch(crate::mini::state::MiniAction::OpenApp(MiniAppId::Health));
        os.prefs.water = keadaan.parse().unwrap();
    }
}
