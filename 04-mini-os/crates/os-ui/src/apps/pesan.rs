//! Percakapan pesan, tersimpan di kv `sms.isi`. Tidak menggambar.
//! Satu percakapan = baris `=baru|siapa`, lalu tiap pesan `<teks` (masuk) atau `>teks` (keluar).
use std::collections::BTreeMap;

pub const KUNCI: &str = "sms.isi";
const MAKS_PESAN: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Utas {
    /// Nama kontak atau nomor.
    pub siapa: String,
    /// Pesan masuk yang belum dibaca.
    pub baru: u32,
    /// (keluar, teks), terlama di depan.
    pub isi: Vec<(bool, String)>,
}

pub fn baca(kv: &BTreeMap<String, String>) -> Vec<Utas> {
    let mut v: Vec<Utas> = Vec::new();
    for b in kv.get(KUNCI).map_or("", String::as_str).lines() {
        if let Some((baru, siapa)) = b.strip_prefix('=').and_then(|x| x.split_once('|')) {
            v.push(Utas { siapa: siapa.into(), baru: baru.parse().unwrap_or(0), isi: Vec::new() });
        } else if let Some(u) = v.last_mut() {
            if let Some(t) = b.strip_prefix('>') {
                u.isi.push((true, t.into()));
            } else if let Some(t) = b.strip_prefix('<') {
                u.isi.push((false, t.into()));
            }
        }
    }
    v
}

pub fn simpan(kv: &mut BTreeMap<String, String>, utas: &[Utas]) {
    let mut s = String::new();
    for u in utas {
        s += &format!("={}|{}\n", u.baru, u.siapa);
        for (keluar, t) in &u.isi[u.isi.len().saturating_sub(MAKS_PESAN)..] {
            s += &format!("{}{}\n", if *keluar { '>' } else { '<' }, t.replace('\n', " "));
        }
    }
    kv.insert(KUNCI.into(), s);
}

/// Tambah pesan ke percakapan `siapa` (dibuat bila belum ada) dan pindahkan ke atas.
pub fn tambah(utas: &mut Vec<Utas>, siapa: &str, keluar: bool, teks: &str) {
    let mut u = match utas.iter().position(|u| u.siapa == siapa) {
        Some(i) => utas.remove(i),
        None => Utas { siapa: siapa.into(), ..Default::default() },
    };
    u.isi.push((keluar, teks.into()));
    u.baru += u32::from(!keluar);
    utas.insert(0, u);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percakapan_bolak_balik() {
        let mut v = Vec::new();
        tambah(&mut v, "Ibu", false, "Sudah makan?");
        tambah(&mut v, "0812", true, "=1|bukan kepala");
        tambah(&mut v, "Ibu", true, "Sudah\nBu");
        assert_eq!((v[0].siapa.as_str(), v[0].baru, v[0].isi.len()), ("Ibu", 1, 2));
        let mut kv = BTreeMap::new();
        simpan(&mut kv, &v);
        let b = baca(&kv);
        assert_eq!(b[0].isi[1], (true, "Sudah Bu".into()));
        assert_eq!(b[1], v[1]);
    }
}
