//! Music: berkas audio di folder `music` dan posisi putarnya. Belum ada suara; hanya waktunya yang
//! berjalan. Tidak menggambar.
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::Instant;

use super::layar::{MusicBaris, MusicBatang, MusicData};

#[derive(Clone, Debug, PartialEq)]
pub struct Lagu {
    pub judul: String,
    pub artis: String,
    /// 0 = panjangnya tidak terbaca.
    pub detik: u32,
    pub jalur: PathBuf,
}

#[derive(Default)]
pub struct Musik {
    pub lagu: Vec<Lagu>,
    pub pilih: usize,
    /// Posisi (detik) saat terakhir berhenti atau digeser.
    pos: f32,
    /// Berjalan sejak.
    mulai: Option<Instant>,
    pub antrean: bool,
    pub acak: bool,
    pub ulang: bool,
    berikut: Option<usize>,
    pindai: Option<Receiver<Vec<Lagu>>>,
    dimuat: bool,
}

pub fn jam(detik: f32) -> String {
    format!("{}:{:02}", detik as u32 / 60, detik as u32 % 60)
}

/// "Artis - Judul.mp3"; tanpa pemisah seluruh namanya judul.
fn nama(p: &Path) -> (String, String) {
    let n = p.file_stem().map_or(String::new(), |s| s.to_string_lossy().replace('_', " "));
    match n.split_once(" - ") {
        Some((a, j)) => (j.trim().to_string(), a.trim().to_string()),
        None => (n, "Unknown artist".into()),
    }
}

/// Panjang lagu dari kepala berkas WAV, FLAC, atau MP3.
fn panjang(p: &Path) -> Option<u32> {
    let mut f = File::open(p).ok()?;
    let besar = f.metadata().ok()?.len();
    let mut b = vec![0; 4096];
    let n = f.read(&mut b).ok()?;
    b.truncate(n);
    if b.starts_with(b"RIFF") {
        let laju = u32::from_le_bytes(b.get(28..32)?.try_into().ok()?);
        return (laju > 0).then(|| (besar.saturating_sub(44) / u64::from(laju)) as u32);
    }
    if b.starts_with(b"fLaC") {
        let s = b.get(18..26)?;
        let laju = u64::from(s[0]) << 12 | u64::from(s[1]) << 4 | u64::from(s[2]) >> 4;
        let jumlah = u64::from(s[3] & 15) << 32 | u64::from(u32::from_be_bytes(s[4..8].try_into().ok()?));
        return (laju > 0).then(|| (jumlah / laju) as u32);
    }
    // MP3: lewati ID3v2, lalu baca bingkai pertama
    let mut awal = 0;
    if b.starts_with(b"ID3") {
        awal = 10 + b.get(6..10)?.iter().fold(0u64, |a, &x| a << 7 | u64::from(x & 127));
        f.seek(SeekFrom::Start(awal)).ok()?;
        b = vec![0; 4096];
        let n = f.read(&mut b).ok()?;
        b.truncate(n);
    }
    let i = b.windows(2).position(|w| w[0] == 0xff && w[1] & 0xe0 == 0xe0)?;
    let k = b.get(i..i + 4)?;
    let (satu, lapis3) = (k[1] & 0x18 == 0x18, k[1] & 6 == 2);
    if !lapis3 {
        return None;
    }
    let kbps = if satu { [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0] } else { [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0] }[usize::from(k[2] >> 4)];
    let laju = [44_100u32, 48_000, 32_000, 0][usize::from(k[2] >> 2 & 3)] >> if satu { 0 } else if k[1] & 0x18 == 0x10 { 1 } else { 2 };
    if laju == 0 {
        return None;
    }
    // laju bit berubah-ubah: jumlah bingkainya ditulis di kepala Xing
    let b = &b[i..];
    let xing = b.windows(4).take(64).position(|w| w == b"Xing" || w == b"Info").filter(|x| b.get(x + 7).is_some_and(|t| t & 1 == 1));
    if let Some(s) = xing.and_then(|x| b.get(x + 8..x + 12)) {
        let bingkai = u64::from(u32::from_be_bytes(s.try_into().ok()?));
        return Some((bingkai * if satu { 1152 } else { 576 } / u64::from(laju)) as u32);
    }
    (kbps > 0).then(|| ((besar - awal) * 8 / (kbps * 1000)) as u32)
}

pub fn cari(dir: &Path) -> Vec<Lagu> {
    let (mut lagu, mut antre) = (Vec::new(), vec![(dir.to_path_buf(), 0)]);
    while let Some((d, dalam)) = antre.pop() {
        for p in std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()) {
            let audio = p.extension().is_some_and(|x| ["mp3", "flac", "wav", "ogg", "opus", "m4a", "aac"].iter().any(|k| x.eq_ignore_ascii_case(k)));
            if p.is_dir() && dalam < 4 {
                antre.push((p, dalam + 1));
            } else if audio && p.is_file() && lagu.len() < 2000 {
                let (judul, artis) = nama(&p);
                lagu.push(Lagu { judul, artis, detik: panjang(&p).unwrap_or(0), jalur: p });
            }
        }
    }
    lagu.sort_by_key(|l| (l.artis.to_lowercase(), l.judul.to_lowercase()));
    lagu
}

/// `wav` di mockup: gelombang tetap untuk satu lagu.
fn gelombang(k: f32) -> Vec<f32> {
    (0..52).map(|i| i as f32).map(|i| 0.16 + 0.84 * ((i * 0.9 * k + 1.0).sin() * (i * 0.23 + k).sin() * (i * 0.061 * k).cos()).abs()).collect()
}

impl Musik {
    /// Baca folder sekali, di utas sendiri.
    pub fn muat(&mut self, dir: PathBuf) {
        if !std::mem::replace(&mut self.dimuat, true) {
            let (kirim, terima) = channel();
            std::thread::spawn(move || kirim.send(cari(&dir)));
            self.pindai = Some(terima);
        }
    }

    /// Lain kali dibuka, foldernya dibaca lagi.
    pub fn segarkan(&mut self) {
        self.antrean = false;
        self.dimuat = self.pindai.is_some();
    }

    /// Ambil hasil pembacaan folder; lagu yang sedang dipilih tetap terpilih.
    pub fn terima(&mut self) -> bool {
        let Some(baru) = self.pindai.as_ref().and_then(|p| p.try_recv().ok()) else { return false };
        self.pindai = None;
        self.isi(baru);
        true
    }

    pub fn isi(&mut self, baru: Vec<Lagu>) {
        let lama = self.lagu.get(self.pilih).map(|l| l.jalur.clone());
        self.berikut = None;
        match baru.iter().position(|l| Some(&l.jalur) == lama.as_ref()) {
            Some(i) => self.pilih = i,
            None => (self.pilih, self.pos, self.mulai) = (0, 0.0, None),
        }
        self.lagu = baru;
    }

    /// Isi contoh mockup tanpa membaca folder.
    #[cfg(any(test, feature = "contoh"))]
    pub fn contoh(&mut self) {
        self.dimuat = true;
        // pembacaan yang tidak pernah selesai: isi folder tidak menimpa contoh
        self.pindai = Some(channel().1);
        self.isi(contoh());
    }

    pub fn kini(&self) -> Option<&Lagu> {
        self.lagu.get(self.pilih)
    }

    pub fn jalan(&self) -> bool {
        self.mulai.is_some()
    }

    fn detik(&self) -> f32 {
        self.kini().map_or(1.0, |l| l.detik.max(1) as f32)
    }

    pub fn posisi(&self) -> f32 {
        (self.pos + self.mulai.map_or(0.0, |t| t.elapsed().as_secs_f32())).min(self.detik())
    }

    pub fn ke(&mut self, detik: f32) {
        self.pos = detik.clamp(0.0, self.detik());
        self.mulai = self.mulai.map(|_| Instant::now());
    }

    pub fn putar(&mut self) {
        self.pos = self.posisi();
        self.mulai = if self.mulai.is_some() { None } else { Some(Instant::now()) };
    }

    pub fn mainkan(&mut self, i: usize) {
        self.pilih = i.min(self.lagu.len().saturating_sub(1));
        self.antrean = false;
        self.ke(0.0);
    }

    pub fn susulkan(&mut self, i: usize) {
        self.berikut = Some(i);
    }

    pub fn maju(&mut self) {
        let n = self.lagu.len().max(1);
        let acak = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() as usize / 101);
        let i = match self.berikut.take() {
            Some(i) => i,
            None if self.acak && n > 1 => (self.pilih + 1 + acak() % (n - 1)) % n,
            None => (self.pilih + 1) % n,
        };
        self.mainkan(i);
    }

    pub fn mundur(&mut self) {
        let n = self.lagu.len().max(1);
        self.mainkan((self.pilih + n - 1) % n);
    }

    /// Lagu yang habis diganti; `true` bila berganti.
    pub fn langkah(&mut self) -> bool {
        if !self.jalan() || self.posisi() < self.detik() {
            return false;
        }
        let antrean = self.antrean;
        if self.ulang {
            self.ke(0.0);
        } else {
            self.maju();
        }
        self.antrean = antrean;
        true
    }

    pub fn data(&self) -> MusicData {
        let maks = self.lagu.iter().map(|l| l.detik).max().unwrap_or(1).max(1) as f32;
        let (kini, pos) = (self.kini(), self.posisi());
        let lagu = kini.is_some() && !self.antrean;
        MusicData {
            lagu,
            antrean: kini.is_some() && self.antrean,
            kosong: kini.is_none(),
            isi: pos / self.detik(),
            artis: kini.map_or(String::new(), |l| l.artis.clone()),
            judul: kini.map_or(String::new(), |l| l.judul.clone()),
            batang: if lagu { gelombang((self.pilih + 1) as f32).into_iter().map(|v| MusicBatang { h: v * 150.0 }).collect() } else { Vec::new() },
            kini: jam(pos),
            panjang: jam(kini.map_or(0.0, |l| l.detik as f32)),
            jalan: self.jalan(),
            henti: !self.jalan(),
            baris: if self.antrean {
                self.lagu.iter().enumerate().map(|(i, l)| MusicBaris {
                    i: i as f32,
                    kini: i == self.pilih,
                    lain: i != self.pilih,
                    isi: l.detik as f32 / maks,
                    nama: l.judul.clone(),
                    artis: l.artis.clone(),
                    lama: if l.detik > 0 { jam(l.detik as f32) } else { String::new() },
                }).collect()
            } else {
                Vec::new()
            },
            acak: self.acak,
            ulang: self.ulang,
        }
    }
}

/// Lagu contoh mockup.
#[cfg(any(test, feature = "contoh"))]
pub fn contoh() -> Vec<Lagu> {
    [("Pagi di Ulee Lheue", "Kamar Belakang", 214), ("Hujan Jam Tiga", "Kamar Belakang", 187), ("Lampu Dermaga", "Teras Utara", 256), ("Pulang", "Teras Utara", 142)]
        .map(|(j, a, detik)| Lagu { judul: j.into(), artis: a.into(), detik, jalur: j.into() })
        .to_vec()
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn lagu_habis_lanjut_ke_susulan_lalu_urut() {
        let mut m = Musik::default();
        m.isi(contoh());
        m.putar();
        m.susulkan(2);
        m.ke(999.0);
        assert!(m.langkah() && m.jalan());
        assert_eq!(m.kini().unwrap().judul, "Lampu Dermaga");
        m.ulang = true;
        m.ke(999.0);
        assert!(m.langkah() && m.pilih == 2, "ulang memutar lagu yang sama");
        m.maju();
        m.maju();
        assert_eq!(m.pilih, 0);
        m.mundur();
        assert_eq!(m.pilih, 3);
        // daftar dibaca ulang: lagu yang sama tetap terpilih
        m.isi(contoh().split_off(1));
        assert_eq!(m.kini().unwrap().judul, "Pulang");
    }

    #[test]
    fn panjang_dan_nama_dari_berkas() {
        let dir = std::env::temp_dir().join(format!("musik-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("album")).unwrap();
        let mut wav = b"RIFF0000WAVEfmt ".to_vec();
        wav.resize(28, 0);
        wav.extend(1000u32.to_le_bytes());
        wav.resize(44 + 5000, 0);
        std::fs::write(dir.join("album/Teras_Utara - Pulang.wav"), wav).unwrap();
        // MPEG 1 layer 3, 128 kbps, 44,1 kHz
        let mut mp3 = vec![0xff, 0xfb, 0x90, 0x00];
        mp3.resize(32_000, 0);
        std::fs::write(dir.join("satu.mp3"), mp3).unwrap();
        std::fs::write(dir.join("bukan.txt"), "x").unwrap();
        let l = cari(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(l.iter().map(|l| (l.artis.as_str(), l.judul.as_str(), l.detik)).collect::<Vec<_>>(), [("Teras Utara", "Pulang", 5), ("Unknown artist", "satu", 2)]);
    }
}
