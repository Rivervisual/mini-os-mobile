//! Weather: grafik suhu sehari, hujan, dan empat hari ke depan. Layanan prakiraan belum ada, jadi
//! `prakiraan` tetap kosong sampai backend mengisinya. Tidak menggambar.
use std::collections::BTreeMap;
use std::time::Instant;

use mini_ui_kit::MiniIcon;

use super::layar::{WeatherData, WeatherHujan, WeatherMinggu, WeatherPetak};

const KOTA: &str = "weather.kota";
const PILIH: &str = "weather.pilih";
/// Lama keadaan "memuat" (ms), sama dengan `do_wr` di mockup.
const MUAT: f32 = 1.4;
/// Puncak grafik, bagian tinggi bidangnya (46 dari 250 px).
const PUNCAK: f32 = 204.0 / 250.0;

pub struct Prakiraan {
    /// Suhu (°C) dan peluang hujan (%) tiap jam.
    pub suhu: [i32; 24],
    pub hujan: [u32; 24],
    /// (hari, terendah, tertinggi).
    pub minggu: Vec<(String, i32, i32)>,
}

#[derive(Default)]
pub struct Cuaca {
    pub prakiraan: Option<Prakiraan>,
    /// Jam yang ditunjuk; `None` = jam sekarang.
    pub jam: Option<usize>,
    pub muat: Option<Instant>,
}

/// Kota yang tersimpan dan yang ditampilkan.
pub fn kota(kv: &BTreeMap<String, String>) -> (Vec<String>, String) {
    let semua: Vec<String> = match kv.get(KOTA) {
        Some(s) => s.lines().map(String::from).collect(),
        None => ["Banda Aceh", "Sabang", "Lhokseumawe"].map(String::from).to_vec(),
    };
    let pilih = kv.get(PILIH).filter(|p| semua.contains(p)).or(semua.first()).cloned().unwrap_or_default();
    (semua, pilih)
}

pub fn pilih_kota(kv: &mut BTreeMap<String, String>, nama: &str) {
    let nama = nama.trim().replace('\n', " ");
    let (mut semua, _) = kota(kv);
    if !semua.contains(&nama) {
        semua.push(nama.clone());
        kv.insert(KOTA.into(), semua.join("\n"));
    }
    kv.insert(PILIH.into(), nama);
}

fn langit(jam: usize, hujan: u32) -> (MiniIcon, &'static str) {
    match (hujan, jam) {
        (51.., _) => (MiniIcon::Rain, "Rain"),
        (6..=50, _) => (MiniIcon::Drizzle, "Drizzle"),
        (_, 0..=5 | 19..) => (MiniIcon::MoonStars, "Clear night"),
        (_, 6..=9) => (MiniIcon::CloudSun, "Partly cloudy"),
        _ => (MiniIcon::Sun, "Sunny"),
    }
}

/// Titik kurva halus lewat semua suhu (`curve` di mockup), 0..1 dari alas; delapan titik tiap jam.
fn kurva(y: &[f32]) -> Vec<f32> {
    let v = |i: i32| y[i.clamp(0, y.len() as i32 - 1) as usize];
    let mut titik = vec![v(0)];
    for i in 1..y.len() as i32 {
        let (a, d) = (v(i - 1), v(i));
        let (b, c) = (a + (d - v(i - 2)) / 6.0, d - (v(i + 1) - a) / 6.0);
        for k in 1..=8 {
            let t = k as f32 / 8.0;
            let s = 1.0 - t;
            titik.push(s * s * s * a + 3.0 * s * s * t * b + 3.0 * s * t * t * c + t * t * t * d);
        }
    }
    titik
}

impl Cuaca {
    pub fn muat_ulang(&mut self) {
        self.muat = Some(Instant::now());
    }

    /// `true` sekali, saat keadaan memuat selesai.
    pub fn selesai(&mut self) -> bool {
        self.muat.take_if(|t| t.elapsed().as_secs_f32() >= MUAT).is_some()
    }

    /// Jari di `bagian` (0..1) lebar layar.
    pub fn tunjuk(&mut self, bagian: f32) {
        self.jam = Some((bagian * 23.0).round().clamp(0.0, 23.0) as usize);
    }

    /// `layar` = tinggi layar px CSS, `sekarang` = jam 0..23.
    pub fn data(&self, kota: String, sekarang: usize, layar: f32) -> WeatherData {
        let mut d = WeatherData {
            ada: false, memuat: false, gagal: false, tenang: true, siang: 0.0, kota, suhu: String::new(), ikon: MiniIcon::Sun,
            langit: String::new(), hujan_teks: String::new(), kurva: Vec::new(), kini: 0.0, hujan: Vec::new(), titik_y: 0.0,
            garis_h: 0.0, minggu: Vec::new(), petak: Vec::new(),
        };
        if self.muat.is_some() {
            d.memuat = true;
            d.tenang = false;
            d.petak = (0..15).map(|k| WeatherPetak { d: (k % 5 + k / 5) as f32 * 0.09 }).collect();
            return d;
        }
        let Some(p) = &self.prakiraan else {
            d.gagal = true;
            return d;
        };
        let j = self.jam.unwrap_or(sekarang).min(23);
        let tinggi = layar - 390.0;
        // rentang grafik: tiga derajat di bawah yang terendah, satu di atas yang tertinggi
        let bawah = *p.suhu.iter().min().unwrap() as f32 - 3.0;
        let rentang = *p.suhu.iter().max().unwrap() as f32 + 1.0 - bawah;
        let y = p.suhu.map(|t| (t as f32 - bawah) / rentang * PUNCAK);
        let (ikon, nama) = langit(j, p.hujan[j]);
        let dingin = p.minggu.iter().map(|m| m.1).min().unwrap_or(0) as f32 - 1.0;
        let lebar = (p.minggu.iter().map(|m| m.2).max().unwrap_or(1) as f32 + 1.0 - dingin).max(1.0);
        d.ada = true;
        d.siang = 4.0 + 26.0 * (1.0 - (j as f32 - 12.5).abs() / 8.0).clamp(0.0, 1.0);
        d.suhu = format!("{}°", p.suhu[j]);
        d.ikon = ikon;
        d.langit = format!("{nama} at {j:02}:00");
        d.hujan_teks = if p.hujan[j] > 0 { format!("{}% chance of rain", p.hujan[j]) } else { "No rain expected".into() };
        d.kini = j as f32 / 23.0;
        d.titik_y = 1.0 - y[j];
        d.garis_h = tinggi * y[j];
        d.kurva = kurva(&y);
        d.hujan = (0..24).filter(|&k| p.hujan[k] > 0).map(|k| WeatherHujan { x: k as f32 / 23.0, h: p.hujan[k] as f32 * 0.0036 * tinggi }).collect();
        d.minggu = p.minggu.iter().map(|(hari, a, b)| WeatherMinggu {
            hari: hari.clone(),
            rendah: format!("{a}°"),
            tinggi: format!("{b}°"),
            x: (*a as f32 - dingin) / lebar,
            w: (b - a) as f32 / lebar,
        }).collect();
        d
    }
}

/// Prakiraan contoh mockup.
#[cfg(any(test, feature = "contoh"))]
pub fn contoh() -> Prakiraan {
    let mut hujan = [0; 24];
    hujan[13..19].copy_from_slice(&[20, 55, 80, 70, 30, 10]);
    Prakiraan {
        suhu: [24, 24, 23, 23, 23, 24, 25, 27, 29, 30, 31, 32, 33, 33, 32, 31, 30, 28, 27, 26, 26, 25, 25, 24],
        hujan,
        minggu: [("Fri", 24, 32), ("Sat", 23, 31), ("Sun", 24, 33), ("Mon", 25, 34)].map(|(h, a, b)| (h.into(), a, b)).to_vec(),
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn grafik_seperti_mockup() {
        let mut c = Cuaca { prakiraan: Some(contoh()), ..Default::default() };
        c.tunjuk(0.65);
        let d = c.data("Sabang".into(), 0, 640.0);
        assert_eq!((d.suhu.as_str(), d.langit.as_str(), d.hujan_teks.as_str()), ("31°", "Rain at 15:00", "80% chance of rain"));
        // Y(31) = 250 - 11/14*204, batang hujan 80% = 72 px
        assert!((d.titik_y * 250.0 - 89.7).abs() < 0.1 && (d.hujan[2].h - 72.0).abs() < 0.01);
        assert!((d.kurva[15 * 8] - (1.0 - d.titik_y)).abs() < 1e-5 && d.kurva.len() == 185);
        assert!((d.minggu[0].x - 2.0 / 13.0).abs() < 1e-5);
    }

    #[test]
    fn kota_baru_langsung_dipilih() {
        let mut kv = BTreeMap::new();
        assert_eq!(kota(&kv).1, "Banda Aceh");
        pilih_kota(&mut kv, " Medan ");
        assert_eq!((kota(&kv).0.len(), kota(&kv).1.as_str()), (4, "Medan"));
        pilih_kota(&mut kv, "Sabang");
        assert_eq!((kota(&kv).0.len(), kota(&kv).1.as_str()), (4, "Sabang"));
    }
}
