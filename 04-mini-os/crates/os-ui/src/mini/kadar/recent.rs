//! Phone, tab riwayat: panjang isi baris = lama bicara.
use super::{Aksi, Jembatan};
use crate::apps::layar::{recent, RecentAksi as A, RecentData};
use crate::apps::phone as logika;
use crate::apps::riwayat::{self, Jenis};
use crate::canvas::Backbuffer;
use crate::mini::modal::pilihan;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;

pub(super) struct L;

impl MiniOs {
    fn indeks_nomor(&self, nomor: &str) -> Option<usize> {
        self.prefs.contacts.iter().position(|k| logika::angka(&k.1) == logika::angka(nomor))
    }

    fn lembar_riwayat(&mut self, i: usize) {
        let Some(r) = self.riwayat().into_iter().nth(i) else { return };
        let nama = self.nama_nomor(&r.nomor).unwrap_or(r.nomor);
        let telepon = |os: &mut MiniOs, i: u32| {
            if let Some(r) = os.riwayat().into_iter().nth(i as usize) {
                os.mulai_bicara(r.nomor, Jenis::Keluar);
            }
        };
        let pesan = |os: &mut MiniOs, i: u32| {
            if let Some(r) = os.riwayat().into_iter().nth(i as usize) {
                let siapa = os.nama_nomor(&r.nomor).unwrap_or(r.nomor);
                os.buka_utas(&siapa);
            }
        };
        let buang = |os: &mut MiniOs, i: u32| {
            let lama = os.prefs.kv.get("phone.riwayat").cloned().unwrap_or_default();
            let mut semua = os.riwayat();
            semua.remove(i as usize);
            os.prefs.kv.insert("phone.riwayat".into(), riwayat::tulis(&semua));
            os.urungkan("Call removed", move |os| drop(os.prefs.kv.insert("phone.riwayat".into(), lama)));
        };
        let n = i as u32;
        self.tanya(nama, "", vec![
            pilihan(MiniIcon::Phone, "Call", MiniAction::Fungsi(telepon, n)),
            pilihan(MiniIcon::Messages, "Message", MiniAction::Fungsi(pesan, n)),
            pilihan(MiniIcon::Trash, "Remove from recents", MiniAction::Fungsi(buang, n)),
        ]);
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Phone) && os.app_pivot == 1
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let baris = logika::data_riwayat(&os.riwayat(), |n| os.nama_nomor(n));
        os.pasang(bb, recent(&RecentData { kosong: baris.is_empty(), baris }), (0.0, 1.0), Aksi::Recent);
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        match os.ditahan(|a| matches!(a, Aksi::Recent(A::Buka(_)))) {
            Some(Aksi::Recent(A::Buka(i))) => os.lembar_riwayat(i as usize),
            _ => return false,
        }
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Recent(A::Tab(i)) => os.dispatch(MiniAction::SetPivot(i as usize)),
            Aksi::Recent(A::Buka(i)) => {
                let Some(r) = os.riwayat().into_iter().nth(i as usize) else { return };
                match os.indeks_nomor(&r.nomor) {
                    Some(k) => super::person::buka_orang(os, k),
                    None => os.dispatch(MiniAction::PhoneRedial(i as usize)),
                }
            }
            _ => {}
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.dispatch(MiniAction::OpenApp(MiniAppId::Phone));
        os.app_pivot = 1;
        if keadaan == "isi" {
            super::contacts::contoh(os);
            let r = [("555 0101", Jenis::Masuk, 12), ("555 0177", Jenis::Keluar, 4), ("555 0142", Jenis::TakTerjawab, 0), ("555 0101", Jenis::Keluar, 21), ("555 0163", Jenis::Masuk, 2)]
                .map(|(n, jenis, menit)| riwayat::Panggilan { nomor: n.into(), jenis, menit, waktu: 0 });
            os.prefs.kv.insert("phone.riwayat".into(), riwayat::tulis(&r));
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn riwayat_ketuk_kontak_dan_pindah_tab() {
        let mut hp = Hp::baru("recent");
        L.potret(&mut hp.os, "isi");
        hp.diam();
        hp.ketuk(Aksi::Recent(A::Buka(0)));
        assert_eq!(hp.os.app_pivot, 3);
        hp.os.app_pivot = 1;
        hp.diam();
        hp.ketuk(Aksi::Recent(A::Tab(0)));
        assert_eq!(hp.os.app_pivot, 0);
    }
}
