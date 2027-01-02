//! Wajah tile Start di semua ukuran, posisinya dari `tile()`, `back_()`, dan `tileFace()` di
//! design-preview/kadar.src.html. Data masuk, simpul keluar; tidak membaca keadaan OS.
use mini_ui_kit::MiniIcon;
use mini_view::taffy::prelude::*;
use mini_view::{petak, Simpul, Warna};

use super::layar::StartAksi;
use super::phone::Kontak;

pub type S = Simpul<StartAksi>;

/// Sudut petak (`--r-petak`).
pub const RADIUS: f32 = 7.0;

/// Yang ditampilkan sebuah tile, hanya dari data yang benar-benar ada.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Isi {
    /// Belum ada data: ikon dan nama.
    #[default]
    Polos,
    Kamera,
    /// Fotonya digambar pemanggil, di bawah `tutup_foto`.
    Foto,
    Jam { waktu: String, isi: f32, jalan: bool, menit: u32 },
    Air { gelas: u32, target: u32 },
    /// MB: seluruhnya, lalu milik Android, sistem, Mini OS, cache, kosong.
    Memori { total: u64, pemilik: [u64; 5] },
    Cuaca { suhu: [i32; 24], hujan: [u32; 24], jam: usize, kota: String },
    /// `hilang` = panggilan tak terjawab, terbaru dulu (nama, pukul); `bicara` = (nama, menit), terlama dulu.
    Telepon { hilang: Vec<(String, String)>, bicara: Vec<(String, u32)> },
    Kontak(Vec<Kontak>),
    /// Tugas yang belum selesai dan persennya.
    Tugas(Vec<(String, u32)>),
    /// `acara` hari ini (pukul, judul); `berikut` = indeks yang belum lewat.
    Kalender { tanggal: u32, hari: String, acara: Vec<(String, String)>, berikut: Option<usize> },
    Musik { judul: String, artis: String, posisi: f32, detik: f32, jalan: bool },
    Setelan { baterai: Option<i32>, wifi: String, bt: bool },
    /// Terbaru dulu.
    Catatan(Vec<String>),
    Hitung { soal: String, hasil: String },
    /// Folder (nama, byte, besarnya sebagai teks) dan sisa ruang (GB).
    Berkas { folder: Vec<(String, u64, String)>, bebas: Option<f64> },
    /// Empty-state untuk tile >= 2x1 saat data nyata belum tersedia.
    Kosong { utama: String, sub: String },
    /// Status container Android Apps dan jumlah aplikasi terpasang.
    Android { jalan: bool, jumlah: usize },
    /// Jumlah pesan dan cuplikan pesan terbaru (pengirim, isi).
    Pesan { jumlah: usize, terbaru: Option<(String, String)> },
    /// Arah kompas dalam derajat (0..360) bila sensor tersedia.
    Kompas { derajat: Option<i32> },
    /// Jumlah rekaman suara tersimpan.
    Rekam { jumlah: usize },
}

pub struct Ubin<'a> {
    pub nama: &'a str,
    pub ikon: MiniIcon,
    pub isi: &'a Isi,
    /// Ukuran dalam petak: 1x1, 2x1, 2x2, 4x2.
    pub petak: (usize, usize),
    /// Kotak di layar, px CSS.
    pub kotak: [f32; 4],
    /// Detik berjalan, untuk hujan dan mosaik.
    pub waktu: f32,
}

/// Wajah kedua: (judul, isi, keterangan).
pub type Belakang = (String, String, String);

fn di(x: f32, y: f32, w: f32, h: f32) -> S {
    let mut s = S::baru();
    s.gaya.position = Position::Absolute;
    s.gaya.inset = Rect { left: length(x), right: auto(), top: length(y), bottom: auto() };
    s.gaya.size = Size { width: length(w.max(0.0)), height: length(h.max(0.0)) };
    s
}

fn blok(x: f32, y: f32, w: f32, h: f32, radius: f32, latar: Warna) -> S {
    S { latar: Some(latar), radius, ..di(x, y, w, h) }
}

fn teks(x: f32, y: f32, w: f32, huruf: f32, isi: impl Into<String>) -> S {
    S { teks: Some(isi.into()), huruf, pangkas: true, ..di(x, y, w, huruf * 1.25) }
}

/// Teks selebar isinya: `x` dari kiri, atau dari kanan bila `kanan`.
fn lepas(x: f32, y: f32, h: f32, huruf: f32, kanan: bool, isi: impl Into<String>) -> S {
    let mut s = S { teks: Some(isi.into()), huruf, ..di(x, y, 0.0, h) };
    s.gaya.size.width = auto();
    if kanan {
        s.gaya.inset = Rect { left: auto(), right: length(x), top: length(y), bottom: auto() };
    }
    s
}

fn ikon(x: f32, y: f32, d: f32, i: MiniIcon) -> S {
    S { ikon: Some(i), ..di(x, y, d, d) }
}

fn samar(s: S, alfa: f32) -> S {
    S { alfa, ..s }
}

/// Warna teks di atas `Campur(n)`.
fn di_atas(n: f32) -> Warna {
    if n > 70.0 { Warna::On } else { Warna::Fg }
}

fn campur(n: f32) -> Warna {
    Warna::Campur(n.clamp(0.0, 100.0) as u8)
}

/// Isi di dalam bidang beraksen memakai warna `--on`.
fn balik_warna(s: &mut S) {
    if s.warna == Warna::Fg {
        s.warna = Warna::On;
    }
    s.anak.iter_mut().for_each(balik_warna);
}

fn gb(mb: u64) -> String {
    let t = format!("{:.1}", mb as f32 / 1024.0);
    t.strip_suffix(".0").map_or(t.clone(), String::from)
}

fn depan(nama: &str) -> &str {
    nama.split(' ').next().unwrap_or(nama)
}

/// Tinggi tiap batang gelombang lagu, 0..1 (`wav` di mockup).
fn gelombang(n: usize) -> impl Iterator<Item = f32> {
    (0..n).map(|i| {
        let i = i as f32;
        0.16 + 0.84 * ((i * 0.9 + 1.0).sin() * (i * 0.23 + 1.0).sin() * (i * 0.061).cos()).abs()
    })
}

/// 128 kotak dibagi menurut pemiliknya; jumlahnya selalu 128.
fn bagi_sel(total: u64, pemilik: [u64; 5]) -> [usize; 5] {
    let mut hasil = [0; 5];
    let (mut jumlah, mut lalu) = (0, 0);
    for (h, mb) in hasil.iter_mut().zip(pemilik) {
        jumlah += mb;
        let batas = ((jumlah * 128 + total / 2) / total.max(1)).min(128) as usize;
        *h = batas - lalu;
        lalu = batas;
    }
    hasil[4] += 128 - lalu;
    hasil
}

/// (jam kering pertama sesudah hujan hari ini, jam dengan peluang tertinggi mulai `jam`).
fn ramalan(hujan: &[u32; 24], jam: usize) -> (Option<usize>, Option<usize>) {
    let puncak = (jam..24).filter(|&h| hujan[h] > 0).max_by_key(|&h| (hujan[h], 24 - h));
    let kering = puncak.and_then(|p| (p..24).find(|&h| hujan[h] == 0));
    (kering, puncak)
}

impl Ubin<'_> {
    fn w(&self) -> f32 {
        self.kotak[2]
    }
    fn h(&self) -> f32 {
        self.kotak[3]
    }
    fn tepi(&self) -> f32 {
        if self.petak.0 < 2 { 8.0 } else { 12.0 }
    }

    fn label(&self, t: impl Into<String>) -> S {
        let bawah = if self.petak.0 < 2 { 8.0 } else { 10.0 };
        teks(self.tepi(), self.h() - bawah - 15.0, self.w() - 2.0 * self.tepi() + 4.0, 12.0, t)
    }

    fn besar(&self, t: impl Into<String>, huruf: f32, atas: f32, satuan: &str) -> S {
        let mut s = di(self.tepi(), atas, 0.0, huruf * 1.1);
        s.gaya.size.width = auto();
        let mut angka = S { teks: Some(t.into()), huruf, jarak: -0.04 * huruf, tabular: true, ..S::baru() };
        angka.gaya.size.height = length(huruf * 1.1);
        s.anak.push(angka);
        if !satuan.is_empty() {
            // satu garis dasar dengan angkanya
            let mut u = S { teks: Some(satuan.into()), huruf: 13.0, ..S::baru() };
            u.gaya.size.height = length(16.0_f32);
            u.gaya.margin.top = length((0.914 * huruf - 12.7).max(0.0));
            u.gaya.margin.left = length(if satuan.starts_with('/') { 0.0 } else { 4.0_f32 });
            s.anak.push(u);
        }
        s
    }

    fn baris(&self, t: impl Into<String>, atas: f32, huruf: f32) -> S {
        teks(12.0, atas, self.w() - 24.0, huruf, t)
    }

    /// Permukaan yang naik dari bawah setinggi nilainya; isinya terbaca di kedua sisi.
    fn level(&self, isi: impl Fn() -> Vec<S>, nilai: f32) -> Vec<S> {
        let mut anak = isi();
        if nilai > 0.0 {
            let mut penuh = S { potong: Some(nilai.min(1.0)), anak: isi(), ..blok(0.0, 0.0, self.w(), self.h(), RADIUS, Warna::Acc) };
            penuh.anak.iter_mut().for_each(balik_warna);
            anak.push(penuh);
        }
        anak
    }

    fn garis(&self, atas: f32, isi: f32) -> Vec<S> {
        let w = self.w() - 24.0;
        vec![blok(12.0, atas, w, 4.0, 2.0, campur(20.0)), blok(12.0, atas, w * isi.clamp(0.0, 1.0), 4.0, 2.0, Warna::Acc)]
    }

    fn sel(&self, x: f32, y: f32, s: f32, g: f32, total: u64, pemilik: [u64; 5]) -> S {
        let mut bidang = di(x, y, 16.0 * (s + g), 8.0 * (s + g));
        let warna = bagi_sel(total, pemilik).into_iter().zip(WARNA_MEMORI).flat_map(|(n, w)| std::iter::repeat_n(w, n));
        bidang.anak = warna.enumerate().map(|(i, w)| blok((i % 16) as f32 * (s + g), (i / 16) as f32 * (s + g), s, s, s / 5.0, campur(w))).collect();
        bidang
    }

    #[allow(clippy::too_many_arguments)]
    fn hujan(&self, hujan: &[u32; 24], x: f32, y: f32, lebar: f32, dari: usize, n: usize, hh: f32, jam: bool) -> Vec<S> {
        let mut hasil = Vec::new();
        for i in 0..n {
            let (hr, k) = ((dari + i) % 24, lebar / n as f32);
            let (tetes, cx, langkah) = (hujan[hr].div_ceil(20), x + i as f32 * k + k / 2.0, hh / 4.0);
            for j in 0..tetes as usize {
                let t = (self.waktu / 1.4 + ((i * 7 + j * 5) % 14) as f32 / 14.0).fract();
                let alfa = if t < 0.4 { 0.35 + 0.65 * t / 0.4 } else { 1.0 - 0.65 * (t - 0.4) / 0.6 };
                let py = y + j as f32 * langkah + (i % 2) as f32 * 3.0 - 3.0 + 8.0 * t;
                hasil.push(samar(blok(cx - 3.0 + (j % 2) as f32 * 3.0 - 2.0 * t, py, 3.0, (langkah - 2.0).min(10.0), 1.5, Warna::Acc), alfa));
            }
            if tetes == 0 {
                hasil.push(blok(cx - 4.0, y + hh / 2.0 - 4.0, 8.0, 8.0, 4.0, campur(if (6..19).contains(&hr) { 80.0 } else { 32.0 })));
            }
            if jam && i % 2 == 0 {
                hasil.push(S { tengah: true, pangkas: false, ..samar(teks(cx - 9.0, y + hh + 2.0, 18.0, 10.0, format!("{hr:02}")), 0.6) });
            }
        }
        hasil
    }

    /// Gelembung telepon; `nada` kosong = tak terjawab, hanya garis putus-putus.
    fn gelembung(&self, x: f32, y: f32, d: f32, nama: &str, sub: &str, nada: Option<f32>) -> S {
        let mut s = di(x, y, d, d);
        let warna = nada.map_or(Warna::Fg, di_atas);
        match nada {
            Some(n) => (s.latar, s.radius) = (Some(campur(n)), d / 2.0),
            None => {
                let n = (std::f32::consts::PI * d / 7.0) as usize;
                s.anak.extend((0..n).map(|i| {
                    let (sin, cos) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
                    let r = d / 2.0 - 1.5;
                    blok(d / 2.0 + r * cos - 1.5, d / 2.0 + r * sin - 1.5, 3.0, 3.0, 1.5, Warna::Acc)
                }));
            }
        }
        let huruf = if d > 70.0 { 16.0 } else if d > 44.0 { 13.0 } else { 12.0 };
        let dua = !sub.is_empty() && d > 48.0;
        let (tinggi, tinggi_sub) = (huruf * 1.15, if dua { 12.65 } else { 0.0 });
        let atas = (d - tinggi - tinggi_sub) / 2.0;
        let tulis = |y: f32, h: f32, huruf: f32, t: &str| S { teks: Some(t.into()), huruf, warna, tengah: true, pangkas: true, ..di(4.0, y, d - 8.0, h) };
        s.anak.push(tulis(atas, tinggi, huruf, nama));
        if dua {
            s.anak.push(samar(tulis(atas + tinggi, tinggi_sub, 11.0, sub), 0.8));
        }
        s
    }

    /// Mosaik orang: makin terang makin sering bicara; sebagian sesekali berbalik.
    fn mosaik(&self, orang: &[Kontak], n: usize, (kolom, baris): (usize, usize), tinggi: f32, penuh: bool) -> Vec<S> {
        let (w, h) = ((self.w() - 16.0 - (kolom - 1) as f32 * 3.0) / kolom as f32, (tinggi - (baris - 1) as f32 * 3.0) / baris as f32);
        (0..kolom * baris)
            .map(|i| {
                let (x, mut y) = (8.0 + (i % kolom) as f32 * (w + 3.0), 8.0 + (i / kolom) as f32 * (h + 3.0));
                let Some(o) = orang.get(i).filter(|_| i < n) else {
                    let mut s = blok(x, y, w, h, 4.0, campur(12.0));
                    s.anak.push(ikon((w - 20.0) / 2.0, (h - 20.0) / 2.0, 20.0, MiniIcon::Users));
                    return s;
                };
                let mut hh = h;
                if penuh && i % 3 == 1 {
                    let skala = berkedip(self.waktu - i as f32 * 1.3);
                    (y, hh) = (y + h * (1.0 - skala) / 2.0, h * skala);
                }
                let nada = 12.0 + o.bicara * 9.5;
                let mut s = S { klip: true, ..blok(x, y, w, hh, 4.0, campur(nada)) };
                let (huruf, sub) = if penuh { (20.0, 11.0) } else { (13.0, 0.0) };
                let atas = (hh - huruf * 1.1 - sub) / 2.0;
                let tulis = |y: f32, h: f32, huruf: f32, t: String| S { teks: Some(t), huruf, warna: di_atas(nada), tengah: true, pangkas: true, ..di(1.0, y, w - 2.0, h) };
                s.anak.push(tulis(atas, huruf * 1.1, huruf, o.nama.chars().take(1).collect()));
                if penuh {
                    s.anak.push(tulis(atas + huruf * 1.1, sub, 10.0, depan(&o.nama).into()));
                }
                s
            })
            .collect()
    }

    fn polos(&self) -> Vec<S> {
        let (x, d) = (self.tepi(), if self.petak.1 > 1 { 40.0 } else { 24.0 });
        vec![ikon(x, x, d, self.ikon), self.label(self.nama)]
    }

    fn isi_wajah(&self) -> Vec<S> {
        let ((w, h), (lebar, tinggi)) = (self.petak, (self.w(), self.h()));
        let (kecil, tegak, panjang) = (w < 2, h > 1, w > 2);
        // letak yang di mockup dihitung untuk petak 165 x 166 mengikuti ukuran petaknya
        let s = tinggi / if tegak { 166.0 } else { 80.0 };
        let mut a = Vec::new();
        match self.isi {
            Isi::Foto => {}
            Isi::Jam { waktu, isi, jalan, menit } => {
                let label = if kecil { "Timer".into() } else if *jalan { "Timer running".into() } else { format!("Timer paused, {menit} min") };
                if kecil {
                    a.extend([self.besar(waktu, 20.0, 8.0, ""), self.label(label)]);
                } else if tegak {
                    return self.level(|| vec![self.besar(waktu, 52.0, 44.0 * s, ""), self.label(label.clone())], *isi);
                } else {
                    a.push(self.besar(waktu, 30.0, 8.0, ""));
                    a.extend(self.garis(44.0, *isi));
                    a.push(self.label(label));
                }
            }
            Isi::Air { gelas, target } => {
                return self.level(
                    || {
                        let mut v = vec![self.besar(gelas.to_string(), if tegak { 54.0 } else { 26.0 }, 8.0, &format!("/{target}"))];
                        if tegak {
                            let sisa = target.saturating_sub(*gelas);
                            v.push(self.baris(match sisa { 0 => "Goal reached".into(), 1 => "1 cup to go".into(), n => format!("{n} cups to go") }, 76.0, 13.0));
                        }
                        v.push(self.label(if kecil { "Water" } else { "Water, cups today" }));
                        v
                    },
                    *gelas as f32 / (*target).max(1) as f32,
                )
            }
            Isi::Memori { total, pemilik } => {
                let (total, kosong) = (*total, pemilik[4]);
                let pakai = gb(total.saturating_sub(kosong));
                if kecil {
                    let c = (lebar - 16.0) / 16.0;
                    a.extend([self.sel(8.0, 12.0, c * 0.8, c * 0.2, total, *pemilik), self.label(format!("{pakai} GB"))]);
                } else if !tegak {
                    let (angka, satuan) = if kosong >= 1024 { (gb(kosong), "GB free") } else { (kosong.to_string(), "MB free") };
                    let huruf = if angka.len() >= 4 { 22.0 } else { 28.0 };
                    a.extend([self.besar(angka, huruf, 8.0, ""), self.sel(lebar - 92.0, 14.0, 4.2, 0.8, total, *pemilik), self.label(satuan)]);
                } else {
                    a.push(self.besar(&pakai, 32.0, 8.0, &format!("of {} GB", gb(total))));
                    if !panjang {
                        let c = (lebar - 24.0) / 16.0;
                        a.extend([self.sel(12.0, 56.0, c - 2.0, 2.0, total, *pemilik), self.label(format!("{kosong} MB free"))]);
                    } else {
                        a.push(self.sel(12.0, 52.0 * s, 8.6 * s, 2.0 * s, total, *pemilik));
                        let kiri = 200.0 * s;
                        for (r, (nama, i)) in [("Android", 0), ("System", 1), ("Cache", 3), ("Free", 4)].into_iter().enumerate() {
                            let y = (52.0 + 21.0 * r as f32) * s;
                            a.push(blok(kiri, y + 6.0, 9.0, 9.0, 2.0, campur(WARNA_MEMORI[i])));
                            a.push(teks(kiri + 15.0, y + 3.0, 60.0, 12.0, nama));
                            a.push(samar(lepas(12.0, y + 3.0, 15.0, 12.0, true, format!("{} MB", pemilik[i])), 0.75));
                        }
                        a.push(self.label("Memory"));
                    }
                }
            }
            Isi::Cuaca { suhu, hujan, jam, kota } => {
                let derajat = format!("{}°", suhu[*jam]);
                let (kering, puncak) = ramalan(hujan, *jam);
                let label = match (kering, puncak) {
                    (Some(j), _) => format!("Dry from {j:02}:00"),
                    (None, Some(_)) => "Rain until midnight".into(),
                    _ => "Dry today".into(),
                };
                if kecil {
                    a.push(self.besar(derajat, 26.0, 8.0, ""));
                    a.extend(self.hujan(hujan, lebar - 30.0, 12.0, 24.0, *jam, 2, 32.0, false));
                    a.push(self.label("Weather"));
                } else if !tegak {
                    a.push(self.besar(derajat, 30.0, 6.0, ""));
                    a.extend(self.hujan(hujan, lebar - 82.0, 8.0, 74.0, *jam, 6, 36.0, false));
                    a.push(self.label(label));
                } else {
                    let langit = if puncak.is_some() { "showers" } else { "dry" };
                    a.push(self.besar(derajat, 44.0, 6.0, ""));
                    a.push(self.baris(if panjang { format!("{kota}, {langit}") } else if puncak.is_some() { "Showers".into() } else { "Dry".into() }, 56.0, 13.0));
                    if let Some(p) = puncak.filter(|_| panjang) {
                        a.push(lepas(12.0, 14.0, 16.0, 13.0, true, format!("{}° at {p:02}:00", suhu[p])));
                        a.push(S { warna: Warna::Sec, ..lepas(12.0, 30.0, 16.0, 13.0, true, format!("{}% rain", hujan[p])) });
                    }
                    a.extend(self.hujan(hujan, 8.0, 80.0 * s, lebar - 16.0, *jam, if panjang { 12 } else { 7 }, 40.0 * s, true));
                    a.push(self.label(label));
                }
            }
            Isi::Telepon { hilang, .. } if kecil => {
                if hilang.is_empty() {
                    return self.polos();
                }
                a.extend([self.gelembung(8.0, 8.0, 46.0 * s, &hilang.len().to_string(), "", None), self.label("Missed")]);
            }
            Isi::Telepon { hilang, bicara } => {
                let label = match hilang.len() {
                    0 => "Recent calls".into(),
                    1 => "1 missed call".into(),
                    n => format!("{n} missed calls"),
                };
                let luput = hilang.first();
                if !tegak {
                    let (nama, ket, nada) = match (luput, bicara.first()) {
                        (Some((n, p)), _) => (n, p.clone(), None),
                        (None, Some((n, m))) => (n, format!("{m} min"), Some(60.0)),
                        _ => return self.polos(),
                    };
                    a.push(self.gelembung(10.0, 8.0, 44.0, &nama.chars().take(1).collect::<String>(), "", nada));
                    a.push(teks(64.0, 12.0, lebar - 72.0, 14.0, depan(nama)));
                    a.push(samar(teks(64.0, 32.0, lebar - 72.0, 12.0, ket), 0.7));
                } else {
                    let mut lain = bicara.iter().filter(|b| luput.is_none_or(|l| l.0 != b.0));
                    let tempat = if panjang { [[14, 12, 116], [136, 10, 76], [206, 62, 70], [140, 92, 44]] } else { [[8, 8, 88], [100, 12, 56], [84, 74, 60], [30, 100, 36]] };
                    for (i, t) in tempat.into_iter().enumerate() {
                        let [x, y, d] = t.map(|v| v as f32 * s);
                        if i == 1 {
                            a.extend(luput.map(|l| self.gelembung(x, y, d, depan(&l.0), "missed", None)));
                        } else if let Some((n, m)) = lain.next() {
                            a.push(self.gelembung(x, y, d, depan(n), &format!("{m} min"), Some([82.0, 0.0, 34.0, 20.0][i])));
                        }
                    }
                    if let Some((n, p)) = luput.filter(|_| panjang) {
                        a.push(lepas(12.0, 14.0, 16.0, 13.0, true, depan(n)));
                        a.push(S { warna: Warna::Sec, ..lepas(12.0, 30.0, 16.0, 13.0, true, p.clone()) });
                    }
                }
                a.push(self.label(label));
            }
            Isi::Kontak(orang) => {
                a = match (w, tegak) {
                    (1, _) => self.mosaik(orang, 4, (2, 2), 44.0 * s, false),
                    (_, false) => self.mosaik(orang, 4, (4, 1), 44.0 * s, true),
                    (2, _) => self.mosaik(orang, 8, (3, 3), 128.0 * s, true),
                    _ => self.mosaik(orang, 8, (4, 2), 128.0 * s, true),
                };
                a.push(self.label(if kecil { "People" } else { "Favourites first" }));
            }
            Isi::Tugas(t) => {
                if kecil {
                    return vec![self.besar(t.len().to_string(), 26.0, 8.0, ""), self.label(self.nama)];
                }
                let habis = [("All done".to_string(), 100)];
                let (n, hh) = if tegak { (4, 29.0 * s) } else { (2, 19.0) };
                for (i, (nama, p)) in if t.is_empty() { &habis[..] } else { t }.iter().take(n).enumerate() {
                    let (y, bw) = (8.0 + i as f32 * (hh + 3.0), lebar - 16.0);
                    a.push(blok(8.0, y, bw, hh, 4.0, campur(10.0)));
                    a.push(S { mendatar: true, potong: Some(*p as f32 / 100.0), ..di(8.0, y, bw, hh) });
                    a.last_mut().unwrap().anak.push(blok(0.0, 0.0, bw, hh, 4.0, campur(34.0)));
                    let ty = y + (hh - 15.0) / 2.0;
                    a.push(teks(12.0, ty, bw - 48.0, 12.0, nama));
                    a.push(samar(lepas(12.0, ty, 15.0, 12.0, true, format!("{p}%")), 0.8));
                }
                a.push(self.label(if t.len() == 1 { "1 task left".into() } else { format!("{} tasks left", t.len()) }));
            }
            Isi::Kalender { tanggal, hari, acara, berikut } => {
                if kecil {
                    a.extend([self.besar(tanggal.to_string(), 26.0, 8.0, ""), self.label("Calendar")]);
                } else if tegak {
                    a.push(self.besar(tanggal.to_string(), 34.0, 6.0, hari));
                    for (i, (pukul, judul)) in acara.iter().take(3).enumerate() {
                        let y = 52.0 + 28.0 * i as f32 + 6.5;
                        a.push(S { warna: Warna::Acc, ..teks(12.0, y, 40.0, 12.0, pukul) });
                        a.push(teks(52.0, y, lebar - 64.0, 12.0, judul));
                    }
                    if acara.is_empty() {
                        a.push(S { warna: Warna::Sec, ..self.baris("A free day", 52.0, 12.0) });
                    }
                    a.push(self.label("Calendar"));
                } else {
                    let (pukul, judul) = berikut.and_then(|i| acara.get(i)).map_or(("Free", "Nothing planned"), |x| (&x.0, &x.1));
                    a.push(S { warna: Warna::Acc, ..self.baris(pukul, 6.0, 20.0) });
                    a.extend([self.baris(judul, 34.0, 13.0), self.label(format!("{hari} {tanggal}, next"))]);
                }
            }
            Isi::Musik { .. } if kecil => return self.polos(),
            Isi::Musik { judul, artis, posisi, detik, jalan } => {
                let bagian = posisi / detik.max(1.0);
                a.push(self.baris(judul, if tegak { 12.0 } else { 14.0 }, if panjang { 18.0 } else { 14.0 }));
                if tegak {
                    a.push(samar(self.baris(artis, if panjang { 38.0 } else { 32.0 }, 12.0), 0.7));
                    let n = if panjang { 60 } else { 28 };
                    let k = (lebar - 24.0 + 2.0) / n as f32;
                    for (i, v) in gelombang(n).enumerate() {
                        let (t, warna) = (v * 56.0 * s, if (i as f32 / n as f32) < bagian { Warna::Acc } else { campur(26.0) });
                        a.push(blok(12.0 + i as f32 * k, 68.0 * s + (56.0 * s - t) / 2.0, k - 2.0, t, (k / 2.0 - 1.0).min(2.0), warna));
                    }
                } else {
                    a.extend(self.garis(44.0, bagian));
                }
                a.push(self.label(format!("{} {:02}:{:02}", if *jalan { "Playing" } else { "Paused" }, *posisi as u32 / 60, *posisi as u32 % 60)));
            }
            Isi::Setelan { .. } if kecil => return self.polos(),
            Isi::Setelan { baterai, wifi, bt } => {
                match baterai {
                    Some(b) => {
                        let mut isi = S { mendatar: true, potong: Some(*b as f32 / 100.0), ..di(0.0, 0.0, lebar, tinggi) };
                        isi.anak.push(blok(0.0, 0.0, lebar, tinggi, RADIUS, campur(34.0)));
                        a.extend([isi, self.besar(format!("{b}%"), if tegak { 44.0 } else { 30.0 }, 8.0, "battery")]);
                    }
                    None => a.push(ikon(12.0, 12.0, if tegak { 40.0 } else { 24.0 }, self.ikon)),
                }
                if tegak {
                    a.push(self.baris(wifi, 68.0, 14.0));
                    a.push(samar(self.baris(if *bt { "Bluetooth on" } else { "Bluetooth off" }, 92.0, 14.0), 0.75));
                }
                a.push(self.label("Settings"));
            }
            Isi::Catatan(c) if kecil || c.is_empty() => return self.polos(),
            Isi::Catatan(c) => {
                for (i, x) in c.iter().take(if tegak { 4 } else { 1 }).enumerate() {
                    if tegak {
                        let y = 10.0 + 31.0 * i as f32;
                        a.push(self.baris(super::notes::judul(x), y + 7.0, 13.0));
                        a.push(blok(12.0, y + 30.0, lebar - 24.0, 1.0, 0.0, campur(20.0)));
                    } else {
                        let sisa = x.lines().skip(1).collect::<Vec<_>>().join(" ");
                        a.extend([self.baris(super::notes::judul(x), 14.0, 13.0), S { warna: Warna::Sec, ..self.baris(sisa, 32.0, 12.0) }]);
                    }
                }
                a.push(self.label(if c.len() == 1 { "1 note".into() } else { format!("{} notes", c.len()) }));
            }
            Isi::Hitung { .. } if kecil => return self.polos(),
            Isi::Hitung { soal, hasil } => {
                let huruf: f32 = if tegak { 52.0 } else { 24.0 };
                // hasil yang panjang mengecil, tidak keluar petak
                let huruf = huruf.min((lebar - 24.0) / (hasil.chars().count().max(1) as f32 * 0.6));
                a.push(S { warna: Warna::Sec, ..lepas(12.0, if tegak { 10.0 } else { 6.0 }, 16.0, 13.0, true, format!("{soal} =")) });
                a.push(S { jarak: -0.03 * huruf, ..lepas(12.0, if tegak { 36.0 } else { 24.0 }, huruf * 1.25, huruf, true, hasil) });
                a.push(self.label("Calculator"));
            }
            Isi::Kamera if kecil => return self.polos(),
            Isi::Kamera => {
                let vh = tinggi - 26.0;
                for (kanan, bawah) in [(false, false), (true, false), (false, true), (true, true)] {
                    let (x, y) = (if kanan { lebar - 20.0 } else { 8.0 }, if bawah { vh - 20.0 } else { 8.0 });
                    a.push(samar(blok(x, if bawah { y + 10.0 } else { y }, 12.0, 2.0, 1.0, Warna::Fg), 0.55));
                    a.push(samar(blok(if kanan { x + 10.0 } else { x }, if bawah { y } else { y + 2.0 }, 2.0, 10.0, 1.0, Warna::Fg), 0.55));
                }
                let d = if tegak { 52.0 } else { 30.0 };
                for (kurang, warna) in [(0.0, Warna::Fg), (2.0, Warna::Card), (if tegak { 7.0 } else { 5.0 }, Warna::Acc)] {
                    let r = d / 2.0 - kurang;
                    a.push(blok(lebar / 2.0 - r, vh / 2.0 - r, 2.0 * r, 2.0 * r, r, warna));
                }
                a.push(self.label("Camera"));
            }
            Isi::Berkas { folder, .. } if kecil || folder.is_empty() => return self.polos(),
            Isi::Berkas { folder, bebas } => {
                let peta_h = (tinggi - 26.0).max(20.0);
                let nilai: Vec<f32> = folder.iter().map(|f| f.1 as f32 / 1e6).collect();
                let terbesar = nilai.iter().copied().fold(1.0, f32::max);
                for (k, (f, v)) in petak(&nilai, lebar + 2.0, peta_h, 0.045).into_iter().zip(folder.iter().zip(&nilai)) {
                    let (x, y, bw, bh) = (k[0] * (lebar + 2.0), k[1] * peta_h, k[2] * (lebar + 2.0), k[3] * peta_h);
                    let nada = 14.0 + v / terbesar * 70.0;
                    a.push(blok(x, y, bw - 2.0, bh - 2.0, 3.0, campur(nada)));
                    if bw > 56.0 && bh > if tegak { 44.0 } else { 42.0 } {
                        let (kx, ky) = (x + if x < 2.0 { 12.0 } else { 8.0 }, y + if y < 2.0 { 9.0 } else { 6.0 });
                        let sisa = x + bw - 6.0 - kx;
                        a.push(S { warna: di_atas(nada), ..teks(kx, ky, sisa, 12.0, &f.0) });
                        a.push(S { warna: di_atas(nada), ..samar(teks(kx, ky + 15.0, sisa, 12.0, &f.2), 0.75) });
                    }
                }
                a.push(self.label(bebas.map_or("Files".into(), |g| format!("{g:.1} GB free"))));
            }
            Isi::Kosong { .. } if kecil => return self.polos(),
            Isi::Kosong { utama, sub } => {
                let d = if tegak { 28.0 } else { 20.0 };
                a.push(samar(ikon(lebar - 12.0 - d, 10.0, d, self.ikon), 0.35));
                a.push(teks(12.0, if tegak { 12.0 } else { 10.0 }, lebar - 24.0 - d, if tegak { 24.0 } else { 16.0 }, utama));
                a.push(S { warna: Warna::Sec, ..self.baris(sub, if tegak { 46.0 } else { 32.0 }, 12.0) });
                a.push(self.label(self.nama));
            }
            Isi::Android { .. } if kecil => return self.polos(),
            Isi::Android { jalan, jumlah } => {
                let satuan = if *jumlah == 1 { "app" } else { "apps" };
                a.push(blok(lebar - 22.0, 14.0, 10.0, 10.0, 5.0, if *jalan { Warna::Acc } else { campur(26.0) }));
                a.push(self.besar(jumlah.to_string(), if tegak { 44.0 } else { 28.0 }, 8.0, satuan));
                if tegak {
                    a.push(S {
                        warna: if *jalan { Warna::Acc } else { Warna::Sec },
                        ..self.baris(if *jalan { "Container running" } else { "Container stopped" }, 66.0, 13.0)
                    });
                    a.push(self.label(self.nama));
                } else {
                    a.push(self.label(if *jalan { "Android · Running" } else { "Android · Stopped" }));
                }
            }
            Isi::Pesan { .. } if kecil => return self.polos(),
            Isi::Pesan { jumlah, terbaru } => {
                let d = if tegak { 24.0 } else { 18.0 };
                match terbaru {
                    Some((pengirim, isi)) => {
                        if tegak {
                            a.push(samar(ikon(lebar - 12.0 - d, 12.0, d, self.ikon), 0.35));
                            a.push(teks(12.0, 12.0, lebar - 24.0 - d, 16.0, pengirim));
                            a.push(S { warna: Warna::Sec, ..self.baris(isi, 36.0, 13.0) });
                        } else {
                            a.push(self.baris(pengirim, 10.0, 14.0));
                            a.push(S { warna: Warna::Sec, ..self.baris(isi, 30.0, 12.0) });
                        }
                        a.push(self.label(match jumlah {
                            0 => self.nama.into(),
                            1 => "1 message".into(),
                            n => format!("{n} messages"),
                        }));
                    }
                    None => {
                        a.push(samar(ikon(lebar - 12.0 - d, 10.0, d, self.ikon), 0.35));
                        a.push(teks(12.0, if tegak { 12.0 } else { 10.0 }, lebar - 24.0 - d, if tegak { 24.0 } else { 16.0 }, "No messages"));
                        a.push(S { warna: Warna::Sec, ..self.baris("Tap to start a chat", if tegak { 46.0 } else { 32.0 }, 12.0) });
                        a.push(self.label(self.nama));
                    }
                }
            }
            Isi::Kompas { .. } if kecil => return self.polos(),
            Isi::Kompas { derajat } => match derajat {
                Some(deg) => {
                    let d = deg.rem_euclid(360);
                    let arah = arah_kompas(d);
                    a.push(self.besar(format!("{d}°"), if tegak { 44.0 } else { 28.0 }, 8.0, arah));
                    if tegak {
                        let (cx, cy, r) = (lebar - 38.0, 88.0 * s, 20.0);
                        for i in 0..8 {
                            let (sin, cos) = (i as f32 / 8.0 * std::f32::consts::TAU).sin_cos();
                            a.push(blok(cx + r * cos - 1.5, cy + r * sin - 1.5, 3.0, 3.0, 1.5, campur(26.0)));
                        }
                        let (sin, cos) = ((d as f32 - 90.0).to_radians()).sin_cos();
                        a.push(blok(cx + r * cos - 3.5, cy + r * sin - 3.5, 7.0, 7.0, 3.5, Warna::Acc));
                        a.push(self.label(format!("Heading {arah}")));
                    } else {
                        a.push(self.label(self.nama));
                    }
                }
                None => {
                    let d = if tegak { 28.0 } else { 20.0 };
                    a.push(samar(ikon(lebar - 12.0 - d, 10.0, d, self.ikon), 0.35));
                    a.push(self.besar("--°", if tegak { 40.0 } else { 26.0 }, 8.0, ""));
                    if tegak {
                        a.push(S { warna: Warna::Sec, ..self.baris("Tap to open compass", 62.0, 12.0) });
                    }
                    a.push(self.label(self.nama));
                }
            },
            Isi::Rekam { .. } if kecil => return self.polos(),
            Isi::Rekam { jumlah } => {
                let satuan = if *jumlah == 1 { "clip" } else { "clips" };
                a.push(self.besar(jumlah.to_string(), if tegak { 44.0 } else { 28.0 }, 8.0, satuan));
                if tegak {
                    let n = if panjang { 36 } else { 18 };
                    let k = (lebar - 24.0 + 2.0) / n as f32;
                    let warna = if *jumlah > 0 { Warna::Acc } else { campur(26.0) };
                    for (i, v) in gelombang(n).enumerate() {
                        let t = v * 36.0 * s;
                        a.push(blok(12.0 + i as f32 * k, 74.0 * s + (36.0 * s - t) / 2.0, k - 2.0, t, (k / 2.0 - 1.0).min(2.0), warna));
                    }
                }
                a.push(self.label(if *jumlah == 0 { "Tap to record" } else { self.nama }));
            }
            Isi::Polos => return self.polos(),
        }
        a
    }

    fn alas(&self, latar: Option<Warna>, anak: Vec<S>) -> S {
        let [x, y, w, h] = self.kotak;
        S { latar, radius: RADIUS, klip: true, anak, ..di(x, y, w, h) }
    }

    /// Wajah depan.
    pub fn muka(&self) -> S {
        self.alas(Some(Warna::Card), self.isi_wajah())
    }

    /// Wajah kedua yang bergantian tampil.
    pub fn punggung(&self, (judul, isi, label): &Belakang) -> S {
        self.alas(Some(Warna::Card), vec![self.baris(judul, 8.0, 22.0), S { warna: Warna::Sec, ..self.baris(isi, 38.0, 13.0) }, self.label(label)])
    }

    /// Bayangan dan nama di atas foto.
    pub fn tutup_foto(&self) -> S {
        let mut anak = Vec::new();
        if self.petak.0 > 1 {
            // baris 1 px supaya mengikuti sudut bulat fotonya
            anak.extend((0..36).map(|i| {
                let dalam = (RADIUS - 35.5 + i as f32).max(0.0);
                let x = RADIUS - (RADIUS * RADIUS - dalam * dalam).max(0.0).sqrt();
                samar(blok(x, self.h() - 36.0 + i as f32, self.w() - 2.0 * x, 1.0, 0.0, Warna::Tetap(0)), 0.7 * (i as f32 + 0.5) / 36.0)
            }));
        }
        anak.push(S { warna: Warna::Tetap(0xff_ffff), ..self.label(self.nama) });
        self.alas(None, anak)
    }

    /// Titik tumpukan di tepi kanan: `kini` dari `n` app.
    pub fn titik(&self, n: usize, kini: usize) -> S {
        let tinggi = 8.0 + 10.0 + (n - 1) as f32 * 7.0;
        let mut kotak = di(self.w() - 13.0, (self.h() - tinggi) / 2.0, 10.0, tinggi);
        kotak.anak.push(samar(blok(0.0, 0.0, 10.0, tinggi, 5.0, Warna::Tetap(0)), 0.35));
        let mut y = 4.0;
        for i in 0..n {
            let (t, alfa) = if i == kini { (10.0, 0.9) } else { (4.0, 0.4) };
            kotak.anak.push(samar(blok(3.0, y, 4.0, t, 2.0, Warna::Fg), alfa));
            y += t + 3.0;
        }
        self.alas(None, vec![kotak])
    }
}

/// Arah mata angin 8 penjuru untuk derajat kompas.
fn arah_kompas(deg: i32) -> &'static str {
    const ARAH: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    ARAH[((deg.rem_euclid(360) + 22) / 45) as usize % 8]
}

const WARNA_MEMORI: [f32; 5] = [100.0, 58.0, 80.0, 32.0, 9.0];

/// Tinggi kotak mosaik yang berbalik tiap 9 detik (`@keyframes flip`).
fn berkedip(t: f32) -> f32 {
    if t < 0.0 {
        return 1.0;
    }
    let p = (t / 9.0).fract();
    let sudut = if p < 0.88 { 0.0 } else { 1.0 - ((p - 0.94) / 0.06).abs() };
    (sudut * std::f32::consts::FRAC_PI_2).cos().max(0.02)
}

/// Ada kotak mosaik yang sedang berbalik.
pub fn mosaik_bergerak(waktu: f32, n: usize) -> bool {
    (1..n).step_by(3).any(|i| berkedip(waktu - i as f32 * 1.3) < 1.0)
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn sel_memori_selalu_128() {
        assert_eq!(bagi_sel(2048, [992, 272, 32, 304, 448]), [62, 17, 2, 19, 28]);
        for p in [[0; 5], [1, 2, 3, 4, 5], [900, 900, 900, 900, 900]] {
            assert_eq!(bagi_sel(1843, p).iter().sum::<usize>(), 128);
        }
    }

    #[test]
    fn kering_sesudah_hujan() {
        let mut hujan = [0; 24];
        hujan[13..19].copy_from_slice(&[20, 55, 80, 70, 30, 10]);
        assert_eq!(ramalan(&hujan, 14), (Some(19), Some(15)));
        assert_eq!(ramalan(&hujan, 20), (None, None));
    }

    #[test]
    fn mosaik_berbalik_lalu_kembali() {
        assert_eq!(berkedip(1.0), 1.0);
        assert!(berkedip(9.0 * 0.94) < 0.05);
        assert!(!mosaik_bergerak(0.0, 8));
    }

    #[test]
    fn arah_kompas_8_penjuru() {
        assert_eq!(arah_kompas(0), "N");
        assert_eq!(arah_kompas(359), "N");
        assert_eq!(arah_kompas(45), "NE");
        assert_eq!(arah_kompas(90), "E");
        assert_eq!(arah_kompas(180), "S");
        assert_eq!(arah_kompas(270), "W");
        assert_eq!(arah_kompas(-90), "W");
    }

    #[test]
    fn varian_baru_render_tanpa_panic() {
        let kasus = [
            Isi::Kosong { utama: "--°".into(), sub: "Tap to load weather".into() },
            Isi::Android { jalan: true, jumlah: 5 },
            Isi::Android { jalan: false, jumlah: 0 },
            Isi::Pesan { jumlah: 2, terbaru: Some(("Budi".into(), "Halo".into())) },
            Isi::Pesan { jumlah: 0, terbaru: None },
            Isi::Kompas { derajat: Some(135) },
            Isi::Kompas { derajat: None },
            Isi::Rekam { jumlah: 3 },
            Isi::Rekam { jumlah: 0 },
        ];
        for isi in &kasus {
            for (petak, kotak) in [
                ((1, 1), [0.0, 0.0, 80.0, 80.0]),
                ((2, 1), [0.0, 0.0, 165.0, 80.0]),
                ((2, 2), [0.0, 0.0, 165.0, 166.0]),
                ((4, 2), [0.0, 0.0, 338.0, 166.0]),
            ] {
                let u = Ubin { nama: "Test", ikon: MiniIcon::Compass, isi, petak, kotak, waktu: 0.0 };
                let s = u.muka();
                assert!(!s.anak.is_empty());
            }
        }
    }
}
