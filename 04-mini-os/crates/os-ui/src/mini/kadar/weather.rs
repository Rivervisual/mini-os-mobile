//! Weather: geser mendatar menunjuk jam. Belum ada layanan prakiraan, jadi memuat selalu berakhir gagal.
use super::formulir::{Formulir, Jenis, Kolom};
use super::{Aksi, Jembatan};
use crate::apps::cuaca::{self as logika, Cuaca};
use crate::apps::layar::{weather, WeatherAksi as A};
use crate::canvas::Backbuffer;
use crate::mini::modal::pilihan;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

pub(super) struct L;

impl MiniOs {
    fn lembar_kota(&mut self) {
        let (semua, kini) = logika::kota(&self.prefs.kv);
        let ganti = |os: &mut MiniOs, i: u32| {
            if let Some(k) = logika::kota(&os.prefs.kv).0.get(i as usize) {
                logika::pilih_kota(&mut os.prefs.kv, k);
            }
        };
        let tambah = |os: &mut MiniOs, _: u32| {
            let kolom = vec![Kolom { label: "City", isi: String::new(), jenis: Jenis::Teks }];
            os.isi_formulir(Formulir { selesai: "Add", ..Formulir::baru("Add a city", kolom, |os, f| logika::pilih_kota(&mut os.prefs.kv, &f.kolom[0].isi)) });
        };
        let mut items: Vec<_> = semua
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let mut p = pilihan(MiniIcon::Location, k.clone(), MiniAction::Fungsi(ganti, i as u32));
                p.nilai = if *k == kini { "Shown" } else { "" };
                p
            })
            .collect();
        items.push(pilihan(MiniIcon::Plus, "Add a city", MiniAction::Fungsi(tambah, 0)));
        self.tanya("City", "No forecast service is connected yet", items);
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Weather)
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let jam = (os.local_secs().rem_euclid(86_400) / 3600) as usize;
        let kota = logika::kota(&os.prefs.kv).1;
        let layar = os.height as f32 / SKALA;
        let d = os.simpanan::<Cuaca>().data(kota, jam, layar);
        os.pasang(bb, weather(&d), (0.0, 1.0), Aksi::Weather);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Cuaca>().is_some_and(|c| c.muat.is_some())
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        let selesai = os.simpanan::<Cuaca>().selesai();
        if selesai && os.simpanan::<Cuaca>().prakiraan.is_some() {
            os.show_toast("Weather updated");
        }
        selesai
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, x: i32, _dx: i32, _dy: i32) -> bool {
        let bagian = x as f32 / os.width as f32;
        let c = os.simpanan::<Cuaca>();
        if aksi.is_some() || c.prakiraan.is_none() || c.muat.is_some() {
            return false;
        }
        c.tunjuk(bagian);
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Weather(A::Kota) => os.lembar_kota(),
            Aksi::Weather(A::Muat) => os.simpanan::<Cuaca>().muat_ulang(),
            _ => {}
        }
    }
    fn tutup(&self, os: &mut MiniOs) {
        let c = os.simpanan::<Cuaca>();
        (c.muat, c.jam) = (None, None);
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.locked = false;
        os.active_app = Some(MiniAppId::Weather);
        let c = os.simpanan::<Cuaca>();
        match keadaan {
            "gagal" => {}
            "memuat" => c.muat_ulang(),
            _ => {
                c.prakiraan = Some(logika::contoh());
                c.jam = Some(15);
            }
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn cuaca_gagal_lalu_digeser() {
        let mut hp = Hp::baru("weather");
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Weather));
        hp.diam();
        hp.os.lembar_kota();
        hp.os.dispatch(MiniAction::ModalItem(1));
        assert_eq!(logika::kota(&hp.os.prefs.kv).1, "Sabang");
        hp.os.simpanan::<Cuaca>().prakiraan = Some(logika::contoh());
        hp.diam();
        hp.geser((200, 700), (470, 700));
        assert_eq!(hp.os.simpanan::<Cuaca>().jam, Some(15));
        assert!(hp.os.debug_kadar(Aksi::Weather(A::Muat)).is_some());
    }
}
