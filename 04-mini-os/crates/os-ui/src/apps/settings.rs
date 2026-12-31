//! Isi halaman utama Settings: hanya menyusun angka yang diberikan, tidak menggambar.
use mini_ui_kit::MiniIcon;

use super::layar::SettingsData;

/// Keadaan perangkat yang ditampilkan.
pub struct Keadaan {
    pub terang: i32,
    pub suara: i32,
    /// (nama jaringan atau "Off", kekuatan 0..100)
    pub wifi: (String, i32),
    pub baterai: Option<i32>,
    /// (persen terpakai, GB kosong)
    pub simpan: Option<(i32, Option<f64>)>,
    /// (MB terpakai, MB total)
    pub memori: (u64, u64),
    pub gelap: bool,
    /// Indeks aksen bawaan; `None` bila warna sendiri.
    pub aksen: Option<usize>,
    pub bt: bool,
    pub pin: bool,
    pub jam24: bool,
    pub android: bool,
    pub fokus: bool,
}

/// Kekuatan sinyal dBm menjadi 0..100.
pub fn sinyal(dbm: i32) -> i32 {
    ((dbm + 90) * 100 / 60).clamp(0, 100)
}

/// Geser mendatar `dx` piksel CSS dari nilai `awal`.
pub fn geser(awal: i32, dx: f32, terendah: i32) -> i32 {
    ((awal as f32 + dx / 1.68).round() as i32).clamp(terendah, 100)
}

/// GB dengan paling banyak satu angka desimal.
fn gb(mb: u64) -> f64 {
    (mb as f64 / 102.4).round() / 10.0
}

fn pecahan(persen: i32) -> f32 {
    persen.clamp(0, 100) as f32 / 100.0
}

/// Letak `N` tombol warna (pecahan lebar): yang terpilih 2,2 kali lebar, sela 4 dari 336.
pub fn baris_warna<const N: usize>(aksen: Option<usize>) -> [(f32, f32); N] {
    let bobot = |i: usize| if Some(i) == aksen { 2.2 } else { 1.0 };
    let satuan = (336.0 - (N - 1) as f32 * 4.0) / (0..N).map(bobot).sum::<f32>();
    let mut x = 0.0;
    std::array::from_fn(|i| {
        let w = satuan * bobot(i);
        let hasil = (x / 336.0, w / 336.0);
        x += w + 4.0;
        hasil
    })
}

pub fn data(k: &Keadaan) -> SettingsData {
    let hidup = |v: bool| if v { "On" } else { "Off" }.to_string();
    let [(x0, w0), (x1, w1), (x2, w2), (x3, w3), (x4, w4), (x5, w5)] = baris_warna(k.aksen);
    let pakai = if k.memori.1 == 0 { 0 } else { (k.memori.0 * 100 / k.memori.1) as i32 };
    let pilih = |i| k.aksen == Some(i);
    SettingsData {
        isi_terang: pecahan(k.terang),
        v_terang: format!("{}%", k.terang),
        isi_suara: pecahan(k.suara),
        v_suara: format!("{}%", k.suara),
        isi_wifi: pecahan(k.wifi.1),
        v_wifi: k.wifi.0.clone(),
        isi_baterai: pecahan(k.baterai.unwrap_or(0)),
        v_baterai: k.baterai.map_or_else(|| "Unavailable".into(), |b| format!("{b}%")),
        isi_simpan: pecahan(k.simpan.map_or(0, |s| s.0)),
        v_simpan: match k.simpan {
            Some((_, Some(gb))) => format!("{gb:.1} GB free"),
            Some((p, None)) => format!("{p}% used"),
            None => "Unavailable".into(),
        },
        isi_memori: pecahan(pakai),
        v_memori: format!("{} of {} GB used", gb(k.memori.0), gb(k.memori.1)),
        x0, w0, x1, w1, x2, w2, x3, w3, x4, w4, x5, w5,
        pilih0: pilih(0),
        pilih1: pilih(1),
        pilih2: pilih(2),
        pilih3: pilih(3),
        pilih4: pilih(4),
        ikon_tema: if k.gelap { MiniIcon::Sun } else { MiniIcon::Moon },
        v_tema: if k.gelap { "Dark" } else { "Light" }.into(),
        v_bt: hidup(k.bt),
        v_pin: hidup(k.pin),
        v_jam: if k.jam24 { "24-hour" } else { "12-hour" }.into(),
        v_android: if k.android { "Running" } else { "Stopped" }.into(),
        v_os: "Mini OS".into(),
        v_fokus: if k.fokus { "Focus" } else { "On" }.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::{baris_warna, geser, sinyal};

    #[test]
    fn hitungan() {
        assert_eq!((geser(50, 84.0, 0), geser(50, -500.0, 10)), (100, 10));
        assert_eq!((sinyal(-30), sinyal(-60), sinyal(-100)), (100, 50, 0));
        let warna = baris_warna::<6>(Some(0));
        assert!((warna[5].0 + warna[5].1 - 1.0).abs() < 1e-4);
    }
}
