//! Tebakan kata untuk keyboard: peluang huruf berikutnya dan tiga kata teratas.
//! Daftar katanya kecil; kata yang diingat pengguna ada di kv `kata.ingat`, dipisah spasi.
use std::collections::BTreeMap;

const KATA: &str = "yang dan di the to and a is aku saya ini itu of for in on you ada ke dari tidak untuk with it bisa sudah besok hari phone we be sama apa kalau mau time timer first test beli bawa jam makan rumah kerja have not this that will can kopi coffee rice water telur cabai minum pulang pergi nanti lagi juga baru buat telepon kirim foto ferry book buku back boot battery bagus malam pagi siang sore terima kasih tolong lupa ingat jangan sekarang kapan mana siapa kenapa karena tapi atau dengan semua satu dua tiga read write screen simple smooth snorkel sunscreen pantai laut kernel flash fill feel find open order one only out over please plan power print put quick right room run ready see send set shop small soon start stop take tell thanks then there today tomorrow tool try two under up use very wait want week what when where who why work yes your";

#[derive(Default, Debug)]
pub struct Tebakan {
    /// Huruf berikutnya -> peluang, yang terbesar bernilai 1.
    pub huruf: BTreeMap<char, f32>,
    pub kata: Vec<(String, f32)>,
}

pub fn daftar(ingat: Option<&String>) -> Vec<(String, f32)> {
    let sendiri = ingat.map(|s| s.as_str()).unwrap_or("");
    sendiri.split_whitespace().chain(KATA.split(' ')).enumerate().map(|(i, k)| (k.to_string(), 1.0 / (i as f32 + 6.0))).collect()
}

/// Huruf-huruf tepat di kiri kursor.
pub fn awalan(kiri: &str) -> String {
    let n = kiri.chars().rev().take_while(|c| c.is_alphabetic() || *c == '\'').count();
    kiri.chars().skip(kiri.chars().count() - n).collect()
}

pub fn tebak(awalan: &str, daftar: Vec<(String, f32)>) -> Tebakan {
    let p = awalan.to_lowercase();
    let n = p.chars().count();
    let mut kata: Vec<_> = daftar.into_iter().filter(|(k, _)| k.chars().count() > n && k.to_lowercase().starts_with(&p)).collect();
    kata.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut huruf = BTreeMap::new();
    for (k, v) in &kata {
        if let Some(c) = k.to_lowercase().chars().nth(n) {
            *huruf.entry(c).or_insert(0.0) += v;
        }
    }
    let maks = huruf.values().copied().fold(1e-9f32, f32::max);
    huruf.values_mut().for_each(|v| *v /= maks);
    let mut unik: Vec<(String, f32)> = Vec::new();
    for k in kata {
        if unik.len() == 3 {
            break;
        }
        if !unik.iter().any(|u| u.0.eq_ignore_ascii_case(&k.0)) {
            unik.push(k);
        }
    }
    Tebakan { huruf, kata: unik }
}

/// Lebar tiap saran sebanding peluangnya, tidak kurang dari `min` (flex-grow dengan min-width).
pub fn lebar(bobot: &[f32], ruang: f32, min: f32) -> Vec<f32> {
    let mut tetap = vec![false; bobot.len()];
    loop {
        let sisa = ruang - tetap.iter().filter(|t| **t).count() as f32 * min;
        let jumlah: f32 = bobot.iter().zip(&tetap).filter(|(_, t)| !**t).map(|(b, _)| b).sum();
        let hasil: Vec<f32> = bobot.iter().zip(&tetap).map(|(b, t)| if *t { min } else { sisa * b / jumlah.max(1e-9) }).collect();
        match hasil.iter().zip(&tetap).position(|(l, t)| !*t && *l < min) {
            Some(i) => tetap[i] = true,
            None => return hasil,
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn tebakan_mengikuti_awalan() {
        assert_eq!(awalan("beli ko"), "ko");
        assert_eq!(awalan("beli "), "");
        let t = tebak("ti", daftar(None));
        assert_eq!(t.kata[0].0, "tidak");
        // "time" dan "timer" bersama lebih mungkin daripada "tidak"
        assert_eq!(t.huruf[&'m'], 1.0);
        assert!(t.huruf[&'d'] < 1.0);
        let ingat = "tikar".to_string();
        assert_eq!(tebak("ti", daftar(Some(&ingat))).kata[0].0, "tikar");
        assert!(tebak("zzz", daftar(None)).kata.is_empty());
    }

    #[test]
    fn lebar_saran_tidak_kurang_dari_minimum() {
        let l = lebar(&[10.0, 1.0, 1.0], 300.0, 72.0);
        assert_eq!(l, [156.0, 72.0, 72.0]);
    }
}
