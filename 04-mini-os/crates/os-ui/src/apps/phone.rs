//! Logika Phone dan Contacts: kecocokan dialpad, daftar A-Z, petak menurut lama bicara. Tidak menggambar.
//! Keterangan tambahan tiap kontak ada di kv `kontak.<nama>`: suka, email, alamat, catatan per baris.
use std::collections::BTreeMap;

use super::layar::{ContactsBlok, ContactsButir, ContactsData, PersonData, PersonMinggu, PhoneData, PhoneHasil, RecentBaris};
use super::riwayat::{Jenis, Panggilan};
use mini_ui_kit::MiniIcon;

pub const TOMBOL: [char; 12] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '*', '0', '#'];
const MINGGU: u64 = 7 * 86_400;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kontak {
    /// Urutan di `prefs.contacts`.
    pub i: usize,
    pub nama: String,
    pub nomor: String,
    pub suka: bool,
    /// Lama bicara, 0..9 terhadap yang paling sering.
    pub bicara: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tambahan {
    pub suka: bool,
    pub email: String,
    pub alamat: String,
    pub catatan: String,
}

pub fn kunci(nama: &str) -> String {
    format!("kontak.{nama}")
}

impl Tambahan {
    pub fn baca(kv: &BTreeMap<String, String>, nama: &str) -> Self {
        let isi = kv.get(&kunci(nama)).map_or("", String::as_str);
        let b = |i: usize| isi.split('\n').nth(i).unwrap_or("").to_string();
        Tambahan { suka: b(0) == "1", email: b(1), alamat: b(2), catatan: b(3) }
    }

    pub fn simpan(&self, kv: &mut BTreeMap<String, String>, nama: &str) {
        if *self == Self::default() {
            kv.remove(&kunci(nama));
        } else {
            kv.insert(kunci(nama), [if self.suka { "1" } else { "0" }, &self.email, &self.alamat, &self.catatan].join("\n"));
        }
    }
}

pub fn angka(nomor: &str) -> String {
    nomor.chars().filter(|c| !c.is_whitespace()).collect()
}

pub fn daftar(kontak: &[(String, String)], kv: &BTreeMap<String, String>, riwayat: &[Panggilan]) -> Vec<Kontak> {
    let menit: Vec<u32> = kontak.iter().map(|k| riwayat.iter().filter(|r| angka(&r.nomor) == angka(&k.1)).map(|r| r.menit).sum()).collect();
    let maks = menit.iter().copied().max().unwrap_or(0).max(1) as f32;
    let satu = |(i, k): (usize, &(String, String))| Kontak {
        i,
        nama: k.0.clone(),
        nomor: k.1.clone(),
        suka: Tambahan::baca(kv, &k.0).suka,
        bicara: menit[i] as f32 / maks * 9.0,
    };
    let mut v: Vec<Kontak> = kontak.iter().enumerate().map(satu).collect();
    v.sort_by_key(|k| k.nama.to_lowercase());
    v
}

fn t9(huruf: char) -> Option<char> {
    const PETA: [&str; 8] = ["abc", "def", "ghi", "jkl", "mno", "pqrs", "tuv", "wxyz"];
    let h = huruf.to_ascii_lowercase();
    PETA.iter().position(|s| s.contains(h)).map(|i| char::from(b'2' + i as u8))
}

/// Cocok bila nomornya berawalan angka itu, atau ejaan T9 namanya.
fn cocok(k: &Kontak, ketikan: &str) -> bool {
    let mut nama = k.nama.chars();
    angka(&k.nomor).starts_with(ketikan) || ketikan.chars().all(|a| nama.next().and_then(t9) == Some(a))
}

pub fn awal(nama: &str) -> String {
    nama.chars().next().map_or(String::new(), |c| c.to_uppercase().collect())
}

fn warna(bicara: f32) -> f32 {
    12.0 + bicara * 9.5
}

pub fn data_dial(kontak: &[Kontak], ketikan: &str) -> PhoneData {
    let mut calon: Vec<&Kontak> = kontak.iter().filter(|k| ketikan.is_empty() || cocok(k, ketikan)).collect();
    // tanpa ketikan: yang paling sering diajak bicara
    calon.sort_by(|a, b| b.bicara.total_cmp(&a.bicara));
    let hasil: Vec<PhoneHasil> = calon
        .into_iter()
        .take(2)
        .map(|k| PhoneHasil { i: k.i as f32, awal: awal(&k.nama), nama: k.nama.clone(), nomor: k.nomor.clone(), kadar: warna(k.bicara), pekat: warna(k.bicara) > 70.0 })
        .collect();
    let n = ketikan.chars().count();
    PhoneData {
        sub: if n == 0 { "You call these most" } else { "Matches by number or name" }.into(),
        simpan_baru: hasil.is_empty(),
        hasil,
        nomor: ketikan.into(),
        ada_nomor: n > 0,
        tanpa_nomor: n == 0,
        pendek: (1..=7).contains(&n),
        sedang: (8..=9).contains(&n),
        panjang: n > 9,
    }
}

/// Keadaan daftar kontak: yang dicari, tampilannya, dan ruangnya.
pub struct Tampil<'a> {
    pub cari: &'a str,
    pub ketik: Option<(String, String)>,
    pub petak: bool,
    pub tab: bool,
    pub lebar: f32,
    pub layar: f32,
}

pub fn data_daftar(kontak: &[Kontak], t: Tampil) -> ContactsData {
    let q = t.cari.trim().to_lowercase();
    let mengetik = t.ketik.is_some();
    let petak = t.petak && q.is_empty() && !mengetik;
    let q_angka: String = q.chars().filter(char::is_ascii_digit).collect();
    let kena: Vec<&Kontak> = kontak
        .iter()
        .filter(|k| q.is_empty() || k.nama.to_lowercase().contains(&q) || !q_angka.is_empty() && angka(&k.nomor).contains(&q_angka))
        .collect();
    let kepala = |nama: String| ContactsButir {
        i: 0.0, tinggi: 27.0, kepala: true, baris: false, nama, awal: String::new(), nomor: String::new(), kadar: 0.0, pekat: false, suka: false,
    };
    let baris = |k: &Kontak| ContactsButir {
        i: k.i as f32, tinggi: 60.0, kepala: false, baris: true, nama: k.nama.clone(), awal: awal(&k.nama), nomor: k.nomor.clone(),
        kadar: warna(k.bicara), pekat: warna(k.bicara) > 70.0, suka: k.suka,
    };
    let mut butir = Vec::new();
    if q.is_empty() && kena.iter().any(|k| k.suka) {
        butir.push(kepala("Favourites".into()));
        butir.extend(kena.iter().filter(|k| k.suka).map(|k| baris(k)));
    }
    let mut huruf = String::new();
    for k in &kena {
        let h = awal(&k.nama);
        if h != huruf {
            huruf = h.clone();
            butir.push(kepala(h));
        }
        butir.push(baris(k));
    }
    let kaki = if mengetik { 350.0 } else if t.tab { 156.0 } else { 98.0 };
    let tinggi = t.layar - 96.0 - kaki;
    let mut urut: Vec<&Kontak> = kontak.iter().collect();
    urut.sort_by(|a, b| b.bicara.total_cmp(&a.bicara));
    let nilai: Vec<f32> = urut.iter().map(|k| k.bicara + 1.5).collect();
    let blok = urut.iter().zip(mini_view::petak(&nilai, t.lebar, tinggi + 4.0, 0.0)).map(|(k, [x, y, w, h])| {
        let (pw, ph) = (w * t.lebar - 4.0, h * (tinggi + 4.0) - 4.0);
        let s = pw.min(ph) * 1.12;
        ContactsBlok {
            i: k.i as f32, x, y: y * (tinggi + 4.0) / tinggi, w: pw / t.lebar, h: ph,
            kadar: warna(k.bicara), pekat: warna(k.bicara) > 70.0,
            awal: awal(&k.nama),
            nama: k.nama.split(' ').next().unwrap_or("").into(),
            g1: s < 80.0, g2: (80.0..122.0).contains(&s), g3: (122.0..172.0).contains(&s), g4: s >= 172.0,
        }
    });
    let orang = match kontak.len() {
        1 => "1 person".to_string(),
        n => format!("{n} people"),
    };
    let (depan, belakang) = t.ketik.unwrap_or_else(|| (t.cari.to_string(), String::new()));
    ContactsData {
        sub: if !q.is_empty() { format!("{} found", kena.len()) } else if petak { orang + ", bigger means you talk more" } else { orang },
        kosong: kontak.is_empty(),
        nihil: !kontak.is_empty() && kena.is_empty(),
        daftar: !petak && !kena.is_empty(),
        petak: petak && !kontak.is_empty(),
        blok: if petak { blok.collect() } else { Vec::new() },
        butir: if petak { Vec::new() } else { butir },
        tinggi,
        kaki,
        mengetik,
        diam: !mengetik,
        isian: !depan.is_empty(),
        petunjuk: depan.is_empty(),
        depan,
        belakang,
        jadi_petak: !petak,
        jadi_daftar: petak,
        ada_tab: t.tab,
        tab: t.tab && !mengetik,
    }
}

pub fn data_riwayat(riwayat: &[Panggilan], nama: impl Fn(&str) -> Option<String>) -> Vec<RecentBaris> {
    let baris = |(i, r): (usize, &Panggilan)| {
        let (ikon, ket) = match r.jenis {
            Jenis::Masuk => (MiniIcon::PhoneIncoming, format!("{} min", r.menit)),
            Jenis::Keluar => (MiniIcon::PhoneOutgoing, format!("{} min", r.menit)),
            Jenis::TakTerjawab => (MiniIcon::PhoneMissed, "Missed".into()),
            Jenis::Ditolak => (MiniIcon::PhoneMissed, "Declined".into()),
        };
        RecentBaris { i: i as f32, ikon, nama: nama(&r.nomor).unwrap_or_else(|| r.nomor.clone()), lama: ket, isi: (r.menit as f32 / 24.0).min(1.0) }
    };
    riwayat.iter().enumerate().map(baris).collect()
}

/// Layar satu orang; `kini` = detik sejak 1970.
pub fn data_orang(k: &Kontak, x: &Tambahan, riwayat: &[Panggilan], kini: u64) -> PersonData {
    let mut minggu = [0u32; 8];
    for r in riwayat.iter().filter(|r| angka(&r.nomor) == angka(&k.nomor)) {
        let lalu = kini.saturating_sub(r.waktu) / MINGGU;
        if lalu < 8 {
            minggu[7 - lalu as usize] += r.menit;
        }
    }
    let maks = minggu.iter().copied().max().unwrap_or(0).max(28) as f32;
    let data = [(MiniIcon::Messages, "Email", &x.email), (MiniIcon::Location, "Address", &x.alamat), (MiniIcon::Notes, "Note", &x.catatan)];
    let data: Vec<_> = data
        .into_iter()
        .filter(|d| !d.2.is_empty())
        .map(|(ikon, label, isi)| super::layar::PersonDatum { ikon, label: label.into(), isi: isi.clone() })
        .collect();
    PersonData {
        awal: awal(&k.nama),
        nama: k.nama.clone(),
        nomor: k.nomor.clone(),
        suka: k.suka,
        ada_data: !data.is_empty(),
        tanpa_data: data.is_empty(),
        datum: data,
        minggu: minggu.iter().enumerate().map(|(i, m)| PersonMinggu { h: 8.0 + *m as f32 / maks * 102.0, kini: i == 7 }).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contoh() -> Vec<Kontak> {
        let k = vec![("Budi".to_string(), "0812".to_string()), ("Ayu".into(), "555 0142".into())];
        let r = [Panggilan { nomor: "5550142".into(), jenis: Jenis::Keluar, menit: 5, waktu: 100 }];
        daftar(&k, &BTreeMap::new(), &r)
    }

    fn tampil(cari: &str, petak: bool) -> Tampil<'_> {
        Tampil { cari, ketik: None, petak, tab: false, lebar: 340.0, layar: 640.0 }
    }

    #[test]
    fn t9_urutan_dan_kepala_huruf() {
        let k = contoh();
        assert_eq!((k[0].nama.as_str(), k[0].i, k[0].bicara), ("Ayu", 1, 9.0));
        assert_eq!(data_dial(&k, "298").hasil.len(), 1);
        assert_eq!(data_dial(&k, "5550").hasil[0].nama, "Ayu");
        assert!(data_dial(&k, "99").simpan_baru);
        assert_eq!(data_daftar(&k, tampil("", false)).butir.len(), 4);
    }

    #[test]
    fn cari_petak_dan_favorit() {
        let mut k = contoh();
        assert_eq!(data_daftar(&k, tampil("081", false)).sub, "1 found");
        assert!(data_daftar(&k, tampil("zz", false)).nihil);
        let d = data_daftar(&k, tampil("", true));
        assert!(d.petak && d.blok[0].nama == "Ayu" && d.blok[0].h * d.blok[0].w > d.blok[1].h * d.blok[1].w);
        k[1].suka = true;
        assert_eq!(data_daftar(&k, tampil("", false)).butir[0].nama, "Favourites");
    }

    #[test]
    fn keterangan_kontak_bolak_balik() {
        let mut kv = BTreeMap::new();
        let x = Tambahan { suka: true, email: "a@b.c".into(), alamat: String::new(), catatan: "tetangga".into() };
        x.simpan(&mut kv, "Ayu");
        assert_eq!(Tambahan::baca(&kv, "Ayu"), x);
        let r = [Panggilan { nomor: "5550142".into(), jenis: Jenis::Masuk, menit: 28, waktu: 10 * MINGGU }];
        let d = data_orang(&contoh()[0], &x, &r, 11 * MINGGU);
        assert_eq!((d.datum.len(), d.minggu[6].h, d.minggu[7].h), (2, 110.0, 8.0));
        Tambahan::default().simpan(&mut kv, "Ayu");
        assert!(kv.is_empty());
    }
}
