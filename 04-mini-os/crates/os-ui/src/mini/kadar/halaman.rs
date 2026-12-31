//! Halaman berbentuk daftar (`ui/halaman.html`): judul, baris, dan dek. Isinya disusun
//! pemiliknya (`mini/settings.rs`); berkas ini menggambar dan meneruskan sentuhan.
use mini_ui_kit::tokens::FluentAccent;
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;
use os_hal::service::HwCommand;

use super::{Aksi, Jembatan, BATAS_KETUK};
use crate::apps::layar::{halaman, HalamanAksi as A, HalamanBaris, HalamanData, HalamanDek};
use crate::apps::settings::{baris_warna, geser};
use crate::canvas::Backbuffer;
use crate::mini::state::{Field, MiniAction};
use crate::mini::MiniOs;

/// Angka yang diatur dengan menggeser barisnya mendatar.
#[derive(Clone, Copy, PartialEq)]
pub(in crate::mini) enum Nilai {
    Terang,
    Suara,
    Zona,
    FsrSharp,
}

pub(in crate::mini) struct Baris {
    isi: HalamanBaris,
    tindakan: MiniAction,
    geser: Option<Nilai>,
}

pub(in crate::mini) struct Tombol {
    pub ikon: MiniIcon,
    pub nama: String,
    pub utama: bool,
    pub tindakan: MiniAction,
}

#[derive(Default)]
pub(in crate::mini) struct Halaman {
    pub judul: String,
    pub sub: String,
    pub baris: Vec<Baris>,
    pub dek: Vec<Tombol>,
    /// Kolom cari di dek; isinya petunjuk selagi kosong.
    pub cari: Option<&'static str>,
}

impl Baris {
    fn baru(nama: impl Into<String>, tindakan: MiniAction) -> Self {
        Baris {
            isi: HalamanBaris {
                i: 0.0, h: 56.0, isi: 0.0, cap: false, lacak: false, polos: false, warna: false, pudar: false, centang: false,
                ada_ikon: false, ikon: MiniIcon::Info, nama: nama.into(), ada_sub: false, sub: String::new(), ada_ekor: false, ekor: String::new(),
            },
            tindakan,
            geser: None,
        }
    }

    /// Judul kecil di antara baris.
    pub fn cap(teks: impl Into<String>) -> Self {
        let mut b = Self::baru(teks, MiniAction::Diam);
        b.isi.cap = true;
        b
    }

    /// Baris yang terisi sebanyak `isi` (0..1).
    pub fn lacak(nama: impl Into<String>, isi: f32, tindakan: MiniAction) -> Self {
        let mut b = Self::baru(nama, tindakan);
        b.isi.lacak = true;
        b.isi.isi = isi.clamp(0.0, 1.0);
        b
    }

    pub fn saklar(nama: &str, sub: &str, on: bool, tindakan: MiniAction) -> Self {
        Self::lacak(nama, f32::from(u8::from(on)), tindakan).sub(sub).ekor(if on { "On" } else { "Off" })
    }

    /// Satu dari beberapa pilihan.
    pub fn satu(nama: &str, on: bool, tindakan: MiniAction) -> Self {
        let mut b = Self::lacak(nama, f32::from(u8::from(on)), tindakan);
        b.isi.centang = on;
        b
    }

    /// Baris biasa tanpa isi.
    pub fn polos(ikon: MiniIcon, nama: impl Into<String>, tindakan: MiniAction) -> Self {
        let mut b = Self::baru(nama, tindakan).ikon(ikon);
        b.isi.polos = true;
        b
    }

    pub fn geser(ikon: MiniIcon, nama: impl Into<String>, isi: f32, nilai: Nilai) -> Self {
        let mut b = Self::lacak(nama, isi, MiniAction::Diam).ikon(ikon);
        b.geser = Some(nilai);
        b
    }

    /// Lima warna aksen.
    pub fn warna() -> Self {
        let mut b = Self::baru("", MiniAction::Diam);
        b.isi.warna = true;
        b
    }

    pub fn ikon(mut self, ikon: MiniIcon) -> Self {
        self.isi.ada_ikon = true;
        self.isi.ikon = ikon;
        self
    }

    pub fn sub(mut self, teks: impl Into<String>) -> Self {
        self.isi.sub = teks.into();
        self.isi.ada_sub = !self.isi.sub.is_empty();
        self
    }

    pub fn ekor(mut self, teks: impl Into<String>) -> Self {
        self.isi.ekor = teks.into();
        self.isi.ada_ekor = !self.isi.ekor.is_empty();
        self
    }

    /// Isi memakai aksen 34%.
    pub fn pudar(mut self) -> Self {
        self.isi.pudar = true;
        self
    }
}

#[derive(Default)]
struct Pegang {
    /// Nilai yang dipegang dan angkanya saat jari turun.
    nilai: Option<(Nilai, i32)>,
    digeser: bool,
}

impl MiniOs {
    /// Pilihan yang diingat; nilainya belum tentu dipakai bagian lain dari OS.
    pub(in crate::mini) fn opsi(&self, kunci: &str, bawaan: u32) -> u32 {
        self.prefs.kv.get(&format!("opsi.{kunci}")).and_then(|v| v.parse().ok()).unwrap_or(bawaan)
    }

    pub(super) fn pegang_nilai(&mut self, nilai: Option<Nilai>) {
        let awal = nilai.map(|n| {
            (n, match n {
                Nilai::Terang => self.prefs.brightness,
                Nilai::Suara => self.prefs.volume,
                Nilai::Zona => self.prefs.tz_hours,
                Nilai::FsrSharp => self.fsr_sharp(),
            })
        });
        *self.simpanan::<Pegang>() = Pegang { nilai: awal, digeser: false };
    }

    /// `true` bila jari sedang menggeser sebuah nilai; gerakan tegak diserahkan ke gulir.
    pub(super) fn geser_nilai(&mut self, dx: i32, dy: i32) -> bool {
        let g = self.simpanan::<Pegang>();
        let Some((nilai, awal)) = g.nilai else { return false };
        if !g.digeser && (dx.abs() <= BATAS_KETUK || dy.abs() > dx.abs()) {
            return false;
        }
        g.digeser = true;
        let dx = dx as f32 / SKALA;
        match nilai {
            Nilai::Terang => {
                let baru = geser(awal, dx, 10);
                if self.hw.backlight.is_some() && (baru - self.prefs.brightness).abs() >= 3 {
                    self.send_hw(HwCommand::SetBrightness(baru as u8));
                }
                self.prefs.brightness = baru;
            }
            Nilai::Suara => self.prefs.volume = geser(awal, dx, 0),
            Nilai::Zona => self.prefs.tz_hours = (awal + (dx / 14.0).round() as i32).clamp(-12, 14),
            Nilai::FsrSharp => self.set_fsr_sharp(geser(awal, dx, 0)),
        }
        true
    }

    pub(super) fn lepas_nilai(&mut self) -> bool {
        let g = std::mem::take(self.simpanan::<Pegang>());
        let Some((nilai, _)) = g.nilai.filter(|_| g.digeser) else { return false };
        match nilai {
            Nilai::Terang if self.hw.backlight.is_some() => self.send_hw(HwCommand::SetBrightness(self.prefs.brightness as u8)),
            // `amixer` mahal: kirim hanya saat jari dilepas.
            Nilai::Suara => self.send_hw(HwCommand::SetVolume(self.prefs.volume as u8)),
            _ => {}
        }
        true
    }

    /// Indeks aksen bawaan yang dipakai; `None` bila warna sendiri.
    pub(super) fn aksen_ke(&self) -> Option<usize> {
        self.prefs.ui.custom_hue.is_none().then(|| FluentAccent::ALL.iter().position(|&a| a == self.prefs.ui.accent)).flatten()
    }

    pub(super) fn pilih_aksen(&mut self, i: u32) {
        if let Some(&aksen) = FluentAccent::ALL.get(i as usize) {
            self.dispatch(MiniAction::SetAccent(aksen));
        }
    }
}

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.halaman_settings()
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let h = os.susun_halaman();
        let mengetik = os.kb_field == Some(Field::Search);
        let kaki = if mengetik { 350.0 } else if h.dek.is_empty() && h.cari.is_none() { 28.0 } else { 98.0 };
        let aksen = os.aksen_ke();
        let [(x0, w0), (x1, w1), (x2, w2), (x3, w3), (x4, w4)] = baris_warna(aksen);
        let pilih = |i| aksen == Some(i);
        let teks = os.cmd_query.clone();
        let batas = teks.char_indices().nth(os.caret.pos).filter(|_| mengetik).map_or(teks.len(), |(i, _)| i);
        let data = HalamanData {
            tinggi: os.height as f32 / SKALA - 96.0 - kaki,
            kaki,
            judul: h.judul,
            sub: h.sub,
            baris: h.baris.into_iter().enumerate().map(|(i, b)| HalamanBaris { i: i as f32, ..b.isi }).collect(),
            ada_dek: !h.dek.is_empty(),
            dek: h.dek.into_iter().enumerate().map(|(i, t)| HalamanDek { i: i as f32, ikon: t.ikon, nama: t.nama, utama: t.utama }).collect(),
            ada_cari: h.cari.is_some(),
            petunjuk: h.cari.unwrap_or_default().into(),
            ada_petunjuk: teks.is_empty() && !mengetik,
            ada_isian: !teks.is_empty() || mengetik,
            mengetik,
            depan: teks[..batas].into(),
            belakang: teks[batas..].into(),
            x0, w0, x1, w1, x2, w2, x3, w3, x4, w4,
            pilih0: pilih(0),
            pilih1: pilih(1),
            pilih2: pilih(2),
            pilih3: pilih(3),
            pilih4: pilih(4),
        };
        os.pasang(bb, halaman(&data), (0.0, 1.0), Aksi::Halaman);
    }

    fn bergerak(&self, os: &MiniOs) -> bool {
        os.memindai()
    }

    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        let nilai = match aksi {
            Some(Aksi::Halaman(A::Ketuk(i))) => os.susun_halaman().baris.get(i as usize).and_then(|b| b.geser),
            _ => None,
        };
        os.pegang_nilai(nilai);
    }

    fn geser(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32, dx: i32, dy: i32) -> bool {
        os.geser_nilai(dx, dy)
    }

    fn lepas(&self, os: &mut MiniOs) -> bool {
        os.lepas_nilai()
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Halaman(a) = aksi else { return };
        let t = match a {
            A::Ketuk(i) => os.susun_halaman().baris.get(i as usize).map(|b| b.tindakan),
            A::Dek(i) => os.susun_halaman().dek.get(i as usize).map(|t| t.tindakan),
            A::Aksen(i) => return os.pilih_aksen(i),
            A::Kembali => return os.dispatch(MiniAction::NavBack),
            A::Cari => return os.dispatch(MiniAction::Focus(Field::Search)),
        };
        os.dispatch(t.unwrap_or(MiniAction::Diam));
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.potret_halaman(keadaan);
    }
}
