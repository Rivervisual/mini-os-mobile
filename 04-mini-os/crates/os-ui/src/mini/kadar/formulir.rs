//! Layar isian (`ui/formulir.html`): satu bentuk untuk semua yang diketik (sandi, kontak, nama berkas).
//! Dibuka dengan `os.isi_formulir`; hasilnya diterima fungsi `simpan`.
use std::time::Instant;

use super::{Aksi, Jembatan};
use crate::apps::layar::{formulir, FormulirAksi as A, FormulirData, FormulirKolom};
use crate::canvas::Backbuffer;
use crate::mini::state::Field;
use crate::mini::MiniOs;

/// Tombol hapus harus ditahan selama ini (`MO.hold` di mockup).
const TAHAN: f32 = 0.8;
/// Kolom dianggap penuh pada panjang ini.
const PENUH: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Default)]
pub(in crate::mini) enum Jenis {
    #[default]
    Teks,
    Angka,
    Sandi,
}

#[derive(Default)]
pub(in crate::mini) struct Kolom {
    pub label: &'static str,
    pub isi: String,
    pub jenis: Jenis,
}

pub(in crate::mini) struct Formulir {
    pub judul: String,
    pub sub: String,
    pub kolom: Vec<Kolom>,
    pub selesai: &'static str,
    /// Huruf pertama kolom pertama ditampilkan besar (kontak).
    pub wajah: bool,
    /// Kolom pertama harus sepanjang ini sebelum bisa disimpan.
    pub minimal: usize,
    pub simpan: fn(&mut MiniOs, Formulir),
    pub hapus: Option<fn(&mut MiniOs, Formulir)>,
    /// Kolom yang sedang atau terakhir diketik.
    pub fokus: usize,
    pub tahan: Option<Instant>,
}

impl Formulir {
    pub fn baru(judul: impl Into<String>, kolom: Vec<Kolom>, simpan: fn(&mut MiniOs, Formulir)) -> Self {
        Formulir {
            judul: judul.into(), sub: "Tap a field to type".into(), kolom, selesai: "Save", wajah: false, minimal: 1,
            simpan, hapus: None, fokus: 0, tahan: None,
        }
    }

    pub fn boleh(&self) -> bool {
        self.kolom.first().is_some_and(|k| k.isi.trim().chars().count() >= self.minimal)
    }

    /// Isi kolom yang sedang diketik dan panjang terbesarnya.
    pub fn aktif(&mut self) -> Option<(&mut String, usize)> {
        self.kolom.get_mut(self.fokus).map(|k| (&mut k.isi, if k.jenis == Jenis::Sandi { 63 } else { 40 }))
    }
}

impl MiniOs {
    pub(in crate::mini) fn isi_formulir(&mut self, f: Formulir) {
        self.close_keyboard();
        self.formulir = Some(f);
        self.dirty = true;
    }

    pub(in crate::mini) fn fokus_formulir(&mut self, i: usize) {
        let Some(f) = self.formulir.as_mut().filter(|f| i < f.kolom.len()) else { return };
        f.fokus = i;
        let angka = f.kolom[i].jenis == Jenis::Angka;
        self.kb_field = None;
        self.open_keyboard(Field::Isian);
        self.kb.angka(angka);
    }

    pub(in crate::mini) fn simpan_formulir(&mut self) {
        if let Some(f) = self.formulir.take_if(|f| f.boleh()) {
            self.close_keyboard();
            (f.simpan)(self, f);
        }
    }
}

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.formulir_tampil() && (!os.kadar_tumpuk.is_empty() || os.active_app.is_some() && !os.locked)
    }

    /// Di tumpukan: menutupi layar penuh yang membukanya, mis. setup.
    fn lapisan(&self) -> u8 {
        2
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let mengetik = os.kb_field == Some(Field::Isian);
        let kursor = os.caret.pos;
        let Some(f) = &os.formulir else { return };
        // selagi mengetik, kolom yang dipakai selalu di atas keyboard
        let dari = if mengetik { f.fokus.saturating_sub(2) } else { 0 };
        let kolom = f.kolom.iter().enumerate().skip(dari).map(|(i, k)| {
            let teks: String = if k.jenis == Jenis::Sandi { "•".repeat(k.isi.chars().count()) } else { k.isi.clone() };
            let fokus = mengetik && i == f.fokus;
            let batas = if fokus { teks.char_indices().nth(kursor).map_or(teks.len(), |c| c.0) } else { teks.len() };
            FormulirKolom {
                i: i as f32,
                label: k.label.into(),
                depan: teks[..batas].into(),
                belakang: teks[batas..].into(),
                fokus,
                penuh: (k.isi.chars().count() as f32 / PENUH).min(1.0),
            }
        });
        let huruf = f.kolom.first().and_then(|k| k.isi.trim().chars().next()).map(|c| c.to_uppercase().to_string());
        let wajah = f.wajah && !mengetik;
        let data = FormulirData {
            judul: f.judul.clone(),
            sub: f.sub.clone(),
            ada_wajah: wajah,
            ada_huruf: huruf.is_some(),
            tanpa_huruf: huruf.is_none(),
            huruf: huruf.unwrap_or_default(),
            kolom: kolom.collect(),
            diam: !mengetik,
            ada_hapus: f.hapus.is_some(),
            ada_batal: f.hapus.is_none(),
            tahan: f.tahan.map_or(0.0, |t| (t.elapsed().as_secs_f32() / TAHAN).min(1.0)),
            boleh: f.boleh(),
            belum: !f.boleh(),
            selesai: f.selesai.into(),
        };
        os.pasang(bb, formulir(&data), (0.0, 1.0), Aksi::Formulir);
    }

    fn bergerak(&self, os: &MiniOs) -> bool {
        os.formulir.as_ref().is_some_and(|f| f.tahan.is_some())
    }

    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        if let Some(f) = &mut os.formulir {
            f.tahan = (aksi == Some(Aksi::Formulir(A::Hapus))).then(Instant::now);
        }
    }

    fn lepas(&self, os: &mut MiniOs) -> bool {
        if let Some(f) = &mut os.formulir {
            f.tahan = None;
        }
        false
    }

    fn tahan(&self, os: &mut MiniOs) -> bool {
        let penuh = |f: &mut Formulir| f.tahan.is_some_and(|t| t.elapsed().as_secs_f32() >= TAHAN);
        let Some(f) = os.formulir.take_if(penuh) else { return false };
        os.kadar_tekan = None;
        if let Some(hapus) = f.hapus {
            hapus(os, f);
        }
        true
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Formulir(A::Isi(i)) => os.fokus_formulir(i as usize),
            Aksi::Formulir(A::Batal) => os.formulir = None,
            Aksi::Formulir(A::Simpan) => os.simpan_formulir(),
            _ => {}
        }
    }

    /// Kembali menutup keyboard dulu, lalu layarnya.
    fn kembali(&self, os: &mut MiniOs) -> bool {
        if os.kb_field == Some(Field::Isian) {
            os.close_keyboard();
        } else {
            os.formulir = None;
        }
        true
    }

    fn tutup(&self, os: &mut MiniOs) {
        os.formulir = None;
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.dispatch(crate::mini::state::MiniAction::OpenApp(crate::mini::state::MiniAppId::Phone));
        let kolom = vec![Kolom { label: "Name", ..Default::default() }, Kolom { label: "Number", jenis: Jenis::Angka, ..Default::default() }];
        os.isi_formulir(Formulir::baru("New contact", kolom, |_, _| {}));
    }
}
