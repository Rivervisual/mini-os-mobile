use super::{Aksi, Jembatan};
use crate::apps::layar::{power, PowerAksi as A, PowerData};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAction;
use crate::mini::MiniOs;
use mini_view::SKALA;

/// Menu daya: terbuka, baris yang sedang ditarik, dan isinya (0..1).
#[derive(Default)]
pub(in crate::mini) struct Daya {
    pub buka: bool,
    tarik: Option<(u32, f32)>,
}

/// Mockup: geser 320 px CSS = penuh; dilepas sesudah 95% menjalankan.
const PENUH: f32 = 320.0;
const CUKUP: f32 = 0.95;

fn data(baterai: Option<u8>, menit: u64, tarik: Option<(u32, f32)>) -> PowerData {
    let isi = |i| tarik.filter(|t| t.0 == i).map_or(0.0, |t| t.1);
    let ket = |i| if isi(i) >= CUKUP { "Release now" } else { "Drag right until full" }.to_string();
    let lama = (menit > 0).then(|| format!("on for {} h {} min", menit / 60, menit % 60));
    let bagian: Vec<String> = baterai.map(|b| format!("{b}% battery")).into_iter().chain(lama).collect();
    PowerData { ket: bagian.join(", "), isi0: isi(0), ket0: ket(0), isi1: isi(1), ket1: ket(1) }
}

impl MiniOs {
    pub(in crate::mini) fn daya_terbuka(&self) -> bool {
        self.kadar_simpanan_baca::<Daya>().is_some_and(|d| d.buka)
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.daya_terbuka()
    }
    fn lapisan(&self) -> u8 {
        3
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        // selagi menu terbuka, hanya menu yang bisa disentuh
        os.hits.clear();
        os.sliders.clear();
        os.notes.rects.clear();
        let baterai = os.hw.battery.as_ref().map(|b| b.capacity_pct);
        let tarik = os.simpanan::<Daya>().tarik;
        let d = data(baterai, os.stats.uptime_secs / 60, tarik);
        os.pasang(bb, power(&d), (0.0, 1.0), Aksi::Power);
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        os.simpanan::<Daya>().tarik = match aksi {
            Some(Aksi::Power(A::Baris(i))) => Some((i, 0.0)),
            _ => None,
        };
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, dx: i32, _dy: i32) -> bool {
        if !matches!(aksi, Some(Aksi::Power(A::Baris(_)))) {
            return false;
        }
        if let Some(t) = &mut os.simpanan::<Daya>().tarik {
            t.1 = (dx as f32 / SKALA / PENUH).clamp(0.0, 1.0);
        }
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        let Some((baris, isi)) = os.simpanan::<Daya>().tarik.take() else { return false };
        if isi >= CUKUP {
            // tarikan penuh sudah menjadi konfirmasinya
            os.simpanan::<Daya>().buka = false;
            os.matikan(baris == 1);
        }
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Power(A::Kunci) => {
                os.simpanan::<Daya>().buka = false;
                os.dispatch(MiniAction::Lock);
            }
            Aksi::Power(A::Tangkap) => {
                os.simpanan::<Daya>().buka = false;
                os.tangkap_layar();
            }
            Aksi::Power(A::Batal) => os.simpanan::<Daya>().buka = false,
            _ => {}
        }
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        os.simpanan::<Daya>().buka = false;
        true
    }
    fn tutup(&self, os: &mut MiniOs) {
        os.simpanan::<Daya>().buka = false;
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.locked = false;
        os.debug_hardware(|hw| {
            hw.battery = Some(os_hal::power::BatteryStatus { name: "battery".into(), capacity_pct: 64, status: String::new(), charging: false })
        });
        os.open_power_menu();
        // sesudah menu dibuka, karena membukanya membaca uptime yang sebenarnya
        os.stats.uptime_secs = 3 * 3600 + 12 * 60;
    }
}

pub(super) struct L;

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;
    use crate::SystemAction;

    #[test]
    fn harus_ditarik_penuh_dan_bisa_saat_terkunci() {
        let mut hp = Hp::baru("power");
        hp.os.open_power_menu();
        hp.diam();
        let (_, y) = hp.os.debug_kadar(Aksi::Power(A::Baris(0))).expect("baris daya");
        hp.geser((60, y), (400, y));
        assert!(hp.os.daya_terbuka(), "setengah jalan tidak mematikan");
        assert!(matches!(hp.os.take_system_action(), SystemAction::None));
        hp.geser((40, y), (690, y));
        assert!(matches!(hp.os.take_system_action(), SystemAction::Poweroff));
        assert!(!hp.os.daya_terbuka());
        hp.os.tutup_layar("mati");
        hp.os.lock_now();
        hp.os.set_screen_off(false);
        hp.os.open_power_menu();
        hp.diam();
        hp.ketuk(Aksi::Power(A::Tangkap));
        assert!(!hp.os.daya_terbuka() && hp.os.di_atas("potong") && hp.os.locked);
        hp.os.tutup_layar("potong");
        hp.os.open_power_menu();
        hp.diam();
        hp.ketuk(Aksi::Power(A::Batal));
        assert!(!hp.os.daya_terbuka() && hp.os.locked);
    }
}
