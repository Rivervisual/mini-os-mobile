//! Data nyata untuk wajah tile Start (`apps/ubin.rs`): dikumpulkan dari app-nya masing-masing.
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant, SystemTime};

use super::state::{MiniAppId, TileSize};
use super::system::{civil_from_days, format_at};
use super::MiniOs;
use crate::apps::cuaca::{self, Cuaca};
use crate::apps::musik::Musik;
use crate::apps::photos::{baca, tutupi, Gambar};
use crate::apps::riwayat::Jenis;
use crate::apps::ubin::{mosaik_bergerak, Belakang, Isi};
use crate::apps::{calendar, notes, tasks, water};

/// Jarak antar pengukuran memori dan pembacaan folder foto.
const SEGAR: Duration = Duration::from_secs(5);
const BANYAK_FOTO: usize = 4;
/// Sisi terpanjang foto yang disimpan untuk tile, px layar.
const SISI_FOTO: i32 = 720;
const HARI: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

type Tanda = Vec<(SystemTime, PathBuf)>;

#[derive(Default)]
pub(super) struct Kumpulan {
    /// Awal jam untuk hujan, foto, dan mosaik.
    sejak: Option<Instant>,
    /// Kapan data yang mahal dibaca lagi.
    segar: Option<Instant>,
    /// Folder paling atas dan isinya saat terakhir terlihat.
    akar: Option<PathBuf>,
    berkas: Vec<(String, u64, String)>,
    foto: Vec<Gambar>,
    /// Foto yang sudah dipotong untuk satu ukuran tile.
    potongan: Vec<(i32, i32, Vec<Gambar>)>,
    foto_gen: u64,
    tanda: Tanda,
    baca_foto: Option<Receiver<(Tanda, Vec<Gambar>)>>,
    detik_lagu: u32,
    /// Jam yang dipakai potret.
    jam: Option<f32>,
}

#[cfg(any(test, feature = "contoh"))]
impl Kumpulan {
    /// Isi tetap untuk potret: tidak ada yang dibaca dari perangkat, jam 14:00.
    pub(super) fn contoh(berkas: Vec<(String, u64, String)>, warna: &[(u32, u32)]) -> Self {
        let campur = |a: u32, b: u32, t: u32| [16, 8, 0].iter().fold(0, |s, g| s | (((a >> g) & 255) * (240 - t) + ((b >> g) & 255) * t) / 240 << g);
        let foto = warna.iter().map(|&(a, b)| Gambar { w: 240, h: 240, px: (0..240 * 240).map(|i| campur(a, b, i / 240)).collect() });
        Kumpulan { segar: Some(Instant::now() + Duration::from_secs(3600)), berkas, foto: foto.collect(), foto_gen: 1, jam: Some(14.0), ..Default::default() }
    }
}

/// Perkecil dengan rata-rata tiap bidang asal.
fn kecilkan(g: &Gambar, w: i32, h: i32) -> Gambar {
    let mut px = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        let (y0, y1) = (y * g.h / h, ((y + 1) * g.h / h).max(y * g.h / h + 1));
        for x in 0..w {
            let (x0, x1) = (x * g.w / w, ((x + 1) * g.w / w).max(x * g.w / w + 1));
            let (mut jumlah, mut n) = ([0u32; 3], 0);
            for by in y0..y1 {
                for p in &g.px[(by * g.w + x0) as usize..(by * g.w + x1) as usize] {
                    for (j, geser) in jumlah.iter_mut().zip([16, 8, 0]) {
                        *j += (p >> geser) & 255;
                    }
                    n += 1;
                }
            }
            px.push(jumlah[0] / n << 16 | jumlah[1] / n << 8 | jumlah[2] / n);
        }
    }
    Gambar { w, h, px }
}

/// Foto terbaru di `dir`, terbaru dulu. `None` bila sama dengan `lama`.
fn cari_foto(dir: &Path, lama: &Tanda) -> Option<(Tanda, Vec<Gambar>)> {
    let mut semua: Tanda = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    semua.sort_by(|a, b| b.cmp(a));
    semua.truncate(BANYAK_FOTO);
    if semua == *lama {
        return None;
    }
    let foto = semua.iter().filter_map(|(_, p)| baca(p)).map(|g| {
        let k = (SISI_FOTO as f32 / g.w.max(g.h) as f32).min(1.0);
        if k < 1.0 { kecilkan(&g, ((g.w as f32 * k) as i32).max(1), ((g.h as f32 * k) as i32).max(1)) } else { g }
    });
    let foto = foto.collect();
    Some((semua, foto))
}

impl MiniOs {
    pub(super) fn waktu_ubin(&self) -> f32 {
        self.kadar_simpanan_baca::<Kumpulan>().and_then(|k| k.sejak).map_or(0.0, |t| t.elapsed().as_secs_f32())
    }

    pub(super) fn foto_gen(&self) -> u64 {
        self.kadar_simpanan_baca::<Kumpulan>().map_or(0, |k| k.foto_gen)
    }

    /// Jam sekarang, 0..24.
    pub(super) fn jam_ubin(&self) -> f32 {
        let contoh = self.kadar_simpanan_baca::<Kumpulan>().and_then(|k| k.jam);
        contoh.unwrap_or_else(|| self.local_secs().rem_euclid(86_400) as f32 / 3600.0)
    }

    fn ada_ubin(&self, app: MiniAppId, kecil_juga: bool) -> bool {
        self.tiles.iter().any(|t| (kecil_juga || t.size != TileSize::S1x1) && self.tumpukan(t.app).contains(&app))
    }

    /// Baca ulang yang mahal, paling sering tiap `SEGAR`, dan hanya untuk tile yang ada di Start.
    pub(super) fn segarkan_ubin(&mut self) {
        let kini = Instant::now();
        let k = self.simpanan::<Kumpulan>();
        k.sejak.get_or_insert(kini);
        if k.segar.is_some_and(|s| kini < s) {
            return;
        }
        k.segar = Some(kini + SEGAR);
        if self.ada_ubin(MiniAppId::SystemInfo, true) {
            self.stats.refresh(self.started);
            self.stats.rinci();
        }
        if self.ada_ubin(MiniAppId::Files, false) {
            if self.storage_info.is_empty() {
                self.storage_info = super::settings::read_storage();
            }
            let dir = self.files.current_dir.clone();
            if *self.simpanan::<Kumpulan>().akar.get_or_insert_with(|| dir.clone()) == dir {
                self.files.hitung_folder();
                self.salin_folder();
            }
        }
        if self.ada_ubin(MiniAppId::Media, false) {
            let dir = self.photo_dir().with_file_name("music");
            self.simpanan::<Musik>().muat(dir);
        }
        if self.ada_ubin(MiniAppId::Photos, true) {
            let dir = self.photo_dir();
            let k = self.simpanan::<Kumpulan>();
            if k.baca_foto.is_none() {
                let (kirim, terima) = channel();
                let lama = k.tanda.clone();
                k.baca_foto = Some(terima);
                std::thread::spawn(move || cari_foto(&dir, &lama).map(|h| kirim.send(h)));
            }
        }
    }

    fn salin_folder(&mut self) {
        let mut isi: Vec<_> = self.files.entries.iter().filter(|e| e.is_dir && e.bytes > 0).map(|e| (e.name.clone(), e.bytes, super::files::ukuran(e.bytes))).collect();
        isi.sort_by_key(|f| std::cmp::Reverse(f.1));
        isi.truncate(8);
        self.simpanan::<Kumpulan>().berkas = isi;
    }

    /// Ambil hasil kerja latar; `true` bila ada tile yang berubah.
    pub(super) fn ubin_baru(&mut self) -> bool {
        let mut baru = self.simpanan::<Musik>().terima();
        if self.kadar_simpanan_baca::<Kumpulan>().is_some_and(|k| k.akar.as_ref() == Some(&self.files.current_dir)) && self.files.perbarui() {
            self.salin_folder();
            baru = true;
        }
        let k = self.simpanan::<Kumpulan>();
        if let Some(r) = &k.baca_foto {
            match r.try_recv() {
                Ok((tanda, foto)) => {
                    (k.tanda, k.foto, k.baca_foto) = (tanda, foto, None);
                    k.potongan.clear();
                    k.foto_gen = k.foto_gen.wrapping_add(1);
                    baru = true;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => k.baca_foto = None,
                Err(_) => {}
            }
        }
        let m = self.simpanan::<Musik>();
        let detik = m.posisi() as u32;
        if m.jalan() && self.ada_ubin(MiniAppId::Media, false) {
            baru |= std::mem::replace(&mut self.simpanan::<Kumpulan>().detik_lagu, detik) != detik;
        }
        baru
    }

    /// Ada tile terlihat yang isinya bergerak sendiri: hujan, foto yang bergeser, mosaik.
    pub(super) fn ubin_bergerak(&self) -> bool {
        let waktu = self.waktu_ubin();
        self.tile_home.iter().filter(|r| r.2 < self.height && r.2 + r.4 > 0).filter_map(|r| self.tiles.get(r.0)).any(|t| match self.app_tampil(t.app) {
            MiniAppId::Weather => match self.isi_ubin(MiniAppId::Weather, t.size) {
                Isi::Cuaca { hujan, jam, .. } => (jam..jam + 12).any(|h| hujan[h % 24] > 0),
                _ => false,
            },
            MiniAppId::Photos => self.kadar_simpanan_baca::<Kumpulan>().is_some_and(|k| k.foto.len() > 1) && waktu % 4.0 < 0.72,
            MiniAppId::Contacts => t.size != TileSize::S1x1 && mosaik_bergerak(waktu, self.prefs.contacts.len().min(8)),
            _ => false,
        })
    }

    /// Foto terbaru, sudah dipotong untuk tile `w` x `h` px layar.
    pub(super) fn foto_ubin(&mut self, w: i32, h: i32) -> &[Gambar] {
        let k = self.simpanan::<Kumpulan>();
        let ada = k.potongan.iter().position(|p| (p.0, p.1) == (w, h));
        let i = ada.unwrap_or_else(|| {
            if k.potongan.len() > 3 {
                k.potongan.remove(0);
            }
            let isi = if w > 0 && h > 0 { k.foto.iter().map(|g| kecilkan(&tutupi(g, w, h), w, h)).collect() } else { Vec::new() };
            k.potongan.push((w, h, isi));
            k.potongan.len() - 1
        });
        &k.potongan[i].2
    }

    pub(super) fn isi_ubin(&self, app: MiniAppId, ukuran: TileSize) -> Isi {
        match app {
            MiniAppId::Clock => {
                let d = self.timer.data();
                Isi::Jam { waktu: d.waktu, isi: d.isi, jalan: self.timer.berjalan(), menit: (self.timer.lama + 30) / 60 }
            }
            MiniAppId::Health => Isi::Air { gelas: self.prefs.water, target: water::target(&self.prefs.kv) },
            MiniAppId::SystemInfo if self.stats.mem_total_mb > 0 => {
                let (total, pakai) = (self.stats.mem_total_mb, self.stats.mem_used_mb.min(self.stats.mem_total_mb));
                let terinci = self.stats.pemilik.iter().sum::<u64>() > 0;
                Isi::Memori { total, pemilik: if terinci { self.stats.pemilik } else { [0, pakai, 0, 0, total - pakai] } }
            }
            MiniAppId::Weather => match self.kadar_simpanan_baca::<Cuaca>().and_then(|c| c.prakiraan.as_ref()) {
                Some(p) => Isi::Cuaca { suhu: p.suhu, hujan: p.hujan, jam: self.jam_ubin() as usize % 24, kota: cuaca::kota(&self.prefs.kv).1 },
                None => Isi::Polos,
            },
            MiniAppId::Phone => {
                let riwayat = self.riwayat();
                let nama = |n: &str| self.nama_nomor(n).unwrap_or_else(|| n.to_string());
                let kini = super::system::epoch_secs();
                let hilang: Vec<_> = riwayat
                    .iter()
                    .filter(|p| p.jenis == Jenis::TakTerjawab && kini.saturating_sub(p.waktu) < 86_400)
                    .map(|p| (nama(&p.nomor), format_at(p.waktu, self.prefs.tz_hours, self.prefs.clock_24h).time))
                    .collect();
                let mut bicara: Vec<(String, u32)> = Vec::new();
                for p in riwayat.iter().filter(|p| p.menit > 0) {
                    let n = nama(&p.nomor);
                    match bicara.iter_mut().find(|b| b.0 == n) {
                        Some(b) => b.1 += p.menit,
                        None => bicara.push((n, p.menit)),
                    }
                }
                bicara.sort_by_key(|b| std::cmp::Reverse(b.1));
                if hilang.is_empty() && bicara.is_empty() { Isi::Polos } else { Isi::Telepon { hilang, bicara } }
            }
            MiniAppId::Contacts if !self.prefs.contacts.is_empty() => {
                let mut orang = self.kontak();
                orang.sort_by(|a, b| b.suka.cmp(&a.suka).then(b.bicara.total_cmp(&a.bicara)));
                Isi::Kontak(orang)
            }
            MiniAppId::Photos if self.kadar_simpanan_baca::<Kumpulan>().is_some_and(|k| !k.foto.is_empty()) => Isi::Foto,
            MiniAppId::Tasks => Isi::Tugas(self.tasks.iter().filter(|t| !t.done).map(|t| (t.text.clone(), tasks::persen(&self.prefs.kv, t))).collect()),
            MiniAppId::Calendar => {
                let (hari_ini, jam) = (self.today(), self.jam_ubin());
                let acara = calendar::acara(&self.prefs.kv, hari_ini);
                Isi::Kalender {
                    tanggal: hari_ini.2,
                    hari: HARI[self.hari_ini() as usize % 7].into(),
                    berikut: acara.iter().position(|a| a.mulai + a.lama > jam),
                    acara: acara.iter().map(|a| (calendar::pukul(a.mulai), a.nama())).collect(),
                }
            }
            MiniAppId::Media => {
                let m = self.kadar_simpanan_baca::<Musik>();
                match m.and_then(|m| Some((m, m.kini()?))) {
                    Some((m, l)) => Isi::Musik { judul: l.judul.clone(), artis: l.artis.clone(), posisi: m.posisi(), detik: l.detik as f32, jalan: m.jalan() },
                    None => Isi::Polos,
                }
            }
            MiniAppId::Settings => Isi::Setelan {
                baterai: self.hw.battery.as_ref().map(|b| i32::from(b.capacity_pct)),
                wifi: match &self.hw.wifi_connected_ssid {
                    _ if !self.wifi => "Wi-Fi off".into(),
                    Some(s) => format!("Wi-Fi {s}"),
                    None => "Wi-Fi on".into(),
                },
                bt: self.bt,
            },
            MiniAppId::Notes => Isi::Catatan(self.catatan().into_iter().rev().collect()),
            MiniAppId::Calculator => self.calc.terakhir().map_or(Isi::Polos, |(soal, hasil)| Isi::Hitung { soal, hasil }),
            MiniAppId::Files if ukuran != TileSize::S1x1 => Isi::Berkas {
                folder: self.kadar_simpanan_baca::<Kumpulan>().map_or(Vec::new(), |k| k.berkas.clone()),
                bebas: self.storage_info.first().and_then(|s| super::settings::bebas(&s.1)),
            },
            MiniAppId::Camera => Isi::Kamera,
            _ => Isi::Polos,
        }
    }

    /// Wajah kedua sebuah app, bila ada yang bisa ditampilkan.
    pub(super) fn punggung_ubin(&self, app: MiniAppId) -> Option<Belakang> {
        Some(match app {
            MiniAppId::Weather => {
                let p = self.kadar_simpanan_baca::<Cuaca>()?.prakiraan.as_ref()?;
                let (_, a, b) = p.minggu.first()?;
                (format!("{b}°"), format!("Tomorrow, {a} to {b}°"), cuaca::kota(&self.prefs.kv).1)
            }
            MiniAppId::Calendar => {
                let besok = civil_from_days(self.local_secs().div_euclid(86_400) + 1);
                let acara = calendar::acara(&self.prefs.kv, besok);
                let isi = acara.first().map_or("A free day".into(), |a| format!("{} {}", calendar::pukul(a.mulai), a.nama()));
                (format!("{} {}", HARI[(self.hari_ini() as usize + 1) % 7], besok.2), isi, "Tomorrow".into())
            }
            MiniAppId::Notes => {
                let isi = self.catatan().into_iter().rev().nth(1)?;
                (notes::judul(&isi).into(), isi.lines().skip(1).collect::<Vec<_>>().join(" "), "Note".into())
            }
            MiniAppId::Phone => {
                let p = self.riwayat().into_iter().find(|p| p.menit > 0)?;
                (self.nama_nomor(&p.nomor).unwrap_or(p.nomor), format!("Talked {} min", p.menit), "Last call".into())
            }
            MiniAppId::SystemInfo => {
                let mb = self.stats.pemilik[0];
                (mb > 0).then(|| (format!("{mb} MB"), "Used by Android apps".into(), "Memory".into()))?
            }
            MiniAppId::Media => {
                let m = self.kadar_simpanan_baca::<Musik>()?;
                let l = m.lagu.get((m.pilih + 1) % m.lagu.len().max(1)).filter(|_| m.lagu.len() > 1)?;
                (l.judul.clone(), l.artis.clone(), "Up next".into())
            }
            _ => return None,
        })
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn kecilkan_merata() {
        let g = Gambar { w: 4, h: 2, px: vec![0, 0xff, 0, 0, 0xff, 0, 0, 0xfe_0000] };
        let k = kecilkan(&g, 2, 1);
        assert_eq!((k.w, k.h, k.px), (2, 1, vec![0x7f, 0x3f_0000]));
    }

    #[test]
    fn foto_terbaru_saja() {
        let dir = std::env::temp_dir().join(format!("ubin-foto-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for i in 0..6 {
            crate::apps::photos::tulis(&dir.join(format!("{i}.png")), &Gambar { w: 2, h: 2, px: vec![i; 4] }).unwrap();
        }
        let (tanda, foto) = cari_foto(&dir, &Vec::new()).unwrap();
        assert_eq!((tanda.len(), foto.len()), (4, 4));
        assert!(cari_foto(&dir, &tanda).is_none(), "tidak dibaca lagi bila sama");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
