//! Logika Tasks: kemajuan tiap tugas dalam persen. Tidak menggambar.
//! `TaskEntry` hanya menyimpan selesai/belum, jadi persennya disimpan terpisah, dikunci ke teks tugas.
use std::collections::BTreeMap;

use super::layar::{TasksButir, TasksData};
use crate::mini::state::TaskEntry;

/// Kunci di `prefs.kv`.
pub const KUNCI: &str = "tasks.persen";

fn baca(kv: &BTreeMap<String, String>) -> Vec<(u32, &str)> {
    kv.get(KUNCI).map_or(Vec::new(), |s| {
        s.split('\u{1e}').filter_map(|x| x.split_once('\u{1f}')).filter_map(|(p, t)| Some((p.parse().ok()?, t))).collect()
    })
}

/// Persen satu tugas; tanda selesai menang atas angka tersimpan.
pub fn persen(kv: &BTreeMap<String, String>, t: &TaskEntry) -> u32 {
    if t.done {
        return 100;
    }
    baca(kv).iter().find(|x| x.1 == t.text).map_or(0, |x| x.0.min(90))
}

pub fn atur(kv: &mut BTreeMap<String, String>, t: &mut TaskEntry, p: u32) {
    t.done = p >= 100;
    let mut semua: Vec<String> =
        baca(kv).iter().filter(|x| x.1 != t.text).map(|x| format!("{}\u{1f}{}", x.0, x.1)).collect();
    if p > 0 && p < 100 {
        semua.push(format!("{p}\u{1f}{}", t.text));
    }
    kv.insert(KUNCI.into(), semua.join("\u{1e}"));
}

/// Geser mendatar `dx` piksel CSS dari persen `awal`: kelipatan 10.
pub fn geser(awal: u32, dx: f32) -> u32 {
    (((awal as f32 + dx / 3.2) / 10.0 + 0.5).floor() * 10.0).clamp(0.0, 100.0) as u32
}

/// Teks yang muat di baris; huruf selebihnya diganti elipsis.
fn pendek(s: &str, batas: usize) -> String {
    if s.chars().count() <= batas {
        return s.to_string();
    }
    s.chars().take(batas - 1).chain(['…']).collect()
}

/// Ganti nama; persennya ikut pindah.
pub fn ganti(kv: &mut BTreeMap<String, String>, t: &mut TaskEntry, nama: String) {
    let p = persen(kv, t);
    atur(kv, t, 0);
    t.text = nama;
    atur(kv, t, p);
}

pub fn data(kv: &BTreeMap<String, String>, tugas: &[TaskEntry]) -> TasksData {
    let p: Vec<u32> = tugas.iter().map(|t| persen(kv, t)).collect();
    let rata = (p.iter().sum::<u32>() as f32 / p.len().max(1) as f32).round();
    TasksData {
        sisa: p.iter().filter(|p| **p < 100).count().to_string(),
        ringkas: if tugas.is_empty() { "Nothing to do".into() } else { format!("{rata}% done. Hold a task to edit") },
        butir: tugas
            .iter()
            .zip(&p)
            .enumerate()
            .map(|(i, (t, &p))| TasksButir {
                i: i as f32,
                nama: pendek(&t.text, 32),
                persen: if p > 0 { format!("{p}%") } else { String::new() },
                isi: p as f32 / 100.0,
                tint: 34.0,
                selesai: p >= 100,
                belum: p < 100,
            })
            .collect(),
        ada_selesai: p.iter().any(|p| *p >= 100),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persen_dari_geser() {
        let mut kv = BTreeMap::new();
        let mut t = TaskEntry { text: "a=b|c".into(), done: false };
        assert_eq!(geser(60, 64.0), 80);
        atur(&mut kv, &mut t, 80);
        assert_eq!((persen(&kv, &t), t.done), (80, false));
        ganti(&mut kv, &mut t, "baru".into());
        assert_eq!((t.text.as_str(), persen(&kv, &t)), ("baru", 80));
        atur(&mut kv, &mut t, 100);
        assert_eq!((persen(&kv, &t), t.done), (100, true));
        t.done = false;
        assert_eq!(persen(&kv, &t), 0);
    }
}
