//! Contacts: daftar A sampai Z atau petak menurut lama bicara. Dipakai app Contacts dan tab orang di Phone.
use super::formulir::{Formulir, Jenis, Kolom};
use super::{Aksi, Jembatan};
use crate::apps::layar::{contacts, ContactsAksi as A};
use crate::apps::phone::{self as logika, Kontak, Tambahan, Tampil};
use crate::apps::riwayat;
use crate::canvas::Backbuffer;
use crate::mini::modal::pilihan;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

pub(super) struct L;

const PETAK: &str = "kontak_petak";

/// Yang sedang dicari.
#[derive(Default)]
struct Cari(String);

impl MiniOs {
    pub(in crate::mini) fn kontak(&self) -> Vec<Kontak> {
        logika::daftar(&self.prefs.contacts, &self.prefs.kv, &self.riwayat())
    }

    fn kolom_kontak(nama: String, nomor: String, x: Tambahan) -> Vec<Kolom> {
        let kolom = |label, isi, jenis| Kolom { label, isi, jenis };
        vec![
            kolom("Name", nama, Jenis::Teks),
            kolom("Phone number", nomor, Jenis::Angka),
            kolom("Email", x.email, Jenis::Teks),
            kolom("Address", x.alamat, Jenis::Teks),
            kolom("Note", x.catatan, Jenis::Teks),
        ]
    }

    /// Simpan isian kontak; `lama` = kontak yang diganti.
    fn simpan_kontak(&mut self, f: Formulir, lama: Option<usize>) -> usize {
        let b = |i: usize| f.kolom[i].isi.trim().to_string();
        let mut x = Tambahan { suka: false, email: b(2), alamat: b(3), catatan: b(4) };
        if let Some((nama, _)) = lama.filter(|&i| i < self.prefs.contacts.len()).map(|i| self.prefs.contacts.remove(i)) {
            x.suka = Tambahan::baca(&self.prefs.kv, &nama).suka;
            self.prefs.kv.remove(&logika::kunci(&nama));
        }
        x.simpan(&mut self.prefs.kv, &b(0));
        self.prefs.contacts.push((b(0), b(1)));
        self.prefs.contacts.sort_by_key(|c| c.0.to_lowercase());
        self.prefs.contacts.iter().position(|c| *c == (b(0), b(1))).unwrap_or(0)
    }

    pub(in crate::mini) fn kontak_baru(&mut self, nomor: String) {
        let simpan = |os: &mut MiniOs, f: Formulir| {
            let nama = f.kolom[0].isi.trim().to_string();
            os.simpan_kontak(f, None);
            os.show_toast(format!("{nama} saved"));
        };
        let kolom = Self::kolom_kontak(String::new(), nomor, Tambahan::default());
        self.isi_formulir(Formulir { sub: "Only the name is needed".into(), wajah: true, ..Formulir::baru("New contact", kolom, simpan) });
    }

    pub(in crate::mini) fn ubah_kontak(&mut self, i: usize) {
        let Some((nama, nomor)) = self.prefs.contacts.get(i).cloned() else { return };
        let x = Tambahan::baca(&self.prefs.kv, &nama);
        self.simpanan::<super::person::Orang>().0 = i;
        let simpan = |os: &mut MiniOs, f: Formulir| {
            let i = os.simpanan::<super::person::Orang>().0;
            let baru = os.simpan_kontak(f, Some(i));
            os.simpanan::<super::person::Orang>().0 = baru;
        };
        let hapus = |os: &mut MiniOs, _: Formulir| {
            let i = os.simpanan::<super::person::Orang>().0;
            os.kadar_kembali();
            os.hapus_kontak(i);
        };
        self.isi_formulir(Formulir { wajah: true, hapus: Some(hapus), ..Formulir::baru("Edit contact", Self::kolom_kontak(nama, nomor, x), simpan) });
    }

    pub(in crate::mini) fn hapus_kontak(&mut self, i: usize) {
        if i >= self.prefs.contacts.len() {
            return;
        }
        let k = self.prefs.contacts.remove(i);
        let kunci = logika::kunci(&k.0);
        let x = self.prefs.kv.remove(&kunci);
        self.urungkan(format!("{} deleted", k.0), move |os| {
            os.prefs.contacts.insert(i.min(os.prefs.contacts.len()), k);
            if let Some(x) = x {
                os.prefs.kv.insert(kunci, x);
            }
        });
    }

    pub(in crate::mini) fn suka_kontak(&mut self, i: usize) {
        let Some((nama, _)) = self.prefs.contacts.get(i).cloned() else { return };
        let mut x = Tambahan::baca(&self.prefs.kv, &nama);
        x.suka ^= true;
        x.simpan(&mut self.prefs.kv, &nama);
    }

    pub(in crate::mini) fn telepon_kontak(&mut self, i: usize) {
        if let Some((_, nomor)) = self.prefs.contacts.get(i).cloned() {
            self.mulai_bicara(nomor, riwayat::Jenis::Keluar);
        }
    }

    pub(in crate::mini) fn pesan_kontak(&mut self, i: usize) {
        if let Some((nama, _)) = self.prefs.contacts.get(i).cloned() {
            self.buka_utas(&nama);
        }
    }

    fn lembar_kontak(&mut self, i: usize) {
        let Some((nama, nomor)) = self.prefs.contacts.get(i).cloned() else { return };
        let suka = Tambahan::baca(&self.prefs.kv, &nama).suka;
        let n = i as u32;
        self.tanya(nama, nomor, vec![
            pilihan(MiniIcon::Phone, "Call", MiniAction::Fungsi(|os, i| os.telepon_kontak(i as usize), n)),
            pilihan(MiniIcon::Messages, "Message", MiniAction::Fungsi(|os, i| os.pesan_kontak(i as usize), n)),
            pilihan(MiniIcon::Heart, if suka { "Remove from favourites" } else { "Add to favourites" }, MiniAction::Fungsi(|os, i| os.suka_kontak(i as usize), n)),
            pilihan(MiniIcon::Trash, "Delete", MiniAction::Fungsi(|os, i| os.hapus_kontak(i as usize), n)),
        ]);
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Phone) && os.app_pivot == 2 || os.active_app == Some(MiniAppId::Contacts) && os.app_pivot != 3
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let ketik = os.teks_ketik();
        if ketik.is_some() {
            os.simpanan::<Cari>().0 = os.ketik.isi.clone();
        }
        let cari = os.simpanan::<Cari>().0.clone();
        let kontak = os.kontak();
        let data = logika::data_daftar(&kontak, Tampil {
            cari: &cari,
            ketik,
            petak: os.opsi(PETAK, 0) == 1,
            tab: os.active_app == Some(MiniAppId::Phone),
            lebar: os.width as f32 / SKALA - 20.0,
            layar: os.height as f32 / SKALA,
        });
        os.pasang(bb, contacts(&data), (0.0, 1.0), Aksi::Contacts);
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        match os.ditahan(|a| matches!(a, Aksi::Contacts(A::Orang(_)))) {
            Some(Aksi::Contacts(A::Orang(i))) => os.lembar_kontak(i as usize),
            _ => return false,
        }
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Contacts(a) = aksi else { return };
        match a {
            A::Orang(i) => super::person::buka_orang(os, i as usize),
            A::Cari => {
                let isi = os.simpanan::<Cari>().0.clone();
                os.kadar_gulir = 0.0;
                os.mulai_ketik(isi, 30, |os| os.close_keyboard());
            }
            A::Tampil => {
                os.kadar_gulir = 0.0;
                let kini = os.opsi(PETAK, 0);
                os.dispatch(MiniAction::Opsi(PETAK, 1 - kini));
            }
            A::Baru => os.kontak_baru(String::new()),
            A::Tab(i) => {
                os.close_keyboard();
                os.dispatch(MiniAction::SetPivot(i as usize));
            }
        }
    }
    fn di_dalam(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Cari>().is_some_and(|c| !c.0.is_empty())
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        if os.kb_field.is_some() {
            os.close_keyboard();
            return true;
        }
        !std::mem::take(&mut os.simpanan::<Cari>().0).is_empty()
    }
    fn tutup(&self, os: &mut MiniOs) {
        os.simpanan::<Cari>().0.clear();
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.dispatch(MiniAction::OpenApp(if keadaan == "telepon" { MiniAppId::Phone } else { MiniAppId::Contacts }));
        if keadaan == "telepon" {
            os.app_pivot = 2;
        }
        contoh(os);
        if keadaan == "petak" {
            os.dispatch(MiniAction::Opsi(PETAK, 1));
        }
    }
}

/// Kontak contoh mockup, untuk potret.
#[cfg(any(test, feature = "contoh"))]
pub(super) fn contoh(os: &mut MiniOs) {
    let orang = [
        ("Ayu Lestari", "555 0142", 7), ("Budi Santoso", "555 0177", 5), ("Citra", "555 0119", 4), ("Dimas", "555 0163", 3),
        ("Eka Putri", "555 0128", 3), ("Fajar", "555 0190", 2), ("Gita", "555 0155", 2), ("Ibu", "555 0101", 9),
    ];
    os.prefs.contacts = orang.map(|(a, b, _)| (a.into(), b.into())).to_vec();
    for i in [0, 7] {
        os.suka_kontak(i);
    }
    let r: Vec<_> = orang.iter().map(|o| riwayat::Panggilan { nomor: o.1.into(), jenis: riwayat::Jenis::Masuk, menit: o.2, waktu: 0 }).collect();
    os.prefs.kv.insert("phone.riwayat".into(), riwayat::tulis(&r));
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::apps::layar::FormulirAksi as F;
    use crate::mini::kadar_tests::Hp;
    use crate::mini::keyboard::Key;

    #[test]
    fn kontak_dibuat_dicari_disukai() {
        let mut hp = Hp::baru("contacts");
        hp.os.prefs.contacts.clear();
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Contacts));
        hp.diam();
        hp.ketuk(Aksi::Contacts(A::Baru));
        hp.ketuk(Aksi::Formulir(F::Isi(0)));
        for c in "Ibu".chars() {
            hp.os.press_key(Key::Char(c));
        }
        hp.os.close_keyboard();
        hp.diam();
        hp.ketuk(Aksi::Formulir(F::Simpan));
        assert_eq!(hp.os.prefs.contacts, [("Ibu".to_string(), String::new())]);
        hp.os.suka_kontak(0);
        assert!(hp.os.kontak()[0].suka);
        hp.ketuk(Aksi::Contacts(A::Cari));
        hp.os.press_key(Key::Char('z'));
        hp.diam();
        assert!(hp.os.debug_kadar(Aksi::Contacts(A::Orang(0))).is_none());
        hp.os.dispatch(MiniAction::NavBack);
        hp.os.dispatch(MiniAction::NavBack);
        hp.diam();
        hp.ketuk(Aksi::Contacts(A::Orang(0)));
        assert_eq!(hp.os.app_pivot, 3);
        hp.os.hapus_kontak(0);
        hp.os.dispatch(MiniAction::Undo);
        assert!(hp.os.kontak()[0].suka, "favorit ikut kembali");
    }
}
