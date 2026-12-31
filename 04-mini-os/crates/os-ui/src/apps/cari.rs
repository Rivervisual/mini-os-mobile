//! Pencarian semua isi ponsel: menyaring, mengelompokkan, dan mengindeks berkas. Tidak menggambar.
use std::collections::BTreeMap;
use std::path::PathBuf;

use mini_ui_kit::MiniIcon;

use super::layar::SearchHasil;

const RIWAYAT: &str = "search.riwayat";
/// Berkas dan kedalaman folder terbanyak yang diindeks.
const BERKAS_MAKS: usize = 5000;
const DALAM: usize = 8;
/// Baris terbanyak tiap kelompok.
const TAMPIL: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grup {
    App,
    Contact,
    Note,
    File,
    Setting,
}

const GRUP: [Grup; 5] = [Grup::App, Grup::Contact, Grup::Note, Grup::File, Grup::Setting];

/// Satu hal yang bisa dicari; `T` = yang dilakukan saat diketuk.
pub struct Butir<T> {
    pub grup: Grup,
    pub ikon: MiniIcon,
    pub nama: String,
    pub ket: String,
    pub tuju: T,
}

/// Soal hitungan di kotak cari, mis. "12*8" -> "96".
pub fn hitungan(q: &str) -> Option<String> {
    let soal: String = q.chars().filter(|c| !c.is_whitespace()).map(|c| match c {
        '*' | 'x' => '×',
        '/' => '÷',
        c => c,
    }).collect();
    let angka = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let h: Vec<char> = soal.chars().collect();
    let ada = (1..h.len()).any(|i| "+-×÷".contains(h[i]) && angka(h.get(i - 1).copied()) && angka(h.get(i + 1).copied()));
    let bersih = h.iter().all(|c| c.is_ascii_digit() || "+-×÷.".contains(*c));
    (ada && bersih).then(|| super::calc::hitung(&soal)).flatten()
}

/// Baris hasil dan tujuan tiap barisnya (`None` = judul kelompok). `hitung` = tujuan baris kalkulator.
pub fn hasil<T: Clone>(q: &str, semua: &[Butir<T>], hitung: T) -> (Vec<SearchHasil>, Vec<Option<T>>) {
    let (mut baris, mut tuju) = (Vec::new(), Vec::new());
    let q = q.trim().to_lowercase();
    if q.is_empty() {
        return (baris, tuju);
    }
    let kosong = |i: usize| SearchHasil {
        i: i as f32, judul: false, hitung: false, baris: false, ikon: MiniIcon::Search, nama: String::new(), ket: String::new(), isi: 0.0,
    };
    if let Some(h) = hitungan(&q) {
        baris.push(SearchHasil { hitung: true, nama: format!("= {h}"), ket: q.clone(), isi: 1.0, ..kosong(0) });
        tuju.push(Some(hitung));
    }
    for g in GRUP {
        let cocok: Vec<&Butir<T>> = semua.iter().filter(|b| b.grup == g && b.nama.to_lowercase().contains(&q)).collect();
        if cocok.is_empty() {
            continue;
        }
        baris.push(SearchHasil { judul: true, nama: format!("{g:?}s, {}", cocok.len()), ..kosong(baris.len()) });
        tuju.push(None);
        for b in cocok.into_iter().take(TAMPIL) {
            let isi = q.chars().count() as f32 / b.nama.chars().count().max(1) as f32;
            baris.push(SearchHasil { baris: true, ikon: b.ikon, nama: b.nama.clone(), ket: b.ket.clone(), isi: isi.min(1.0), ..kosong(baris.len()) });
            tuju.push(Some(b.tuju.clone()));
        }
    }
    (baris, tuju)
}

pub fn riwayat(kv: &BTreeMap<String, String>) -> Vec<String> {
    kv.get(RIWAYAT).map_or(Vec::new(), |s| s.lines().filter(|l| !l.is_empty()).map(String::from).collect())
}

/// Yang terakhir dicari di depan, tiga saja.
pub fn catat(kv: &mut BTreeMap<String, String>, q: &str) {
    let q = q.trim();
    if q.is_empty() {
        return;
    }
    let mut r = riwayat(kv);
    r.retain(|x| x != q);
    r.insert(0, q.to_string());
    r.truncate(3);
    kv.insert(RIWAYAT.into(), r.join("\n"));
}

/// Berkas di bawah `akar`, tanpa yang tersembunyi dan tanpa mengikuti tautan.
pub fn indeks(akar: Vec<PathBuf>) -> Vec<(PathBuf, u64)> {
    let mut hasil = Vec::new();
    let mut antre: Vec<(PathBuf, usize)> = akar.into_iter().map(|p| (p, 0)).collect();
    while let Some((dir, dalam)) = antre.pop() {
        for item in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if item.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let Ok(m) = item.metadata() else { continue };
            if m.is_dir() && dalam < DALAM {
                antre.push((item.path(), dalam + 1));
            } else if m.is_file() {
                hasil.push((item.path(), m.len()));
                if hasil.len() >= BERKAS_MAKS {
                    return hasil;
                }
            }
        }
    }
    hasil
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hasil_dikelompokkan_dengan_kadar() {
        let b = |grup, nama: &str| Butir { grup, ikon: MiniIcon::File, nama: nama.into(), ket: String::new(), tuju: nama.len() };
        let semua = [b(Grup::Setting, "Wi-Fi"), b(Grup::App, "Files"), b(Grup::App, "Clock"), b(Grup::Note, "Wi-Fi kantor")];
        let (d, t) = hasil(" FI ", &semua, 0);
        let nama: Vec<&str> = d.iter().map(|x| x.nama.as_str()).collect();
        assert_eq!(nama, ["Apps, 1", "Files", "Notes, 1", "Wi-Fi kantor", "Settings, 1", "Wi-Fi"]);
        assert_eq!((d[1].isi, t[0], t[1]), (0.4, None, Some(5)));
        assert!(hasil("", &semua, 0).0.is_empty() && hasil("zzz", &semua, 0).0.is_empty());
    }

    #[test]
    fn hitungan_di_kotak_cari() {
        assert_eq!(hitungan("12 * 8").as_deref(), Some("96"));
        assert_eq!(hitungan("7/2").as_deref(), Some("3.5"));
        assert_eq!((hitungan("3S"), hitungan("5-"), hitungan("2x4 cm")), (None, None, None));
    }

    #[test]
    fn riwayat_tiga_terakhir() {
        let mut kv = BTreeMap::new();
        for q in ["a", "b", " c ", "a", "d", " "] {
            catat(&mut kv, q);
        }
        assert_eq!(riwayat(&kv), ["d", "a", "c"]);
    }

    #[test]
    fn indeks_masuk_folder_dan_melewati_tersembunyi() {
        let akar = std::env::temp_dir().join(format!("mini-os-cari-{}", std::process::id()));
        std::fs::create_dir_all(akar.join("a/.b")).unwrap();
        std::fs::write(akar.join("a/satu.txt"), "12345").unwrap();
        std::fs::write(akar.join("a/.b/dua.txt"), "1").unwrap();
        assert_eq!(indeks(vec![akar.clone()]), [(akar.join("a/satu.txt"), 5)]);
        std::fs::remove_dir_all(akar).unwrap();
    }
}
