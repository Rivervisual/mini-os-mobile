use super::{Aksi, Jembatan};
use crate::apps::layar::{settingsbattery, SettingsbatteryAksi as A, SettingsbatteryData, SettingsbatteryPakai};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId, SettingsPage};
use crate::mini::{system, MiniOs};

/// Tinggi grafik 140 px, 100% = 130 px.
const PUNCAK: f32 = 130.0 / 140.0;
/// Bagian lebar grafik untuk waktu yang sudah lewat.
const KINI: f32 = 17.0 * 13.4 / 360.0;

/// Menit sampai habis menurut penurunan yang tercatat; `None` bila belum cukup data.
fn sisa_menit(riwayat: &[u8]) -> Option<u32> {
    let (awal, akhir) = (*riwayat.first()?, *riwayat.last()?);
    let turun = f32::from(awal.checked_sub(akhir).filter(|&t| t > 0)?);
    Some((f32::from(akhir) / (turun / (riwayat.len() - 1) as f32)) as u32)
}

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::Battery
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let baterai = os.hw.battery.as_ref().map(|b| (b.capacity_pct, b.charging, b.status.clone()));
        let riwayat = &os.content.battery_history;
        let habis = sisa_menit(riwayat).filter(|m| *m < 48 * 60);
        let sub = match (&baterai, habis) {
            (None, _) => "No battery reading".to_string(),
            (Some((_, false, _)), Some(m)) => {
                let jam = (system::epoch_secs() / 60 + u64::from(m)) as i64 + i64::from(os.prefs.tz_hours) * 60;
                let jam = jam.rem_euclid(1440);
                format!("Lasts until about {:02}:{:02}", jam / 60, jam % 60)
            }
            (Some((_, _, status)), _) => status.clone(),
        };
        let kini = baterai.as_ref().map_or(0.0, |b| f32::from(b.0) / 100.0);
        let mut lalu: Vec<f32> = riwayat.iter().map(|&v| f32::from(v) / 100.0 * PUNCAK).collect();
        if lalu.len() < 2 {
            lalu = vec![kini * PUNCAK; 2];
        }
        let hemat = os.opsi("hemat", 0) != 0;
        // belum ada hitungan daya per app: barisnya waktu layar hari ini
        let semua = os.pakai_hari_ini();
        let jumlah = semua.iter().map(|p| p.menit).sum::<u32>().max(1) as f32;
        let pakai = semua.into_iter().take(3).map(|p| SettingsbatteryPakai {
            ikon: p.ikon,
            sub: format!("{} min", p.menit),
            isi: (p.menit as f32 / jumlah * 2.0).min(1.0),
            nama: p.nama,
        });
        let data = SettingsbatteryData {
            sub,
            persen: baterai.as_ref().map_or("--".into(), |b| b.0.to_string()),
            ada_nanti: baterai.as_ref().is_some_and(|b| !b.1),
            kini_x: KINI,
            nanti_w: 1.0 - KINI,
            nanti: vec![kini * PUNCAK, 8.0 / 140.0],
            lalu,
            ada_titik: baterai.is_some(),
            titik_x: KINI,
            titik_y: 1.0 - kini * PUNCAK,
            pakai: pakai.collect(),
            hemat,
            tombol: format!("Battery saver {}", if hemat { "on" } else { "off" }),
        };
        os.pasang(bb, settingsbattery(&data), (0.0, 1.0), Aksi::Settingsbattery);
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Settingsbattery(a) = aksi else { return };
        match a {
            A::Kembali => os.dispatch(MiniAction::NavBack),
            A::Batas => os.dispatch(MiniAction::Settings(SettingsPage::Limits)),
            A::Hemat => {
                let n = 1 - os.opsi("hemat", 0).min(1);
                os.dispatch(MiniAction::Opsi("hemat", n));
            }
        }
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.potret_halaman("battery");
        os.content.battery_history = vec![100, 98, 97, 96, 95, 93, 90, 88, 83, 80, 78, 76, 71, 68, 67, 66, 65, 64];
        os.debug_hardware(|hw| hw.battery = Some(os_hal::power::BatteryStatus { name: "uji".into(), capacity_pct: 64, status: "Lasts until about 02:00".into(), charging: false }));
        for (kunci, menit) in [("Phone", 41), ("Music", 27), ("Photos", 18), ("Notes", 14)] {
            os.catat_contoh(kunci, menit);
        }
    }
}

#[cfg(test)]
mod uji {
    #[test]
    fn perkiraan_habis() {
        // turun 10% dalam 20 menit, sisa 60%: 120 menit lagi
        let riwayat: Vec<u8> = (0..=20).map(|i| 70 - i / 2).collect();
        assert_eq!(super::sisa_menit(&riwayat), Some(120));
        assert_eq!(super::sisa_menit(&[50, 50, 50]), None);
    }
}
