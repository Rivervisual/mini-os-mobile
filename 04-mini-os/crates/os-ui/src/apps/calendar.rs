//! Logika Calendar dan acara. Tidak menggambar.
use std::collections::BTreeMap;

use super::layar::{CalendarAcara, CalendarData, CalendarSel, EventData, EventLain};

pub const BULAN: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];
const HARI: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
/// Jam pertama dan terakhir yang tampil di layar acara.
pub const AWAL: f32 = 7.0;
pub const AKHIR: f32 = 22.0;
/// Tinggi satu jam, piksel CSS.
/// Panjang jadwal yang tampil, dalam jam (07 sampai 21).
const RENTANG: f32 = 14.0;

/// Tinggi satu jam pada layar setinggi `layar` piksel CSS (25 di layar 640).
pub fn jam_px(layar: f32) -> f32 {
    (layar - 96.0 - 194.0) / RENTANG
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Acara {
    /// Dalam jam.
    pub mulai: f32,
    pub lama: f32,
    /// Kosong untuk acara yang disimpan sebelum ada judul.
    pub judul: String,
}

impl Acara {
    pub fn baru(mulai: f32, lama: f32, judul: &str) -> Self {
        Acara { mulai, lama, judul: judul.into() }
    }

    /// Yang ditampilkan bila tanpa judul: sampai jam berapa.
    pub fn nama(&self) -> String {
        if self.judul.is_empty() { format!("Until {}", pukul(self.mulai + self.lama)) } else { self.judul.clone() }
    }

    pub fn rentang(&self) -> String {
        format!("{} to {}", pukul(self.mulai), pukul(self.mulai + self.lama))
    }
}

const PENUTUP: char = '\u{1e}';

fn kunci(tahun: i64, bulan: u32, hari: u32) -> String {
    format!("calendar.{tahun:04}-{bulan:02}-{hari:02}")
}

pub fn acara(kv: &BTreeMap<String, String>, t: (i64, u32, u32)) -> Vec<Acara> {
    kv.get(&kunci(t.0, t.1, t.2)).map_or(Vec::new(), |s| {
        // bentuk lama tanpa judul: "9:2,13:1"
        s.split(if s.contains(PENUTUP) { PENUTUP } else { ',' })
            .filter_map(|x| {
                let mut b = x.splitn(3, ':');
                Some(Acara::baru(b.next()?.parse().ok()?, b.next()?.parse().ok()?, b.next().unwrap_or("")))
            })
            .collect()
    })
}

pub fn tulis(kv: &mut BTreeMap<String, String>, t: (i64, u32, u32), mut daftar: Vec<Acara>) {
    daftar.sort_by(|a, b| a.mulai.total_cmp(&b.mulai));
    let k = kunci(t.0, t.1, t.2);
    if daftar.is_empty() {
        kv.remove(&k);
    } else {
        kv.insert(k, daftar.iter().map(|a| format!("{}:{}:{}{PENUTUP}", a.mulai, a.lama, a.judul.replace(PENUTUP, " "))).collect());
    }
}

pub fn pukul(j: f32) -> String {
    format!("{:02}:{:02}", j as u32, (j.fract() * 60.0) as u32)
}

/// `bulan` = (tahun, bulan, kolom tanggal 1 dengan 0 = Senin, jumlah hari).
pub fn data_bulan(kv: &BTreeMap<String, String>, bulan: (i64, u32, u32, u32), pilih: u32, hari_ini: (i64, u32, u32)) -> CalendarData {
    let (tahun, bln, awal, jumlah) = bulan;
    let baris = (awal + jumlah).div_ceil(7);
    let tinggi = (246.0 - 4.0 * (baris - 1) as f32) / baris as f32;
    let lebar = (336.0 - 4.0 * 6.0) / 7.0;
    let sel = (1..=jumlah)
        .map(|n| {
            let i = awal + n - 1;
            let jam: f32 = acara(kv, (tahun, bln, n)).iter().map(|a| a.lama).sum();
            let muat = (jam / 8.0).min(1.0);
            let lewat = (tahun, bln, n) < hari_ini;
            let gelap = muat > 0.6 && !lewat;
            CalendarSel {
                x: (i % 7) as f32 * (lebar + 4.0) / 336.0,
                y: (i / 7) as f32 * (tinggi + 4.0) / 246.0,
                w: lebar / 336.0,
                h: tinggi,
                n: n as f32,
                pilih: n == pilih,
                dasar: 8.0,
                ada: muat > 0.0,
                isi: muat,
                tint: if lewat { 38.0 } else { 100.0 },
                teks: n.to_string(),
                terang: !gelap,
                gelap,
            }
        })
        .collect();
    let daftar = acara(kv, (tahun, bln, pilih));
    let total: f32 = daftar.iter().map(|a| a.lama).sum();
    CalendarData {
        tanggal: pilih.to_string(),
        hari: HARI[((awal + pilih - 1) % 7) as usize].into(),
        bulan: format!("{} {tahun}", BULAN[(bln - 1) as usize]),
        rencana: if daftar.is_empty() { "Nothing planned".into() } else { format!("{total} h planned") },
        sel,
        acara: daftar
            .iter()
            .take(3)
            .enumerate()
            .map(|(i, a)| CalendarAcara { i: i as f32, pukul: pukul(a.mulai), judul: a.nama() })
            .collect(),
        bebas: daftar.is_empty(),
    }
}

/// Acara yang sedang disusun di layar acara.
#[derive(Clone, Copy)]
pub struct Draf {
    /// Urutan acara yang diubah; `None` = baru.
    pub indeks: Option<usize>,
    pub mulai: f32,
    pub lama: f32,
}

impl Default for Draf {
    fn default() -> Self {
        Draf { indeks: None, mulai: 13.0, lama: 1.0 }
    }
}

impl Draf {
    /// Tarik blok (`gagang` = tepi bawahnya) sejauh `jam` dari keadaan `awal`.
    pub fn tarik(&mut self, awal: Draf, gagang: bool, jam: f32) {
        let geser = |v: f32| (v + jam + 0.5).floor();
        if gagang {
            self.lama = geser(awal.lama).clamp(1.0, (AKHIR - awal.mulai).max(1.0));
        } else {
            self.mulai = geser(awal.mulai).clamp(AWAL, (AKHIR - awal.lama).max(AWAL));
        }
    }

    /// `judul` hanya dipakai acara baru; yang diubah jamnya tetap memakai judulnya.
    pub fn simpan(&self, kv: &mut BTreeMap<String, String>, t: (i64, u32, u32), judul: &str) {
        let mut daftar = acara(kv, t);
        match self.indeks.and_then(|i| daftar.get_mut(i)) {
            Some(a) => (a.mulai, a.lama) = (self.mulai, self.lama),
            None => daftar.push(Acara::baru(self.mulai, self.lama, judul)),
        }
        tulis(kv, t, daftar);
    }

    /// `jam`: tinggi satu jam dalam piksel CSS, dari `jam_px`.
    pub fn data(&self, kv: &BTreeMap<String, String>, t: (i64, u32, u32), jam: f32) -> EventData {
        let y = |j: f32| (j - AWAL) / RENTANG;
        EventData {
            judul: format!("{} {}", BULAN[(t.1 - 1) as usize], t.2),
            rentang: Acara::baru(self.mulai, self.lama, "").rentang(),
            simpan_teks: if self.indeks.is_none() { format!("Add {} h", self.lama) } else { "Save time".into() },
            y: y(self.mulai),
            tinggi: self.lama * jam - 3.0,
            gagang_y: y(self.mulai + self.lama) - 14.0 / (RENTANG * jam),
            lain: acara(kv, t)
                .iter()
                .enumerate()
                .filter(|(i, _)| Some(*i) != self.indeks)
                .map(|(_, a)| EventLain { y: y(a.mulai), h: a.lama * jam - 3.0, tint: 34.0, ket: a.nama() })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tarik_dan_simpan() {
        let mut d = Draf::default();
        d.tarik(Draf::default(), false, -4.0);
        d.tarik(Draf { mulai: 9.0, lama: 2.0, ..d }, true, 1.2);
        assert_eq!((d.mulai, d.lama), (9.0, 3.0));
        let mut kv = BTreeMap::new();
        let t = (2026, 12, 4);
        d.simpan(&mut kv, t, "Makan: Ibu, Ayah");
        assert_eq!(acara(&kv, t), [Acara::baru(9.0, 3.0, "Makan: Ibu, Ayah")]);
        Draf { indeks: Some(0), mulai: 10.0, lama: 1.0 }.simpan(&mut kv, t, "");
        assert_eq!(acara(&kv, t), [Acara::baru(10.0, 1.0, "Makan: Ibu, Ayah")]);
        tulis(&mut kv, t, Vec::new());
        assert!(kv.is_empty());
    }

    #[test]
    fn acara_lama_tanpa_judul_tetap_terbaca() {
        let mut kv = BTreeMap::new();
        kv.insert(kunci(2026, 12, 4), "9:1.5,13:2".into());
        let isi = acara(&kv, (2026, 12, 4));
        assert_eq!(isi, [Acara::baru(9.0, 1.5, ""), Acara::baru(13.0, 2.0, "")]);
        assert_eq!(isi[0].nama(), "Until 10:30");
    }
}
