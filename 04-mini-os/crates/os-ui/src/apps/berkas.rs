//! Pekerjaan berkas untuk Files: sampah, salin, pindah, zip, dan pencarian berkas besar.
//! Tidak menggambar dan tidak menyentuh UI; yang lama dijalankan pemanggil di thread sendiri.
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

/// Folder milik sistem di HP: isinya hanya boleh dilihat.
const SISTEM: [&str; 13] = ["bin", "boot", "dev", "etc", "init", "lib", "proc", "root", "run", "sbin", "sys", "usr", "var"];

/// `true` bila `p` tidak boleh diubah: milik sistem, atau folder data Mini OS (`data`) beserta sampahnya.
pub fn dijaga(p: &Path, data: &Path) -> bool {
    if p.starts_with(data) && p != data {
        return p.starts_with(data.join("trash")) || p.parent() == Some(data) && p.extension().is_some_and(|x| x == "conf");
    }
    let bagian: Vec<_> = p.components().filter_map(|c| if let Component::Normal(n) = c { Some(n) } else { None }).collect();
    bagian.len() < 2 || data.starts_with(p) || cfg!(target_os = "linux") && SISTEM.iter().any(|s| bagian[0] == *s)
}

pub fn nama(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// `n`, atau "n (2)", "n (3)", ... yang belum ada di `dir`.
pub fn nama_bebas(dir: &Path, n: &str) -> String {
    let ada = |n: &str| dir.join(n).symlink_metadata().is_ok();
    if !ada(n) {
        return n.into();
    }
    let (pokok, akhir) = n.rfind('.').filter(|i| *i > 0).map_or((n, ""), |i| n.split_at(i));
    (2..).map(|k| format!("{pokok} ({k}){akhir}")).find(|n| !ada(n)).unwrap_or_default()
}

/// Nama yang boleh diketik pengguna.
pub fn nama_sah(n: &str) -> bool {
    !n.is_empty() && n != "." && n != ".." && !n.contains(['/', '\\', '\0'])
}

/// (byte, banyak berkas) seluruh isi `p`; tautan tidak diikuti.
pub fn hitung(p: &Path) -> (u64, u64) {
    let Ok(m) = p.symlink_metadata() else { return (0, 0) };
    if !m.is_dir() {
        return (m.len(), 1);
    }
    let isi = fs::read_dir(p).into_iter().flatten().flatten();
    isi.map(|e| hitung(&e.path())).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}

fn buang_total(p: &Path) -> io::Result<()> {
    if p.symlink_metadata()?.is_dir() { fs::remove_dir_all(p) } else { fs::remove_file(p) }
}

pub fn salin(dari: &Path, ke: &Path) -> io::Result<()> {
    let m = dari.symlink_metadata()?;
    if m.is_dir() {
        fs::create_dir(ke)?;
        for e in fs::read_dir(dari)? {
            let e = e?;
            salin(&e.path(), &ke.join(e.file_name()))?;
        }
        return Ok(());
    }
    #[cfg(unix)]
    if m.file_type().is_symlink() {
        return std::os::unix::fs::symlink(fs::read_link(dari)?, ke);
    }
    if !m.is_file() {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "not a file"));
    }
    fs::copy(dari, ke).map(|_| ())
}

/// Pindah; antar penyimpanan disalin utuh dulu, baru aslinya dihapus.
pub fn pindah(dari: &Path, ke: &Path) -> io::Result<()> {
    if ke.symlink_metadata().is_ok() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    if fs::rename(dari, ke).is_ok() {
        return Ok(());
    }
    if let Err(e) = salin(dari, ke) {
        let _ = buang_total(ke);
        return Err(e);
    }
    buang_total(dari)
}

/// Berkas terbesar di bawah `akar`, dari yang paling besar. Perangkat lain (/proc, /sys) dilewati.
pub fn terbesar(akar: &Path, banyak: usize, lewati: &Path) -> Vec<(PathBuf, u64)> {
    #[cfg(unix)]
    let dev = |m: &fs::Metadata| std::os::unix::fs::MetadataExt::dev(m);
    #[cfg(not(unix))]
    let dev = |_: &fs::Metadata| 0u64;
    let Ok(asal) = akar.symlink_metadata() else { return Vec::new() };
    let (mut hasil, mut antre): (Vec<(PathBuf, u64)>, _) = (Vec::new(), vec![akar.to_path_buf()]);
    while let Some(d) = antre.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let Ok(m) = e.metadata() else { continue };
            let p = e.path();
            if dev(&m) != dev(&asal) || p == lewati {
                continue;
            }
            if m.is_dir() {
                antre.push(p);
            } else if m.is_file() && (hasil.len() < banyak || hasil.last().is_some_and(|h| h.1 < m.len())) {
                let i = hasil.partition_point(|h| h.1 >= m.len());
                hasil.insert(i, (p, m.len()));
                hasil.truncate(banyak);
            }
        }
    }
    hasil
}

// ---- Sampah ---------------------------------------------------------------------------

/// Berkas yang dihapus: isinya di `<dir>/<id>`, asalnya di `<dir>/<id>.asal`.
#[derive(Clone, Debug, PartialEq)]
pub struct Buangan {
    pub id: u64,
    pub asal: PathBuf,
    pub besar: u64,
    pub folder: bool,
}

/// Yang terakhir dibuang paling atas.
pub fn sampah(dir: &Path) -> Vec<Buangan> {
    let mut v: Vec<Buangan> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let id: u64 = e.file_name().to_str()?.parse().ok()?;
            let asal = PathBuf::from(fs::read_to_string(dir.join(format!("{id}.asal"))).ok()?);
            Some(Buangan { id, asal, besar: hitung(&e.path()).0, folder: e.path().is_dir() })
        })
        .collect();
    v.sort_by_key(|b| std::cmp::Reverse(b.id));
    v
}

/// Pindahkan ke sampah. Hasil: id, untuk `pulihkan`.
pub fn buang(dir: &Path, p: &Path) -> io::Result<u64> {
    fs::create_dir_all(dir)?;
    let asal = p.to_str().ok_or(io::ErrorKind::InvalidInput)?;
    let ada = fs::read_dir(dir)?.flatten().filter_map(|e| e.path().file_stem()?.to_str()?.parse::<u64>().ok()).max().unwrap_or(0);
    let kini = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_millis() as u64);
    let id = kini.max(ada + 1);
    // catatan asalnya ditulis lebih dulu, supaya tidak pernah ada isi tanpa asal
    fs::write(dir.join(format!("{id}.asal")), asal)?;
    pindah(p, &dir.join(id.to_string())).inspect_err(|_| {
        let _ = fs::remove_file(dir.join(format!("{id}.asal")));
    })?;
    Ok(id)
}

/// Kembalikan ke tempat asalnya, dengan nama lain bila sudah terisi.
pub fn pulihkan(dir: &Path, id: u64) -> io::Result<PathBuf> {
    let catatan = dir.join(format!("{id}.asal"));
    let asal = PathBuf::from(fs::read_to_string(&catatan)?);
    let induk = asal.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(induk)?;
    let ke = induk.join(nama_bebas(induk, &nama(&asal)));
    pindah(&dir.join(id.to_string()), &ke)?;
    let _ = fs::remove_file(catatan);
    Ok(ke)
}

pub fn hapus(dir: &Path, id: u64) -> io::Result<()> {
    buang_total(&dir.join(id.to_string()))?;
    fs::remove_file(dir.join(format!("{id}.asal")))
}

// ---- Zip ------------------------------------------------------------------------------

/// Isi zip: (nama, byte), folder tidak dihitung.
pub fn isi_zip(p: &Path) -> io::Result<Vec<(String, u64)>> {
    let mut z = zip::ZipArchive::new(fs::File::open(p)?)?;
    let mut v = Vec::new();
    for i in 0..z.len() {
        let f = z.by_index_raw(i)?;
        if !f.is_dir() {
            v.push((f.name().to_string(), f.size()));
        }
    }
    Ok(v)
}

/// Keluarkan isinya ke folder baru `ke`; nama yang menunjuk ke luar folder itu dilewati.
pub fn keluarkan(p: &Path, ke: &Path) -> io::Result<()> {
    let mut z = zip::ZipArchive::new(fs::File::open(p)?)?;
    fs::create_dir(ke)?;
    let mut kerja = || -> io::Result<()> {
        for i in 0..z.len() {
            let mut f = z.by_index(i)?;
            let Some(n) = f.enclosed_name() else { continue };
            let tuju = ke.join(n);
            if f.is_dir() {
                fs::create_dir_all(tuju)?;
                continue;
            }
            if let Some(d) = tuju.parent() {
                fs::create_dir_all(d)?;
            }
            // tidak pernah menimpa: dua isi bernama sama berarti zip-nya rusak
            io::copy(&mut f, &mut fs::File::create_new(tuju)?)?;
        }
        Ok(())
    };
    kerja().inspect_err(|_| {
        let _ = fs::remove_dir_all(ke);
    })
}

pub fn kemas(isi: &[PathBuf], ke: &Path) -> io::Result<()> {
    fn masuk(z: &mut zip::ZipWriter<fs::File>, p: &Path, n: String) -> io::Result<()> {
        let m = p.symlink_metadata()?;
        let opsi = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).large_file(m.len() >= u64::from(u32::MAX));
        if m.is_dir() {
            z.add_directory(format!("{n}/"), opsi)?;
            for e in fs::read_dir(p)? {
                let e = e?;
                masuk(z, &e.path(), format!("{n}/{}", e.file_name().to_string_lossy()))?;
            }
        } else if m.is_file() {
            z.start_file(n, opsi)?;
            io::copy(&mut fs::File::open(p)?, z)?;
        }
        Ok(())
    }
    let mut z = zip::ZipWriter::new(fs::File::create_new(ke)?);
    let mut kerja = || -> io::Result<()> {
        for p in isi {
            masuk(&mut z, p, nama(p))?;
        }
        Ok(())
    };
    let hasil = kerja();
    hasil.and_then(|_| z.finish()?.flush()).inspect_err(|_| {
        let _ = fs::remove_file(ke);
    })
}

// ---- Penampil -------------------------------------------------------------------------

/// Baris awal berkas teks; `None` bila bukan teks.
pub fn teks(p: &Path) -> io::Result<Option<Vec<String>>> {
    const BYTE: u64 = 32 * 1024;
    const BARIS: usize = 150;
    let mut b = Vec::new();
    fs::File::open(p)?.take(BYTE).read_to_end(&mut b)?;
    if b.contains(&0) {
        return Ok(None);
    }
    let s = String::from_utf8_lossy(&b);
    let mut v: Vec<String> = s.lines().take(BARIS).map(|l| l.chars().take(400).collect::<String>().replace('\t', "    ")).collect();
    if b.len() as u64 == BYTE || s.lines().count() > BARIS {
        v.push("The rest of this file is not shown.".into());
    }
    Ok(Some(v))
}

/// Banyak halaman PDF, dihitung dari objek /Page yang tidak dikompres; paling sedikit 1.
pub fn halaman_pdf(p: &Path) -> io::Result<u32> {
    let mut b = Vec::new();
    fs::File::open(p)?.take(64 << 20).read_to_end(&mut b)?;
    let mut n = 0;
    for i in b.windows(5).enumerate().filter(|(_, w)| w == b"/Type").map(|(i, _)| i + 5) {
        let sisa = b[i..].trim_ascii_start();
        if sisa.starts_with(b"/Page") && !sisa.get(5).is_some_and(u8::is_ascii_alphabetic) {
            n += 1;
        }
    }
    Ok(n.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tempat(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mini-os-berkas-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("a/b")).unwrap();
        fs::write(d.join("a/satu.txt"), "halo\n").unwrap();
        fs::write(d.join("a/b/dua.txt"), [b'x'; 5000]).unwrap();
        d
    }

    #[test]
    fn sampah_kembali_ke_asalnya() {
        let d = tempat("sampah");
        let s = d.join("trash");
        let id = buang(&s, &d.join("a")).unwrap();
        let id2 = { fs::write(d.join("c"), "1").unwrap(); buang(&s, &d.join("c")).unwrap() };
        assert!(id2 > id && !d.join("a").exists());
        let isi = sampah(&s);
        assert_eq!((isi[0].id, isi[1].besar, isi[1].folder, &isi[1].asal), (id2, 5005, true, &d.join("a")));
        fs::write(d.join("a"), "sudah terisi").unwrap();
        assert_eq!(pulihkan(&s, id).unwrap(), d.join("a (2)"));
        assert_eq!(hitung(&d.join("a (2)")), (5005, 2));
        hapus(&s, id2).unwrap();
        assert!(sampah(&s).is_empty() && fs::read_dir(&s).unwrap().count() == 0);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn zip_bolak_balik_dan_terbesar() {
        let d = tempat("zip");
        kemas(&[d.join("a")], &d.join("a.zip")).unwrap();
        assert!(kemas(&[d.join("a")], &d.join("a.zip")).is_err(), "tidak menimpa");
        assert_eq!(isi_zip(&d.join("a.zip")).unwrap().iter().map(|x| x.1).sum::<u64>(), 5005);
        keluarkan(&d.join("a.zip"), &d.join("keluar")).unwrap();
        assert_eq!(fs::read(d.join("keluar/a/satu.txt")).unwrap(), b"halo\n");
        assert_eq!(terbesar(&d, 1, &d.join("keluar")), [(d.join("a/b/dua.txt"), 5000)]);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn nama_dan_penjagaan() {
        let d = tempat("nama");
        assert_eq!(nama_bebas(&d.join("a"), "satu.txt"), "satu (2).txt");
        assert_eq!(nama_bebas(&d, "a"), "a (2)");
        assert!(nama_sah("Foto baru") && !nama_sah("..") && !nama_sah("a/b"));
        let data = d.join("os");
        assert!(dijaga(Path::new("/"), &data) && dijaga(Path::new("/bin"), &data) && dijaga(&data, &data) && dijaga(&d, &data));
        assert!(!dijaga(&data.join("photos/1.png"), &data) && dijaga(&data.join("trash/5"), &data) && dijaga(&data.join("os.conf"), &data));
        fs::write(d.join("x.pdf"), "<< /Type /Pages >> << /Type /Page >> <</Type/Page/Parent 1>>").unwrap();
        assert_eq!(halaman_pdf(&d.join("x.pdf")).unwrap(), 2);
        assert_eq!(teks(&d.join("a/satu.txt")).unwrap().unwrap(), ["halo"]);
        fs::remove_dir_all(d).unwrap();
    }
}
