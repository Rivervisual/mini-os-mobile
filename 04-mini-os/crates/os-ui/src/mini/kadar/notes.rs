//! Notes: petak seluas isinya, lalu editor yang airnya naik mengikuti panjang tulisan.
use super::{Aksi, Jembatan};
use crate::apps::layar::{notes, NotesAksi as A};
use crate::apps::notes as logika;
use crate::canvas::Backbuffer;
use crate::mini::modal::pilihan;
use crate::mini::state::{Field, MiniAction, MiniAppId, ScreenAct};
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

pub(super) struct L;

/// Catatan yang sedang dibuka; teksnya di `os.note` selama dibuka.
#[derive(Default)]
struct Buka(Option<usize>);

impl MiniOs {
    pub(in crate::mini) fn catatan(&self) -> Vec<String> {
        logika::baca(&self.prefs.kv)
    }

    pub(in crate::mini) fn buka_catatan(&mut self, i: usize) {
        let Some(isi) = self.catatan().into_iter().nth(i) else { return };
        self.note = isi;
        self.kadar_gulir = 0.0;
        self.simpanan::<Buka>().0 = Some(i);
    }

    /// Catatan baru berisi `teks`, langsung terbuka.
    pub(in crate::mini) fn catatan_baru(&mut self, teks: &str) {
        let mut semua = self.catatan();
        semua.push(teks.chars().take(logika::MAKS).collect());
        logika::simpan(&mut self.prefs.kv, &semua);
        self.buka_catatan(semua.len() - 1);
    }

    /// Tulisan yang sedang dibuka disimpan begitu berubah.
    fn simpan_catatan(&mut self) {
        let Some(i) = self.simpanan::<Buka>().0 else { return };
        let mut semua = self.catatan();
        if semua.get(i).is_some_and(|s| *s != self.note) {
            semua[i] = self.note.clone();
            logika::simpan(&mut self.prefs.kv, &semua);
        }
    }

    /// Kembali ke daftar; catatan yang kosong tidak disimpan.
    fn tutup_catatan(&mut self) {
        self.simpan_catatan();
        self.close_keyboard();
        let Some(i) = self.simpanan::<Buka>().0.take() else { return };
        self.kadar_gulir = 0.0;
        if self.note.trim().is_empty() {
            self.buang_catatan(i);
        }
        self.note.clear();
    }

    fn buang_catatan(&mut self, i: usize) -> Option<String> {
        let mut semua = self.catatan();
        let isi = (i < semua.len()).then(|| semua.remove(i));
        logika::simpan(&mut self.prefs.kv, &semua);
        isi
    }

    fn hapus_catatan(&mut self, i: usize) {
        self.close_keyboard();
        self.simpanan::<Buka>().0 = None;
        let Some(isi) = self.buang_catatan(i) else { return };
        self.urungkan("Note deleted", move |os| {
            let mut semua = os.catatan();
            semua.insert(i.min(semua.len()), isi);
            logika::simpan(&mut os.prefs.kv, &semua);
        });
    }

    fn lembar_catatan(&mut self, i: usize) {
        let Some(isi) = self.catatan().into_iter().nth(i) else { return };
        let n = i as u32;
        let bagi = |os: &mut MiniOs, i: u32| {
            os.note = os.catatan().into_iter().nth(i as usize).unwrap_or_default();
            os.dispatch(MiniAction::Screen(ScreenAct::ShareNote));
        };
        let salin = |os: &mut MiniOs, i: u32| {
            os.clipboard = os.catatan().into_iter().nth(i as usize).unwrap_or_default();
            os.show_toast("Copied");
        };
        self.tanya(logika::judul(&isi).to_string(), "", vec![
            pilihan(MiniIcon::Share, "Share", MiniAction::Fungsi(bagi, n)),
            pilihan(MiniIcon::Copy, "Copy text", MiniAction::Fungsi(salin, n)),
            pilihan(MiniIcon::Trash, "Delete", MiniAction::Fungsi(|os, i| os.hapus_catatan(i as usize), n)),
        ]);
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Notes)
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let (w, h) = (os.width as f32 / SKALA, os.height as f32 / SKALA);
        if os.simpanan::<Buka>().0.is_none() {
            let daftar = os.catatan();
            let data = logika::data_daftar(&daftar, w - 20.0, h - 190.0);
            return os.pasang(bb, notes(&data), (0.0, 1.0), Aksi::Notes);
        }
        let data = logika::data_tulis(&os.note, os.kb_field == Some(Field::Note), h);
        os.pasang(bb, notes(&data), (0.0, 1.0), Aksi::Notes);
        os.kursor_teks(bb, Aksi::Notes(A::Ketik), Field::Note);
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        match os.ditahan(|a| matches!(a, Aksi::Notes(A::Buka(_)))) {
            Some(Aksi::Notes(A::Buka(i))) => os.lembar_catatan(i as usize),
            _ => return false,
        }
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Notes(a) = aksi else { return };
        match a {
            A::Buka(i) => os.buka_catatan(i as usize),
            A::Baru => {
                os.catatan_baru("");
                os.open_keyboard(Field::Note);
                os.kb.shift = 1;
            }
            A::Cari => os.open_search(),
            A::Ketik => os.ketik_di(aksi, Field::Note),
            A::Bagi => os.dispatch(MiniAction::Screen(ScreenAct::ShareNote)),
            A::Hapus => {
                if let Some(i) = os.simpanan::<Buka>().0 {
                    os.simpan_catatan();
                    os.hapus_catatan(i);
                }
            }
            A::Kembali | A::Selesai => os.tutup_catatan(),
        }
    }
    fn di_dalam(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Buka>().is_some_and(|b| b.0.is_some())
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        if os.kb_field.is_some() {
            os.close_keyboard();
            return true;
        }
        let buka = os.simpanan::<Buka>().0.is_some();
        os.tutup_catatan();
        buka
    }
    fn tutup(&self, os: &mut MiniOs) {
        os.tutup_catatan();
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.dispatch(MiniAction::OpenApp(MiniAppId::Notes));
        if keadaan == "kosong" {
            return;
        }
        let mut isi: Vec<String> = [
            "Ideas for the phone\nEvery app should be one tool, not a form. Fill means amount. The tile and the app are the same picture at two sizes. Try the timer first, it is the simplest and shows right away whether it feels smooth.",
            "Groceries\nRice, eggs, chili, coffee, dish soap, two lemons",
            "Wi-Fi at the office\nAsk Budi for the new one",
            "Trip to Sabang\nFerry leaves 08:00. Bring snorkel, sunscreen, power bank. Book the room before Friday.",
            "Gift for Ibu\nThe blue scarf",
            "Book list\nLaskar Pelangi, Bumi Manusia",
        ]
        .map(String::from)
        .to_vec();
        if keadaan == "ketik" {
            isi[2] += ", then t";
        }
        logika::simpan(&mut os.prefs.kv, &isi);
        if keadaan == "ketik" {
            os.buka_catatan(2);
            os.open_keyboard(Field::Note);
        } else if keadaan == "tulis" {
            os.buka_catatan(1);
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn catatan_dibuat_dihapus_dan_dikembalikan() {
        let mut hp = Hp::baru("notes");
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Notes));
        hp.diam();
        hp.ketuk(Aksi::Notes(A::Baru));
        for c in "Halo".chars() {
            hp.os.press_key(crate::mini::keyboard::Key::Char(c));
        }
        hp.diam();
        assert_eq!(hp.os.catatan(), ["Halo"]);
        hp.os.dispatch(MiniAction::NavBack);
        hp.diam();
        hp.ketuk(Aksi::Notes(A::Hapus));
        assert!(hp.os.catatan().is_empty());
        hp.os.dispatch(MiniAction::Undo);
        hp.diam();
        assert_eq!(hp.os.catatan(), ["Halo"]);
        // catatan yang dibiarkan kosong tidak tersisa
        hp.ketuk(Aksi::Notes(A::Baru));
        hp.os.dispatch(MiniAction::GoHome);
        hp.diam();
        assert_eq!(hp.os.catatan().len(), 1);
    }
}
