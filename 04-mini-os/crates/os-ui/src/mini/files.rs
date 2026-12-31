//! Isi folder untuk app Files. Besar folder dihitung di thread sendiri dan muncul bertahap.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

/// Folder berisi lebih dari ini tidak ditampilkan seluruhnya.
const BATAS: usize = 2000;

#[derive(Clone)]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
    pub bytes: u64,
}

#[derive(Default)]
struct Hitung {
    besar: Mutex<HashMap<PathBuf, u64>>,
    /// Naik tiap kali satu folder selesai dihitung.
    revisi: AtomicU32,
}

pub struct FilesState {
    pub current_dir: PathBuf,
    pub entries: Vec<FileEntry>,
    hitung: Arc<Hitung>,
    /// Dinyalakan untuk menghentikan hitungan folder yang sudah ditinggalkan.
    batal: Arc<AtomicBool>,
    dilihat: u32,
}

impl Default for FilesState {
    fn default() -> Self {
        let dir = if PathBuf::from("/").exists() && cfg!(target_os = "linux") {
            PathBuf::from("/")
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        };
        let mut s = Self {
            current_dir: dir,
            entries: Vec::new(),
            hitung: Default::default(),
            batal: Default::default(),
            dilihat: 0,
        };
        s.refresh();
        s
    }
}

/// "640 MB", "1.2 GB": satuan 1000 seperti kemasan penyimpanan dan mockup.
pub fn ukuran(b: u64) -> String {
    let f = b as f64;
    match b {
        0..=999 => format!("{b} B"),
        1_000..=999_999 => format!("{:.0} KB", f / 1e3),
        1_000_000..=999_999_999 => format!("{:.0} MB", f / 1e6),
        _ => format!("{:.1} GB", f / 1e9),
    }
}

#[cfg(unix)]
fn perangkat(m: &fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::dev(m)
}
#[cfg(not(unix))]
fn perangkat(_: &fs::Metadata) -> u64 {
    0
}

/// Jumlah besar isi `dir`. Tautan tidak diikuti dan perangkat lain (/proc, /sys) dilewati.
fn besar_folder(dir: &Path, batal: &AtomicBool) -> u64 {
    let Ok(akar) = fs::symlink_metadata(dir) else { return 0 };
    let (mut jumlah, mut antre) = (0, vec![dir.to_path_buf()]);
    while let Some(d) = antre.pop() {
        if batal.load(Ordering::Relaxed) {
            break;
        }
        for item in fs::read_dir(&d).into_iter().flatten().flatten() {
            let Ok(m) = item.metadata() else { continue };
            if perangkat(&m) != perangkat(&akar) {
                continue;
            }
            if m.is_dir() {
                antre.push(item.path());
            } else if m.is_file() {
                jumlah += m.len();
            }
        }
    }
    jumlah
}

impl FilesState {
    pub fn refresh(&mut self) {
        self.baca();
        // isi dan induk folder ini mungkin berubah: dihitung ulang
        self.hitung.besar.lock().unwrap().retain(|p, _| p.parent() != Some(&self.current_dir) && !self.current_dir.starts_with(p));
    }

    fn baca(&mut self) {
        self.batal.store(true, Ordering::Relaxed);
        let besar = self.hitung.besar.lock().unwrap();
        let mut entries: Vec<FileEntry> = Vec::new();
        for item in fs::read_dir(&self.current_dir).into_iter().flatten().flatten().take(BATAS) {
            let name = item.file_name().to_string_lossy().into_owned();
            // tautan ke folder (mis. /bin di Alpine) tetap bisa dibuka
            let meta = fs::metadata(item.path()).ok();
            let is_dir = meta.as_ref().is_some_and(|m| m.is_dir());
            let bytes = if is_dir { besar.get(&item.path()).copied().unwrap_or(0) } else { meta.map_or(0, |m| m.len()) };
            entries.push(FileEntry { name, is_dir, bytes });
        }
        drop(besar);
        entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
        self.entries = entries;
    }

    /// Mulai menghitung besar folder yang tampil, bila belum.
    pub fn hitung_folder(&mut self) {
        let sudah = self.hitung.besar.lock().unwrap();
        let antre: Vec<PathBuf> =
            self.entries.iter().filter(|e| e.is_dir).map(|e| self.current_dir.join(&e.name)).filter(|p| !sudah.contains_key(p)).collect();
        drop(sudah);
        if antre.is_empty() || Arc::strong_count(&self.batal) > 1 && !self.batal.load(Ordering::Relaxed) {
            return;
        }
        self.batal = Default::default();
        let (hitung, batal) = (self.hitung.clone(), self.batal.clone());
        std::thread::spawn(move || {
            for p in antre {
                let b = besar_folder(&p, &batal);
                if batal.load(Ordering::Relaxed) {
                    return;
                }
                hitung.besar.lock().unwrap().insert(p, b);
                hitung.revisi.fetch_add(1, Ordering::Relaxed);
            }
        });
    }

    /// Ambil hasil hitungan baru; `true` bila ada yang berubah.
    pub fn perbarui(&mut self) -> bool {
        let revisi = self.hitung.revisi.load(Ordering::Relaxed);
        if revisi == self.dilihat {
            return false;
        }
        self.dilihat = revisi;
        let besar = self.hitung.besar.lock().unwrap();
        for e in self.entries.iter_mut().filter(|e| e.is_dir) {
            if let Some(&b) = besar.get(&self.current_dir.join(&e.name)) {
                e.bytes = b;
            }
        }
        true
    }

    pub fn go_up(&mut self) -> bool {
        if let Some(parent) = self.current_dir.parent() {
            let p = parent.to_path_buf();
            if p != self.current_dir { self.current_dir = p; self.baca(); return true; }
        }
        false
    }

    /// Masuk ke folder `idx`. Berkas dibuka lewat `os.buka_berkas`.
    pub fn open_idx(&mut self, idx: usize) {
        if let Some(e) = self.entries.get(idx).filter(|e| e.is_dir) {
            self.current_dir.push(&e.name);
            self.baca();
        }
    }

    pub fn pergi(&mut self, dir: PathBuf) {
        self.current_dir = dir;
        self.refresh();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn besar_folder_dihitung_bertahap() {
        let akar = std::env::temp_dir().join(format!("mini-os-files-{}", std::process::id()));
        fs::create_dir_all(akar.join("a/b")).unwrap();
        fs::write(akar.join("a/satu"), [1; 300]).unwrap();
        fs::write(akar.join("a/b/dua"), [1; 200]).unwrap();
        let mut f = FilesState { current_dir: akar.clone(), ..Default::default() };
        f.refresh();
        f.hitung_folder();
        for _ in 0..200 {
            if f.perbarui() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!((f.entries[0].name.as_str(), f.entries[0].bytes), ("a", 500));
        f.open_idx(0);
        assert_eq!(f.entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["b", "satu"]);
        fs::remove_dir_all(akar).unwrap();
    }

    #[test]
    fn satuan_ukuran() {
        assert_eq!([ukuran(12), ukuran(64_000_000), ukuran(1_980_000_000)], ["12 B", "64 MB", "2.0 GB"]);
    }
}
