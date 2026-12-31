//! Banyak catatan di kv `notes.isi`, masing-masing ditutup U+001E. Petaknya seluas isinya. Tidak menggambar.
use std::collections::BTreeMap;

use super::layar::{NotesBlok, NotesData};

pub const KUNCI: &str = "notes.isi";
pub const MAKS: usize = 500;
const PENUTUP: char = '\u{1e}';

pub fn baca(kv: &BTreeMap<String, String>) -> Vec<String> {
    kv.get(KUNCI).map_or(Vec::new(), |s| s.split_terminator(PENUTUP).map(String::from).collect())
}

pub fn simpan(kv: &mut BTreeMap<String, String>, isi: &[String]) {
    kv.insert(KUNCI.into(), isi.iter().map(|s| format!("{s}{PENUTUP}")).collect());
}

pub fn judul(catatan: &str) -> &str {
    catatan.lines().next().filter(|j| !j.is_empty()).unwrap_or("Empty note")
}

/// Daftar petak di bidang `lebar` x `tinggi` px CSS.
pub fn data_daftar(isi: &[String], lebar: f32, tinggi: f32) -> NotesData {
    let n = |s: &String| s.chars().count() as f32;
    let maks = isi.iter().map(n).fold(1.0, f32::max);
    let mut urut: Vec<(usize, f32)> = isi.iter().enumerate().map(|(i, s)| (i, (n(s) + 12.0).sqrt() * (n(s) + 60.0))).collect();
    urut.sort_by(|a, b| b.1.total_cmp(&a.1));
    let nilai: Vec<f32> = urut.iter().map(|u| u.1).collect();
    let blok = urut.iter().zip(mini_view::petak(&nilai, lebar, tinggi, 0.0)).map(|(&(i, _), [x, y, w, h])| {
        let kadar = 12.0 + n(&isi[i]) / maks * 76.0;
        let besar = w * lebar > 200.0;
        let ekor: Vec<&str> = isi[i].lines().skip(1).collect();
        NotesBlok {
            i: i as f32, x, y,
            w: (w * lebar - 4.0) / lebar,
            h: h * tinggi - 4.0,
            kadar,
            pekat: kadar > 70.0,
            besar,
            kecil: !besar,
            judul: judul(&isi[i]).into(),
            isi: ekor.join(" "),
        }
    });
    NotesData { daftar: true, kosong: isi.is_empty(), blok: blok.collect(), ..kosong() }
}

/// Editor satu catatan di layar setinggi `layar` px CSS.
pub fn data_tulis(teks: &str, mengetik: bool, layar: f32) -> NotesData {
    let n = teks.chars().count();
    NotesData {
        tulis: true,
        isi: layar * n as f32 / MAKS as f32,
        tinggi: layar - 36.0 - if mengetik { 290.0 } else { 100.0 },
        hampa: teks.is_empty(),
        ada: !teks.is_empty(),
        teks: teks.into(),
        diam: !mengetik,
        hitung: format!("{n} of {MAKS}"),
        ..kosong()
    }
}

fn kosong() -> NotesData {
    NotesData {
        daftar: false, kosong: false, blok: Vec::new(), tulis: false, isi: 0.0, tinggi: 0.0, hampa: false, ada: false,
        teks: String::new(), diam: false, hitung: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catatan_bolak_balik_dan_yang_panjang_paling_luas() {
        let isi = vec!["a".to_string(), "judul\nbaris dua yang panjang sekali".to_string()];
        let mut kv = BTreeMap::new();
        simpan(&mut kv, &isi);
        assert_eq!(baca(&kv), isi);
        let d = data_daftar(&isi, 340.0, 450.0);
        assert_eq!((d.blok[0].i, d.blok[0].judul.as_str(), d.blok[0].isi.as_str()), (1.0, "judul", "baris dua yang panjang sekali"));
        assert!(d.blok[0].w * d.blok[0].h > d.blok[1].w * d.blok[1].h);
        assert_eq!(data_tulis("abcde", false, 640.0).hitung, "5 of 500");
    }
}
