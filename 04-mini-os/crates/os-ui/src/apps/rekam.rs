//! Recorder: daftar rekaman di kv `rekam.isi` (tiap baris "nama\tdetik"). Belum ada suara, jadi yang
//! disimpan hanya panjangnya. Tidak menggambar.
use std::collections::BTreeMap;
use std::time::Instant;

use super::layar::{RekamBaris, RekamBatang, RekamData};

const KUNCI: &str = "rekam.isi";

#[derive(Default)]
pub struct Rekam {
    /// Mulai merekam.
    pub mulai: Option<Instant>,
    /// Rekaman yang sedang diputar, dan sejak kapan.
    pub main: Option<(usize, Instant)>,
}

pub fn baca(kv: &BTreeMap<String, String>) -> Vec<(String, u32)> {
    kv.get(KUNCI).map_or(Vec::new(), |s| s.lines().filter_map(|b| b.rsplit_once('\t')).filter_map(|(n, d)| Some((n.to_string(), d.parse().ok()?))).collect())
}

pub fn simpan(kv: &mut BTreeMap<String, String>, isi: &[(String, u32)]) {
    kv.insert(KUNCI.into(), isi.iter().map(|(n, d)| format!("{}\t{d}\n", n.replace(['\t', '\n'], " "))).collect());
}

pub fn menit(detik: u32) -> String {
    format!("{:02}:{:02}", detik / 60, detik % 60)
}

impl Rekam {
    /// Mulai atau berhenti; rekaman yang selesai masuk paling atas.
    pub fn tekan(&mut self, isi: &mut Vec<(String, u32)>) {
        self.main = None;
        match self.mulai.take() {
            Some(t) => isi.insert(0, (format!("Recording {}", isi.len() + 1), (t.elapsed().as_secs_f32().round() as u32).max(1))),
            None => self.mulai = Some(Instant::now()),
        }
    }

    pub fn putar(&mut self, i: usize) {
        self.main = if self.main.is_some_and(|m| m.0 == i) { None } else { Some((i, Instant::now())) };
    }

    /// Hentikan yang sudah sampai ujung.
    pub fn langkah(&mut self, isi: &[(String, u32)]) {
        self.main = self.main.filter(|(i, t)| isi.get(*i).is_some_and(|r| t.elapsed().as_secs() < u64::from(r.1)));
    }

    pub fn data(&self, isi: &[(String, u32)]) -> RekamData {
        let s = self.mulai.map_or(0.0, |t| t.elapsed().as_secs_f32());
        let maks = isi.iter().map(|r| r.1).max().unwrap_or(1).max(1) as f32;
        let jalan = self.mulai.is_some();
        RekamData {
            waktu: menit(s as u32),
            batang: (0..48)
                .map(|i| {
                    let i = i as f32;
                    let h = 8.0 + 88.0 * ((i * 0.8 + s * 7.0).sin() * (i * 0.19 - s * 2.3).sin()).abs();
                    RekamBatang { h: if jalan { h } else { 4.0 }, hidup: jalan }
                })
                .collect(),
            baris: isi
                .iter()
                .enumerate()
                .map(|(i, (nama, d))| {
                    let main = self.main.filter(|m| m.0 == i).map(|m| m.1.elapsed().as_secs_f32().min(*d as f32));
                    RekamBaris {
                        i: i as f32,
                        main: main.is_some(),
                        diam: main.is_none(),
                        isi: main.map_or(*d as f32 / maks, |t| t / (*d).max(1) as f32),
                        nama: nama.clone(),
                        lama: main.map_or(String::new(), |t| menit(t as u32) + " / ") + &menit(*d),
                    }
                })
                .collect(),
            kosong: isi.is_empty(),
            jalan,
            berhenti: !jalan,
            tombol: if jalan { "Stop" } else { "Record" }.into(),
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn rekaman_baru_masuk_paling_atas() {
        let (mut r, mut kv) = (Rekam::default(), BTreeMap::new());
        let mut isi = vec![("Ide\tlagu".to_string(), 96)];
        r.tekan(&mut isi);
        assert!(r.data(&isi).jalan);
        r.tekan(&mut isi);
        simpan(&mut kv, &isi);
        assert_eq!(baca(&kv), [("Recording 2".to_string(), 1), ("Ide lagu".to_string(), 96)]);
        r.putar(1);
        let d = r.data(&isi);
        assert!(d.baris[1].main && d.baris[1].lama == "00:00 / 01:36" && !d.baris[0].main);
        r.putar(1);
        assert!(r.main.is_none());
    }
}
