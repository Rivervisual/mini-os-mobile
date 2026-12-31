//! Logika Photos: foto asli dari folder foto, dikelompokkan per tanggal berkasnya. Tidak menggambar layar.
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use crate::mini::system::civil_from_days;

/// Bobot luas petak, sama dengan mockup; paling banyak tujuh foto per hari ditampilkan.
pub const BOBOT: [f32; 7] = [5.0, 3.0, 2.4, 2.0, 1.6, 1.4, 1.2];
/// Lebar sisir (px CSS).
pub const SISIR: f32 = 336.0;
pub const BULAN: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];

pub struct Gambar {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

#[derive(Default)]
pub struct Galeri {
    /// (hari sejak epoch, berkas), urut.
    berkas: Vec<(i64, PathBuf)>,
    dimuat: bool,
    /// (tahun, bulan) yang ditampilkan.
    pub bulan: (i64, u32),
    /// Tanggal terpilih, 1..=sampai.
    pub hari: u32,
    /// Banyak tanggal pada sisir.
    pub sampai: u32,
    /// Berkas yang sedang dibuka penuh.
    pub buka: Option<PathBuf>,
    /// Foto ditampilkan utuh, bukan memenuhi bidang.
    pub utuh: bool,
    cache: HashMap<PathBuf, Option<std::rc::Rc<Gambar>>>,
}

// Rc hanya dipakai di utas UI; simpanan layar mewajibkan Send.
unsafe impl Send for Galeri {}

pub fn jumlah_hari(tahun: i64, bulan: u32) -> u32 {
    match bulan {
        2 if tahun % 4 == 0 && (tahun % 100 != 0 || tahun % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Galeri {
    /// Baca daftar PNG di `dir` sekali. `hari_ini` = hari sejak epoch, `geser` = zona waktu (detik).
    pub fn muat(&mut self, dir: &Path, hari_ini: i64, geser: i64) {
        if self.dimuat {
            return;
        }
        self.dimuat = true;
        self.cache.clear();
        self.berkas = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
            .filter_map(|e| {
                let t = e.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
                Some(((t.as_secs() as i64 + geser).div_euclid(86_400), e.path()))
            })
            .collect();
        self.berkas.sort();
        // bulan foto terbaru; tanpa foto, bulan ini
        let acuan = self.berkas.last().map_or(hari_ini, |b| b.0);
        let (y, m, d) = civil_from_days(acuan);
        let ini = civil_from_days(hari_ini);
        self.bulan = (y, m);
        self.sampai = if (ini.0, ini.1) == (y, m) { ini.2 } else { jumlah_hari(y, m) };
        self.hari = d.min(self.sampai);
    }

    pub fn segarkan(&mut self) {
        self.dimuat = false;
    }

    /// Berkas pada tanggal `hari` di bulan yang tampil.
    pub fn pada(&self, hari: u32) -> Vec<PathBuf> {
        self.berkas
            .iter()
            .filter(|(h, _)| civil_from_days(*h) == (self.bulan.0, self.bulan.1, hari))
            .map(|b| b.1.clone())
            .collect()
    }

    /// Foto terbaru di semua tanggal.
    pub fn terakhir(&self) -> Option<PathBuf> {
        self.berkas.last().map(|b| b.1.clone())
    }

    /// Buka foto di sebelah yang sedang dibuka pada tanggal yang sama.
    pub fn sebelah(&mut self, langkah: i32) {
        let hari = self.pada(self.hari);
        let kini = self.buka.as_ref().and_then(|b| hari.iter().position(|p| p == b));
        if let Some(p) = kini.and_then(|i| hari.get(i.checked_add_signed(langkah as isize)?)) {
            self.buka = Some(p.clone());
        }
    }

    /// Banyak foto tiap tanggal (untuk tinggi sisir), dibatasi 7.
    pub fn hitungan(&self) -> Vec<u32> {
        (1..=self.sampai).map(|d| (self.pada(d).len() as u32).min(7)).collect()
    }

    /// Jari di `bagian` (0..1) lebar sisir.
    pub fn pilih(&mut self, bagian: f32) {
        self.hari = ((bagian * SISIR / self.langkah()).floor() as i64 + 1).clamp(1, i64::from(self.sampai)) as u32;
        self.buka = None;
    }

    pub fn langkah(&self) -> f32 {
        (SISIR / self.sampai.max(1) as f32).min(14.0)
    }

    pub fn gambar(&mut self, p: &Path) -> Option<std::rc::Rc<Gambar>> {
        self.cache.entry(p.to_path_buf()).or_insert_with(|| baca(p).map(std::rc::Rc::new)).clone()
    }
}

pub fn baca(path: &Path) -> Option<Gambar> {
    let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
    d.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = d.read_info().ok()?;
    // Gambar raksasa bisa menghabiskan RAM HP.
    let (w, h) = (r.info().width, r.info().height);
    if w == 0 || h == 0 || w > 4096 || h > 4096 {
        return None;
    }
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).ok()?;
    let n = info.color_type.samples();
    let px = buf[..info.buffer_size()]
        .chunks_exact(n)
        .map(|c| {
            let (r, g, b) = if n < 3 { (c[0], c[0], c[0]) } else { (c[0], c[1], c[2]) };
            u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
        })
        .collect();
    Some(Gambar { w: w as i32, h: h as i32, px })
}

pub fn tulis(path: &Path, g: &Gambar) -> std::io::Result<()> {
    let rgb: Vec<u8> = g.px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), g.w as u32, g.h as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.write_header()?.write_image_data(&rgb)?;
    Ok(())
}

/// Potongan tengah dengan perbandingan sisi `w:h` (seperti "slice" di mockup).
pub fn tutupi(g: &Gambar, w: i32, h: i32) -> Gambar {
    let (mut cw, mut ch) = (g.w, g.h);
    if i64::from(g.w) * i64::from(h) > i64::from(g.h) * i64::from(w) {
        cw = (i64::from(g.h) * i64::from(w) / i64::from(h.max(1))).max(1) as i32;
    } else {
        ch = (i64::from(g.w) * i64::from(h) / i64::from(w.max(1))).max(1) as i32;
    }
    potongan(g, (g.w - cw) / 2, (g.h - ch) / 2, cw, ch)
}

pub fn potongan(g: &Gambar, x: i32, y: i32, w: i32, h: i32) -> Gambar {
    let px = (y..y + h).flat_map(|r| g.px[(r * g.w + x) as usize..(r * g.w + x + w) as usize].iter().copied()).collect();
    Gambar { w, h, px }
}

/// Simpan bagian `atas..bawah` (persen) sebagai berkas baru; yang asli tidak diubah.
pub fn simpan_potong(asal: &Path, atas: f32, bawah: f32) -> Option<PathBuf> {
    let nama = asal.file_stem()?.to_string_lossy();
    let tujuan = (1..100).map(|i| asal.with_file_name(format!("{nama}-potong{i}.png"))).find(|p| !p.exists())?;
    simpan_bagian(&baca(asal)?, atas, bawah, &tujuan)
}

/// Tulis bagian `atas..bawah` (persen) dari `g` ke `tujuan`; foldernya dibuat bila belum ada.
pub fn simpan_bagian(g: &Gambar, atas: f32, bawah: f32, tujuan: &Path) -> Option<PathBuf> {
    let y = ((atas / 100.0 * g.h as f32).round() as i32).clamp(0, g.h - 1);
    let h = (((bawah - atas) / 100.0 * g.h as f32).round() as i32).clamp(1, g.h - y);
    std::fs::create_dir_all(tujuan.parent()?).ok()?;
    tulis(tujuan, &potongan(g, 0, y, g.w, h)).ok()?;
    Some(tujuan.to_path_buf())
}

const SUKA: &str = "photos.suka";

fn nama(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

pub fn suka(kv: &BTreeMap<String, String>, p: &Path) -> bool {
    kv.get(SUKA).is_some_and(|s| s.lines().any(|b| b == nama(p)))
}

pub fn ubah_suka(kv: &mut BTreeMap<String, String>, p: &Path) {
    let n = nama(p);
    let mut semua: Vec<String> = kv.get(SUKA).map_or(Vec::new(), |s| s.lines().map(String::from).collect());
    match semua.iter().position(|b| *b == n) {
        Some(i) => drop(semua.remove(i)),
        None => semua.push(n),
    }
    kv.insert(SUKA.into(), semua.join("\n"));
}

/// Pindahkan foto ke `.hapus` di sampingnya supaya bisa dikembalikan; penghapusan sebelumnya jadi tetap.
pub fn buang(p: &Path) -> Option<PathBuf> {
    let dir = p.parent()?.join(".hapus");
    bersihkan(p.parent()?);
    std::fs::create_dir_all(&dir).ok()?;
    let tujuan = dir.join(p.file_name()?);
    std::fs::rename(p, &tujuan).ok()?;
    Some(tujuan)
}

/// Hapus selamanya foto yang sudah tidak bisa diurungkan.
pub fn bersihkan(foto: &Path) {
    let _ = std::fs::remove_dir_all(foto.join(".hapus"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn potong_menyimpan_berkas_baru() {
        let dir = std::env::temp_dir().join(format!("foto-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("a.png");
        tulis(&p, &Gambar { w: 4, h: 10, px: vec![7; 40] }).unwrap();
        let baru = simpan_potong(&p, 20.0, 70.0).unwrap();
        let g = baca(&baru).unwrap();
        assert_eq!((g.w, g.h, baca(&p).unwrap().h), (4, 5, 10));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn kelompok_per_tanggal() {
        let dir = std::env::temp_dir().join(format!("foto-hari-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        tulis(&dir.join("a.png"), &Gambar { w: 1, h: 1, px: vec![0] }).unwrap();
        let mut g = Galeri::default();
        let hari_ini = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() / 86_400) as i64;
        g.muat(&dir, hari_ini, 0);
        assert_eq!(g.pada(g.hari).len(), 1);
        g.pilih(0.0);
        assert_eq!(g.hari, 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
