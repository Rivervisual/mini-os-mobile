//! Recorder.
use super::formulir::{Formulir, Jenis, Kolom};
use super::{Aksi, Jembatan};
use crate::apps::layar::{rekam, RekamAksi as A};
use crate::apps::rekam::{self as logika, Rekam};
use crate::canvas::Backbuffer;
use crate::mini::modal::pilihan;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;

pub(super) struct L;

/// Rekaman yang sedang diganti namanya.
#[derive(Default)]
struct Ganti(usize);

impl MiniOs {
    fn lembar_rekam(&mut self, i: usize) {
        let isi = logika::baca(&self.prefs.kv);
        let Some((nama, detik)) = isi.get(i).cloned() else { return };
        let bagi = |os: &mut MiniOs, i: u32| {
            if let Some((n, d)) = logika::baca(&os.prefs.kv).into_iter().nth(i as usize) {
                os.bagikan("Share recording", format!("{n}, {}", logika::menit(d)));
            }
        };
        let hapus = |os: &mut MiniOs, i: u32| {
            os.simpanan::<Rekam>().main = None;
            let mut isi = logika::baca(&os.prefs.kv);
            let i = i as usize;
            if i < isi.len() {
                let x = isi.remove(i);
                logika::simpan(&mut os.prefs.kv, &isi);
                os.urungkan("Recording deleted", move |os| {
                    let mut isi = logika::baca(&os.prefs.kv);
                    isi.insert(i.min(isi.len()), x);
                    logika::simpan(&mut os.prefs.kv, &isi);
                });
            }
        };
        let n = i as u32;
        self.tanya(nama, logika::menit(detik), vec![
            pilihan(MiniIcon::Share, "Share", MiniAction::Fungsi(bagi, n)),
            pilihan(MiniIcon::Edit, "Rename", MiniAction::Fungsi(|os, i| os.ganti_nama_rekam(i as usize), n)),
            pilihan(MiniIcon::Trash, "Delete", MiniAction::Fungsi(hapus, n)),
        ]);
    }

    fn ganti_nama_rekam(&mut self, i: usize) {
        let Some((nama, _)) = logika::baca(&self.prefs.kv).into_iter().nth(i) else { return };
        self.simpanan::<Ganti>().0 = i;
        self.isi_formulir(Formulir::baru("Rename recording", vec![Kolom { label: "Name", isi: nama, jenis: Jenis::Teks }], |os, f| {
            let i = os.simpanan::<Ganti>().0;
            let mut isi = logika::baca(&os.prefs.kv);
            if let Some(r) = isi.get_mut(i) {
                r.0 = f.kolom[0].isi.trim().to_string();
                logika::simpan(&mut os.prefs.kv, &isi);
            }
        }));
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Recorder)
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let isi = logika::baca(&os.prefs.kv);
        let r = os.simpanan::<Rekam>();
        r.langkah(&isi);
        let data = r.data(&isi);
        os.pasang(bb, rekam(&data), (0.0, 1.0), Aksi::Rekam);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Rekam>().is_some_and(|r| r.mulai.is_some() || r.main.is_some())
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        let Some(Aksi::Rekam(A::Putar(i))) = os.ditahan(|a| matches!(a, Aksi::Rekam(A::Putar(_)))) else { return false };
        os.lembar_rekam(i as usize);
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Rekam(A::Rekam) => {
                let mut isi = logika::baca(&os.prefs.kv);
                os.simpanan::<Rekam>().tekan(&mut isi);
                logika::simpan(&mut os.prefs.kv, &isi);
            }
            Aksi::Rekam(A::Putar(i)) => os.simpanan::<Rekam>().putar(i as usize),
            _ => {}
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.dispatch(MiniAction::OpenApp(MiniAppId::Recorder));
        logika::simpan(&mut os.prefs.kv, &[("Rapat tim".into(), 754), ("Ide lagu".into(), 96), ("Catatan suara".into(), 38)]);
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn rekam_lalu_hapus_dan_urungkan() {
        let mut hp = Hp::baru("rekam");
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Recorder));
        hp.diam();
        hp.ketuk(Aksi::Rekam(A::Rekam));
        hp.ketuk(Aksi::Rekam(A::Rekam));
        assert_eq!(logika::baca(&hp.os.prefs.kv).len(), 1);
        hp.os.lembar_rekam(0);
        hp.os.dispatch(MiniAction::ModalItem(2));
        assert!(logika::baca(&hp.os.prefs.kv).is_empty());
        hp.os.dispatch(MiniAction::Undo);
        assert_eq!(logika::baca(&hp.os.prefs.kv).len(), 1);
    }
}
