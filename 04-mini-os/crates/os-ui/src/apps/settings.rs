//! Isi halaman utama Settings: hanya menyusun angka yang diberikan, tidak menggambar.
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
    pub bt: bool,
    pub pin: bool,
    pub jam24: bool,
    pub android: bool,
    pub fokus: bool,
    pub versi: String,
    pub gaya: String,
}

/// Kekuatan sinyal dBm menjadi 0..100.
pub fn sinyal(dbm: i32) -> i32 {
    ((dbm + 90) * 100 / 60).clamp(0, 100)
}

/// Geser mendatar `dx` piksel CSS dari nilai `awal`.
pub fn geser(awal: i32, dx: f32, terendah: i32) -> i32 {
    ((awal as f32 + dx / 1.68).round() as i32).clamp(terendah, 100)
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
    let tema = if k.gelap { "Dark" } else { "Light" };
    SettingsData {
        v_wifi: k.wifi.0.clone(),
        v_bt: hidup(k.bt),
        v_android: if k.android { "Running" } else { "Stopped" }.into(),
        v_fokus: if k.fokus { "Focus" } else { "On" }.into(),
        v_baterai: k.baterai.map_or_else(|| "Unavailable".into(), |b| format!("{b}%")),
        v_simpan: match k.simpan {
            Some((_, Some(gb))) => format!("{gb:.1} GB free"),
            Some((p, None)) => format!("{p}% used"),
            None => "Unavailable".into(),
        },
        v_suara: format!("{}%", k.suara),
        v_tampilan: format!("{}% · {tema}", k.terang),
        v_gaya: k.gaya.clone(),
        v_pin: hidup(k.pin),
        v_sistem: if k.versi.is_empty() { "System".into() } else { format!("v{}", k.versi) },
        v_os: "Mini OS".into(),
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
