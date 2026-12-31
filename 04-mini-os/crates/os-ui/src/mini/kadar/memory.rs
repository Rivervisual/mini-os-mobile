//! Memory: tiap kotak satu satuan RAM, diwarnai menurut pemiliknya; di bawahnya beban tiap inti prosesor.
use std::time::{Duration, Instant};

use super::{Aksi, Jembatan};
use crate::apps::layar::{memory, MemoryAksi as A, MemoryData, MemoryInti, MemoryMilik, MemorySel};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAppId;
use crate::mini::stats::LiveStats;
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

pub(super) struct L;

/// Urutannya sama dengan `LiveStats::pemilik`. Angka terakhir: kadar warna.
const MILIK: [(MiniIcon, &str, f32); 5] = [
    (MiniIcon::Android, "Android apps", 100.0),
    (MiniIcon::Layers, "System", 58.0),
    (MiniIcon::LayoutGrid, "Mini OS", 80.0),
    (MiniIcon::Sync, "Cache", 32.0),
    (MiniIcon::Memory, "Unused", 9.0),
];
const JARAK: f32 = 21.2;
const BARIS: usize = 8;

#[derive(Default)]
struct Lihat {
    pilih: Option<usize>,
    diukur: Option<Instant>,
}

/// `lebar` = lebar layar, px CSS.
fn data(s: &LiveStats, pilih: Option<usize>, lebar: f32) -> MemoryData {
    let isi = lebar - 24.0;
    let kolom = ((isi + 3.2) / JARAK + 0.01).floor().max(1.0) as usize;
    let total: u64 = s.pemilik.iter().sum();
    // kotaknya tetap besar: ponsel dengan RAM lebih banyak memakai satuan yang lebih besar
    let mut satuan = 16;
    while total.div_ceil(satuan) as usize > kolom * BARIS {
        satuan *= 2;
    }
    let mut sel = Vec::new();
    for (k, mb) in s.pemilik.iter().enumerate() {
        for _ in 0..(*mb as f32 / satuan as f32).round() as usize {
            let i = sel.len();
            if i >= kolom * BARIS {
                break;
            }
            sel.push(MemorySel {
                x: (i % kolom) as f32 * JARAK / isi,
                y: (i / kolom) as f32 / BARIS as f32,
                warna: MILIK[k].2,
                a: if pilih.is_none_or(|p| p == k) { 1.0 } else { 0.22 },
            });
        }
    }
    // Pakai variabel & rumus persis sama dengan Task View (`MemAvailable` = mem_total_mb - mem_used_mb).
    let mb = pilih.map_or(s.mem_total_mb.saturating_sub(s.mem_used_mb), |p| s.pemilik[p]);
    let naik = format!("up {} h {} min", s.uptime_secs / 3600, s.uptime_secs / 60 % 60);
    MemoryData {
        satu: format!("One square is {satuan} MB"),
        angka: format!("{:.1}", mb as f32 / 1024.0),
        satuan: format!("GB {}", pilih.map_or("free", |p| MILIK[p].1)),
        sel,
        milik: MILIK
            .iter()
            .enumerate()
            .map(|(i, m)| MemoryMilik {
                i: i as f32,
                ikon: m.0,
                nama: m.1.split(' ').next().unwrap_or("").into(),
                mb: format!("{} MB", s.pemilik[i]),
                pilih: pilih == Some(i),
            })
            .collect(),
        info_kiri: match s.inti.len() {
            0 => String::new(),
            1 => "1 processor core".into(),
            n => format!("{n} processor cores"),
        },
        info_kanan: s.suhu.map_or(String::new(), |c| format!("{c} °C, ")) + &naik,
        inti: s.inti.iter().map(|&c| MemoryInti { h: f32::from(c) }).collect(),
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::SystemInfo)
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        if os.simpanan::<Lihat>().diukur.is_none() {
            os.simpanan::<Lihat>().diukur = Some(Instant::now());
            os.stats.refresh(os.started);
            os.stats.rinci();
        }
        let pilih = os.simpanan::<Lihat>().pilih;
        let d = data(&os.stats, pilih, os.width as f32 / SKALA);
        os.pasang(bb, memory(&d), (0.0, 1.0), Aksi::Memory);
    }
    /// Angkanya diperbarui tiap satu detik selama layar ini terbuka.
    fn tahan(&self, os: &mut MiniOs) -> bool {
        let l = os.simpanan::<Lihat>();
        if l.diukur.is_none_or(|t| t.elapsed() < Duration::from_secs(1)) {
            return false;
        }
        l.diukur = None;
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Memory(A::Pilih(i)) = aksi else { return };
        let l = os.simpanan::<Lihat>();
        l.pilih = if l.pilih == Some(i as usize) { None } else { Some(i as usize) };
    }
    fn tutup(&self, os: &mut MiniOs) {
        *os.simpanan::<Lihat>() = Lihat::default();
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.dispatch(crate::mini::state::MiniAction::OpenApp(MiniAppId::SystemInfo));
        os.stats.pemilik = [62, 17, 2, 19, 28].map(|n| n * 16);
        os.stats.inti = vec![62, 34, 48, 20, 12, 8, 30, 16];
        os.stats.suhu = Some(41);
        os.stats.uptime_secs = 3 * 3600 + 12 * 60;
        // `None` akan mengukur komputer penguji
        *os.simpanan::<Lihat>() = Lihat { pilih: keadaan.parse().ok(), diukur: Some(Instant::now() + Duration::from_secs(3600)) };
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn kotak_menurut_pemilik() {
        let s = LiveStats {
            mem_total_mb: 128 * 16,
            mem_used_mb: (62 + 17 + 2) * 16,
            pemilik: [62, 17, 2, 19, 28].map(|n| n * 16),
            ..Default::default()
        };
        let d = data(&s, None, 360.0);
        assert_eq!(
            (d.sel.len(), d.satu.as_str(), d.angka.as_str(), d.satuan.as_str()),
            (128, "One square is 16 MB", "0.7", "GB free")
        );
        assert_eq!((d.sel[15].x, d.sel[16].x), (15.0 * JARAK / 336.0, 0.0), "16 kotak sebaris");
        let d = data(&s, Some(4), 360.0);
        assert!(d.sel[127].a == 1.0 && d.sel[0].a < 1.0 && d.satuan == "GB Unused");
        // RAM 4 GB: kotaknya tidak mengecil, satuannya yang naik
        let s = LiveStats { pemilik: [1000, 600, 40, 800, 1500], ..Default::default() };
        let d = data(&s, None, 360.0);
        assert!(d.satu.contains("32 MB") && d.sel.len() <= 128);
    }

    #[test]
    fn tombol_pemilik_menyala_dan_padam() {
        let mut hp = Hp::baru("memory");
        L.potret(&mut hp.os, "-");
        hp.diam();
        hp.ketuk(Aksi::Memory(A::Pilih(3)));
        assert_eq!(hp.os.simpanan::<Lihat>().pilih, Some(3));
        hp.ketuk(Aksi::Memory(A::Pilih(3)));
        assert_eq!(hp.os.simpanan::<Lihat>().pilih, None);
    }
}
