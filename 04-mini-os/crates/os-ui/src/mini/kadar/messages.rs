//! Messages: panjang isi baris = panjang percakapan; di dalamnya gelembung dan kolom ketik.
use super::{Aksi, Jembatan};
use crate::apps::layar::{messages, MessagesAksi as A, MessagesBaris, MessagesData, MessagesGelembung};
use crate::apps::pesan::{self, Utas};
use crate::apps::riwayat::Jenis;
use crate::canvas::Backbuffer;
use crate::mini::modal::pilihan;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

pub(super) struct L;

const PANJANG: usize = 160;
/// Gulir sejauh ini berarti "paling bawah"; `pasang` membatasinya.
const BAWAH: f32 = 1e6;

#[derive(Default)]
struct Buka {
    siapa: Option<String>,
    draf: String,
}

impl MiniOs {
    pub(in crate::mini) fn percakapan(&self) -> Vec<Utas> {
        pesan::baca(&self.prefs.kv)
    }

    pub(in crate::mini) fn buka_utas(&mut self, siapa: &str) {
        if self.active_app != Some(MiniAppId::Messages) {
            self.dispatch(MiniAction::OpenApp(MiniAppId::Messages));
        }
        let mut semua = self.percakapan();
        if let Some(u) = semua.iter_mut().find(|u| u.siapa == siapa && u.baru > 0) {
            u.baru = 0;
            pesan::simpan(&mut self.prefs.kv, &semua);
        }
        *self.simpanan() = Buka { siapa: Some(siapa.into()), draf: String::new() };
        self.kadar_gulir = BAWAH;
    }

    fn nomor_dari(&self, siapa: &str) -> String {
        self.prefs.contacts.iter().find(|k| k.0 == siapa).map_or(siapa.to_string(), |k| k.1.clone())
    }

    fn kirim_draf(&mut self) {
        let b = self.simpanan::<Buka>();
        let (Some(siapa), draf) = (b.siapa.clone(), b.draf.trim().to_string()) else { return };
        if draf.is_empty() {
            return;
        }
        b.draf.clear();
        if self.kb_field == Some(crate::mini::state::Field::Ketik) {
            self.mulai_ketik(String::new(), PANJANG, |os| os.kirim_draf());
        }
        let nomor = self.nomor_dari(&siapa);
        self.kirim_pesan(&nomor, &draf);
        self.kadar_gulir = BAWAH;
    }

    fn lembar_pilih_orang(&mut self) {
        let items: Vec<_> = self
            .kontak()
            .iter()
            .take(7)
            .map(|k| pilihan(MiniIcon::User, k.nama.clone(), MiniAction::Fungsi(|os, i| os.pesan_kontak(i as usize), k.i as u32)))
            .collect();
        let pesan = if items.is_empty() { "Add a contact first" } else { "" };
        self.tanya("New message to", pesan, items);
    }

    fn lembar_utas(&mut self, i: usize) {
        let Some(u) = self.percakapan().into_iter().nth(i) else { return };
        let telepon = |os: &mut MiniOs, i: u32| {
            if let Some(u) = os.percakapan().into_iter().nth(i as usize) {
                let nomor = os.nomor_dari(&u.siapa);
                os.mulai_bicara(nomor, Jenis::Keluar);
            }
        };
        let hapus = |os: &mut MiniOs, i: u32| os.ubah_utas("Conversation deleted", |v| drop(v.remove(i as usize)));
        self.tanya(u.siapa, "", vec![
            pilihan(MiniIcon::Phone, "Call", MiniAction::Fungsi(telepon, i as u32)),
            pilihan(MiniIcon::Trash, "Delete conversation", MiniAction::Fungsi(hapus, i as u32)),
        ]);
    }

    fn lembar_gelembung(&mut self, i: usize) {
        let Some(teks) = self.utas_buka().and_then(|u| u.isi.into_iter().nth(i)).map(|p| p.1) else { return };
        let salin = |os: &mut MiniOs, i: u32| {
            os.clipboard = os.utas_buka().and_then(|u| u.isi.into_iter().nth(i as usize)).map_or(String::new(), |p| p.1);
            os.show_toast("Copied");
        };
        let hapus = |os: &mut MiniOs, i: u32| {
            let siapa = os.simpanan::<Buka>().siapa.clone();
            os.ubah_utas("Message deleted", move |v| {
                if let Some(u) = v.iter_mut().find(|u| Some(&u.siapa) == siapa.as_ref()) {
                    u.isi.remove(i as usize);
                }
            });
        };
        self.tanya("Message", teks, vec![
            pilihan(MiniIcon::Copy, "Copy", MiniAction::Fungsi(salin, i as u32)),
            pilihan(MiniIcon::Trash, "Delete", MiniAction::Fungsi(hapus, i as u32)),
        ]);
    }

    fn utas_buka(&self) -> Option<Utas> {
        let siapa = self.kadar_simpanan_baca::<Buka>()?.siapa.as_ref()?;
        self.percakapan().into_iter().find(|u| u.siapa == *siapa)
    }

    /// Ubah percakapan, dengan "Undo" yang mengembalikan semuanya.
    fn ubah_utas(&mut self, pesan_undo: &str, ubah: impl FnOnce(&mut Vec<Utas>)) {
        let mut semua = self.percakapan();
        let lama = semua.clone();
        ubah(&mut semua);
        pesan::simpan(&mut self.prefs.kv, &semua);
        self.urungkan(pesan_undo, move |os| pesan::simpan(&mut os.prefs.kv, &lama));
    }
}

fn kosong() -> MessagesData {
    MessagesData {
        daftar: false, baris: Vec::new(), belum: String::new(), kosong: false, utas: false, tinggi: 0.0, gelembung: Vec::new(),
        nama: String::new(), mengetik: false, depan: String::new(), belakang: String::new(), petunjuk: false,
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Messages)
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let ketik = os.teks_ketik();
        if ketik.is_some() {
            os.simpanan::<Buka>().draf = os.ketik.isi.clone();
        }
        let Some(siapa) = os.simpanan::<Buka>().siapa.clone() else {
            let semua = os.percakapan();
            let maks = semua.iter().map(|u| u.isi.len()).max().unwrap_or(1).max(1) as f32;
            let data = MessagesData {
                daftar: true,
                belum: semua.iter().map(|u| u.baru).sum::<u32>().to_string(),
                kosong: semua.is_empty(),
                baris: semua
                    .iter()
                    .enumerate()
                    .map(|(i, u)| MessagesBaris {
                        i: i as f32,
                        nama: u.siapa.clone(),
                        akhir: u.isi.last().map_or("No messages yet".into(), |p| p.1.clone()),
                        baru: if u.baru > 0 { u.baru.to_string() } else { String::new() },
                        isi: u.isi.len() as f32 / maks,
                        lama: u.baru == 0,
                    })
                    .collect(),
                ..kosong()
            };
            return os.pasang(bb, messages(&data), (0.0, 1.0), Aksi::Messages);
        };
        let mengetik = ketik.is_some();
        let draf = os.simpanan::<Buka>().draf.clone();
        let (depan, belakang) = ketik.unwrap_or((draf.clone(), String::new()));
        let data = MessagesData {
            utas: true,
            tinggi: os.height as f32 / SKALA - 80.0 - if mengetik { 350.0 } else { 98.0 },
            gelembung: os
                .utas_buka()
                .map_or(Vec::new(), |u| u.isi)
                .into_iter()
                .enumerate()
                .map(|(i, (keluar, teks))| MessagesGelembung { i: i as f32, keluar, teks })
                .collect(),
            nama: siapa,
            mengetik,
            petunjuk: draf.is_empty() && !mengetik,
            depan,
            belakang,
            ..kosong()
        };
        os.pasang(bb, messages(&data), (0.0, 1.0), Aksi::Messages);
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        match os.ditahan(|a| matches!(a, Aksi::Messages(A::Buka(_) | A::Pilih(_)))) {
            Some(Aksi::Messages(A::Buka(i))) => os.lembar_utas(i as usize),
            Some(Aksi::Messages(A::Pilih(i))) => os.lembar_gelembung(i as usize),
            _ => return false,
        }
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Messages(a) = aksi else { return };
        match a {
            A::Buka(i) => {
                if let Some(u) = os.percakapan().into_iter().nth(i as usize) {
                    os.buka_utas(&u.siapa);
                }
            }
            A::Baru => os.lembar_pilih_orang(),
            A::Pilih(_) => {}
            A::Kembali => drop(self.kembali(os)),
            A::Telepon => {
                let siapa = os.simpanan::<Buka>().siapa.clone().unwrap_or_default();
                let nomor = os.nomor_dari(&siapa);
                os.mulai_bicara(nomor, Jenis::Keluar);
            }
            A::Ketik => {
                let isi = os.simpanan::<Buka>().draf.clone();
                os.kadar_gulir = BAWAH;
                os.mulai_ketik(isi, PANJANG, |os| os.kirim_draf());
            }
            A::Kirim => os.kirim_draf(),
        }
    }
    fn di_dalam(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Buka>().is_some_and(|b| b.siapa.is_some())
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        if os.kb_field.is_some() {
            os.close_keyboard();
            return true;
        }
        os.kadar_gulir = 0.0;
        std::mem::take(os.simpanan::<Buka>()).siapa.is_some()
    }
    fn tutup(&self, os: &mut MiniOs) {
        *os.simpanan() = Buka::default();
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.dispatch(MiniAction::OpenApp(MiniAppId::Messages));
        if keadaan == "kosong" {
            return;
        }
        let utas = |siapa: &str, baru, isi: &[(bool, &str)]| Utas { siapa: siapa.into(), baru, isi: isi.iter().map(|&(k, t)| (k, t.into())).collect() };
        pesan::simpan(&mut os.prefs.kv, &[
            utas("Ibu", 2, &[(false, "Jangan lupa makan"), (true, "Sudah Bu"), (false, "Nanti malam jadi makan di rumah?")]),
            utas("Budi Santoso", 1, &[(false, "Wifi kantor ganti, nanti saya kirim")]),
        ]);
        if keadaan == "utas" {
            os.buka_utas("Ibu");
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;
    use crate::mini::keyboard::Key;

    #[test]
    fn pesan_ditulis_dan_tersimpan() {
        let mut hp = Hp::baru("messages");
        hp.os.prefs.contacts = vec![("Ibu".into(), "555 0101".into())];
        hp.os.pesan_kontak(0);
        hp.diam();
        hp.ketuk(Aksi::Messages(A::Ketik));
        for c in "Halo".chars() {
            hp.os.press_key(Key::Char(c));
        }
        hp.diam();
        hp.ketuk(Aksi::Messages(A::Kirim));
        assert_eq!(hp.os.percakapan()[0].isi, [(true, "Halo".to_string())]);
        assert_eq!(hp.os.field_text(crate::mini::state::Field::Ketik), "");
        hp.os.dispatch(MiniAction::NavBack);
        hp.os.dispatch(MiniAction::NavBack);
        hp.diam();
        assert_eq!(hp.os.active_app, Some(MiniAppId::Messages));
        hp.ketuk(Aksi::Messages(A::Buka(0)));
    }
}
