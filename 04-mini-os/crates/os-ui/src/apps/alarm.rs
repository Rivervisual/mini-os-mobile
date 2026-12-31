//! Logika daftar dan form Alarm, ditiru dari mockup. Tidak menggambar.
use std::time::{Duration, Instant};

use super::layar::{AlarmformData, AlarmformHari, AlarmformNada, AlarmsData};
use crate::mini::state::Alarm;

/// Tahan sekian lama untuk menghapus.
pub const TAHAN_HAPUS: Duration = Duration::from_millis(800);

/// Menit sejak tengah malam.
fn menit(a: &Alarm) -> u32 {
    u32::from(a.hour) * 60 + u32::from(a.minute)
}

/// Geser mendatar `dx` piksel CSS dari waktu `awal`: kelipatan 5 menit.
pub fn geser(a: &mut Alarm, awal: u32, dx: f32) {
    let m = (((awal as f32 + dx * 4.0) / 5.0 + 0.5).floor() * 5.0).clamp(0.0, 1435.0) as u32;
    *a = Alarm { hour: (m / 60) as u8, minute: (m % 60) as u8, on: true };
}

/// Slot yang terisi, urut tampil (paling banyak empat).
pub fn terisi(alarm: &[Option<Alarm>; 4]) -> impl Iterator<Item = usize> + '_ {
    (0..4).filter(|&i| alarm[i].is_some())
}

/// `nama` = nama alarm tiap slot, boleh kosong.
pub fn data_daftar(alarm: &[Option<Alarm>; 4], nama: &[String; 4], sekarang: u32) -> AlarmsData {
    let slot: Vec<usize> = terisi(alarm).collect();
    let baris = |i: usize| -> (bool, bool, f32, String, String) {
        let Some((s, a)) = slot.get(i).and_then(|&s| Some((s, alarm[s]?))) else { return Default::default() };
        let m = menit(&a);
        let ket = if !a.on {
            "off"
        } else if m <= sekarang {
            "tomorrow"
        } else if m >= 18 * 60 {
            "tonight"
        } else {
            "today"
        };
        (a.on, !a.on, m as f32 / 1440.0, format!("{:02}:{:02}", a.hour, a.minute), if nama[s].is_empty() { ket.into() } else { format!("{}, {ket}", nama[s]) })
    };
    let (nyala0, mati0, isi0, jam0, ket0) = baris(0);
    let (nyala1, mati1, isi1, jam1, ket1) = baris(1);
    let (nyala2, mati2, isi2, jam2, ket2) = baris(2);
    let (nyala3, mati3, isi3, jam3, ket3) = baris(3);
    AlarmsData {
        kosong: slot.is_empty(),
        // baris keempat akan menabrak dek tambah, sama seperti mockup
        bisa_tambah: slot.len() < 3,
        nyala0, mati0, isi0, jam0, ket0,
        nyala1, mati1, isi1, jam1, ket1,
        nyala2, mati2, isi2, jam2, ket2,
        nyala3, mati3, isi3, jam3, ket3,
    }
}

/// Pilihan tambahan satu alarm, tersimpan di kv `alarm.<slot>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opsi {
    /// Bit 0 = Senin sampai bit 6 = Minggu; 0 = sekali saja.
    pub hari: u8,
    pub libur: bool,
    pub getar: bool,
    /// Gentle, Rising, Loud.
    pub nada: u8,
    pub suara: u8,
    pub nama: String,
}

const KERJA: u8 = 0b001_1111;
pub const MAKS_NAMA: usize = 24;

impl Default for Opsi {
    fn default() -> Self {
        Opsi { hari: 0b111_1111, libur: true, getar: false, nada: 0, suara: 60, nama: String::new() }
    }
}

impl Opsi {
    pub fn tulis(&self) -> String {
        format!("{},{},{},{},{}|{}", self.hari, u8::from(self.libur), u8::from(self.getar), self.nada, self.suara, self.nama)
    }

    pub fn baca(s: Option<&String>) -> Self {
        let urai = || {
            let (angka, nama) = s?.split_once('|')?;
            let a: Vec<u8> = angka.split(',').filter_map(|x| x.parse().ok()).collect();
            let [hari, libur, getar, nada, suara] = a[..] else { return None };
            Some(Opsi { hari, libur: libur == 1, getar: getar == 1, nada, suara, nama: nama.into() })
        };
        urai().unwrap_or_default()
    }

    /// Berbunyi pada hari ini (0 = Senin)?
    pub fn pada(&self, hari: u32) -> bool {
        self.hari == 0 || self.hari >> hari & 1 == 1
    }
}

/// Lintasan yang ditarik mendatar di form.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lintasan {
    Jam,
    Menit,
    Suara,
}

pub struct Form {
    /// Slot yang diubah; `None` = alarm baru.
    pub slot: Option<usize>,
    pub jam: u8,
    pub menit: u8,
    pub opsi: Opsi,
    /// Sejak kapan tombol Delete ditahan.
    pub tahan: Option<Instant>,
    /// Nilai lintasan saat jari turun.
    awal: f32,
}

impl Form {
    pub fn baru() -> Self {
        Form { slot: None, jam: 6, menit: 30, opsi: Opsi::default(), tahan: None, awal: 0.0 }
    }

    pub fn ubah(slot: usize, a: Alarm, opsi: Opsi) -> Self {
        Form { slot: Some(slot), jam: a.hour, menit: a.minute, opsi, tahan: None, awal: 0.0 }
    }

    pub fn pegang(&mut self, l: Lintasan) {
        self.awal = f32::from(match l {
            Lintasan::Jam => self.jam,
            Lintasan::Menit => self.menit,
            Lintasan::Suara => self.opsi.suara,
        });
    }

    /// Ditarik `dx` piksel CSS sejak `pegang`.
    pub fn tarik(&mut self, l: Lintasan, dx: f32) {
        let nilai = |per: f32, maks: f32| (self.awal + dx / per).round().clamp(0.0, maks) as u8;
        match l {
            Lintasan::Jam => self.jam = nilai(12.0, 23.0),
            Lintasan::Menit => self.menit = nilai(5.0, 59.0),
            Lintasan::Suara => self.opsi.suara = nilai(3.4, 100.0),
        }
    }

    /// Sakelar "Ring on weekdays".
    pub fn hari_kerja(&mut self) {
        self.opsi.hari = if self.opsi.hari & KERJA == KERJA { self.opsi.hari & !KERJA } else { self.opsi.hari | KERJA };
    }

    /// Kotak Saturday, Sunday, Holidays.
    pub fn kotak(&mut self, i: u32) {
        match i {
            0 | 1 => self.opsi.hari ^= 1 << (5 + i),
            _ => self.opsi.libur ^= true,
        }
    }

    /// Slot tempat alarm disimpan; `None` bila keempatnya terisi.
    pub fn simpan(&self, alarm: &mut [Option<Alarm>; 4]) -> Option<usize> {
        let s = self.slot.or_else(|| alarm.iter().position(Option::is_none))?;
        alarm[s] = Some(Alarm { hour: self.jam, minute: self.menit, on: true });
        Some(s)
    }

    pub fn penuh(&self) -> bool {
        self.tahan.is_some_and(|t| t.elapsed() >= TAHAN_HAPUS)
    }

    /// `ketik` = teks nama di kiri dan kanan kursor selagi diketik; `tinggi` layar px CSS.
    pub fn data(&self, ketik: Option<(String, String)>, tinggi: f32) -> AlarmformData {
        let mengetik = ketik.is_some();
        let (depan, belakang) = ketik.unwrap_or_else(|| (self.opsi.nama.clone(), String::new()));
        let penuh = |v: bool| if v { 1.0 } else { 0.0 };
        let hidup = |v: bool| if v { "On" } else { "Off" }.to_string();
        let kerja = self.opsi.hari & KERJA == KERJA;
        let kaki = if mengetik { 282.0 } else { 98.0 };
        let hari = |i: usize, nama: &str, pilih: bool| AlarmformHari { i: i as f32, nama: nama.into(), pilih, kosong: !pilih };
        AlarmformData {
            judul: if self.slot.is_some() { "Edit alarm" } else { "New alarm" }.into(),
            waktu: format!("{:02}:{:02}", self.jam, self.menit),
            isi_jam: f32::from(self.jam) / 23.0,
            isi_menit: f32::from(self.menit) / 59.0,
            jam: format!("{:02}", self.jam),
            menit: format!("{:02}", self.menit),
            tanpa_nama: !mengetik && self.opsi.nama.is_empty(),
            isi_nama: (depan.chars().count() + belakang.chars().count()) as f32 / MAKS_NAMA as f32,
            depan,
            belakang,
            mengetik,
            diam: !mengetik,
            kerja: penuh(kerja),
            kerja_teks: hidup(kerja),
            getar: penuh(self.opsi.getar),
            getar_teks: hidup(self.opsi.getar),
            nada: ["Gentle", "Rising", "Loud"]
                .into_iter()
                .enumerate()
                .map(|(i, n)| {
                    let pilih = usize::from(self.opsi.nada) == i;
                    AlarmformNada { i: i as f32, isi: penuh(pilih), nama: n.into(), pilih }
                })
                .collect(),
            hari: vec![
                hari(0, "Saturday", self.opsi.hari >> 5 & 1 == 1),
                hari(1, "Sunday", self.opsi.hari >> 6 & 1 == 1),
                hari(2, "Holidays", self.opsi.libur),
            ],
            suara: f32::from(self.opsi.suara) / 100.0,
            suara_teks: format!("{}%", self.opsi.suara),
            tinggi: tinggi - 96.0 - kaki,
            kaki,
            tahan: self.tahan.map_or(0.0, |t| (t.elapsed().as_secs_f32() / TAHAN_HAPUS.as_secs_f32()).min(1.0)),
            lama: self.slot.is_some(),
            baru: self.slot.is_none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{data_daftar, geser, Form, Lintasan, Opsi};
    use crate::mini::state::Alarm;

    #[test]
    fn geser_dan_simpan() {
        let mut a = Alarm { hour: 6, minute: 30, on: false };
        geser(&mut a, 390, 16.0);
        assert_eq!((a.hour, a.minute, a.on), (7, 35, true));
        let mut semua = [None; 4];
        Form::baru().simpan(&mut semua);
        let d = data_daftar(&semua, &Default::default(), 12 * 60);
        assert_eq!((d.jam0.as_str(), d.ket0.as_str(), d.kosong), ("06:30", "tomorrow", false));
    }

    #[test]
    fn pilihan_form_tersimpan() {
        let mut f = Form::baru();
        f.hari_kerja();
        f.kotak(0);
        f.opsi.nama = "Olahraga|pagi".into();
        f.pegang(Lintasan::Jam);
        f.tarik(Lintasan::Jam, 24.0);
        assert_eq!((f.jam, f.opsi.hari), (8, 0b100_0000));
        assert!(f.opsi.pada(6) && !f.opsi.pada(0));
        assert_eq!(Opsi::baca(Some(&f.opsi.tulis())), f.opsi);
        assert_eq!(Opsi::baca(Some(&"rusak".into())), Opsi::default());
    }
}
