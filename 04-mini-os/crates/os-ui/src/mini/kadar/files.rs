//! Files: isi folder sebagai petak seluas besarnya, atau daftar; tahan untuk memilih, pindah dan salin
//! lewat "Paste here". Data dari `mini/files.rs`, pekerjaan berkas dari `apps/berkas.rs`.
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

use super::formulir::{Formulir, Jenis, Kolom};
use super::{Aksi, Jembatan};
use crate::apps::berkas::{self, Buangan};
use crate::apps::layar::{files, FilesAksi as A, FilesBaris, FilesBlok, FilesButir, FilesData};
use crate::canvas::Backbuffer;
use crate::mini::files::{ukuran, FileEntry};
use crate::mini::modal::pilihan as butir;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;

pub(super) struct L;

/// Petak lebih banyak dari ini terlalu kecil untuk disentuh; sisanya jadi satu petak "more".
pub(self) const PETAK_MAKS: usize = 15;
const LEBIH: u32 = u32::MAX;
pub(in crate::mini) const URUT: [&str; 3] = ["besar", "nama", "jenis"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(self) enum Urut {
    Besar,
    Nama,
    Jenis,
}

fn pilihan(os: &MiniOs) -> (bool, Urut) {
    let kv = |k: &str| os.prefs.kv.get(k).map(String::as_str);
    let urut = match kv("files.urut") {
        Some("nama") => Urut::Nama,
        Some("jenis") => Urut::Jenis,
        _ => Urut::Besar,
    };
    (kv("files.daftar") == Some("1"), urut)
}

fn ikon(e: &FileEntry) -> MiniIcon {
    if !e.is_dir {
        return crate::mini::apps::file_icon(&e.name);
    }
    match e.name.to_ascii_lowercase().as_str() {
        "android" => MiniIcon::Android,
        "photos" | "pictures" | "dcim" => MiniIcon::Photos,
        "videos" | "movies" => MiniIcon::Video,
        "music" => MiniIcon::Media,
        "documents" => MiniIcon::FileText,
        _ => MiniIcon::Folder,
    }
}

/// Indeks isi folder menurut urutan pilihan.
fn urutan(isi: &[FileEntry], urut: Urut) -> Vec<usize> {
    let mut v: Vec<usize> = (0..isi.len()).collect();
    let jenis = |e: &FileEntry| (!e.is_dir, e.name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()));
    v.sort_by(|&a, &b| {
        let (a, b) = (&isi[a], &isi[b]);
        let nama = a.name.to_lowercase().cmp(&b.name.to_lowercase());
        match urut {
            Urut::Besar => b.bytes.cmp(&a.bytes).then(nama),
            Urut::Nama => nama,
            Urut::Jenis => jenis(a).cmp(&jenis(b)).then(b.bytes.cmp(&a.bytes)).then(nama),
        }
    });
    v
}

fn blok(isi: &[FileEntry], dipilih: &[String], lebar: f32, tinggi: f32) -> Vec<FilesBlok> {
    let urut = urutan(isi, Urut::Besar);
    let tampak = if urut.len() > PETAK_MAKS + 1 { PETAK_MAKS } else { urut.len() };
    let maks = isi.iter().map(|e| e.bytes).max().unwrap_or(1).max(1) as f32;
    let mut butir: Vec<(u32, MiniIcon, String, u64)> =
        urut[..tampak].iter().map(|&i| (i as u32, ikon(&isi[i]), isi[i].name.clone(), isi[i].bytes)).collect();
    if tampak < urut.len() {
        let sisa: u64 = urut[tampak..].iter().map(|&i| isi[i].bytes).sum();
        butir.push((LEBIH, MiniIcon::List, format!("{} more", urut.len() - tampak), sisa));
    }
    let nilai: Vec<f32> = butir.iter().map(|b| b.3 as f32).collect();
    let letak = mini_view::petak(&nilai, lebar, tinggi, 0.045);
    butir
        .into_iter()
        .zip(letak)
        .map(|((i, ikon, nama, b), [x, y, w, h])| {
            let (pw, ph) = (w * lebar, h * tinggi);
            let besar = pw > 84.0 && ph > 62.0;
            let kadar = 13.0 + (b as f32 / maks).min(1.0) * 72.0;
            let on = i != LEBIH && dipilih.contains(&nama);
            FilesBlok {
                i: i as f32, x, y, w: (pw - 4.0) / lebar, h: ph - 4.0, kadar, pekat: kadar > 70.0 && !on, on, biasa: !on,
                ikon: if on { MiniIcon::Check } else { ikon }, nama, besar_teks: ukuran(b),
                besar, kecil: !besar, dua: ph > 56.0 && besar, dua_tipis: ph > 56.0 && !besar, satu: ph <= 56.0 && pw > 60.0,
            }
        })
        .collect()
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(self) enum Hal {
    #[default]
    Folder,
    Besar,
    Sampah,
}

/// Yang menunggu ditempel.
pub(self) struct Klip {
    salin: bool,
    dari: PathBuf,
    nama: Vec<String>,
}

type Selesai = Box<dyn FnOnce(&mut MiniOs) + Send>;

#[derive(Default)]
pub(self) struct Keadaan {
    hal: Hal,
    pilih: Vec<String>,
    klip: Option<Klip>,
    besar: Vec<(PathBuf, u64)>,
    mencari: bool,
    sampah: Vec<Buangan>,
    sampah_dibaca: bool,
    kerja: Vec<(&'static str, mpsc::Receiver<Selesai>)>,
    #[cfg(test)]
    contoh: bool,
}

/// "a.txt", atau "3 items".
fn sebut(nama: &[String]) -> String {
    if let [satu] = nama { satu.clone() } else { format!("{} items", nama.len()) }
}

/// "Storage / Documents / Kuliah".
fn jejak_teks(p: &Path) -> String {
    let bagian = p.components().filter_map(|c| if let std::path::Component::Normal(n) = c { Some(n.to_string_lossy().into_owned()) } else { None });
    std::iter::once("Storage".to_string()).chain(bagian).collect::<Vec<_>>().join(" / ")
}

fn satu_kolom(isi: String) -> Vec<Kolom> {
    vec![Kolom { label: "Name", isi, jenis: Jenis::Teks }]
}


#[path = "files/aksi.rs"]
mod aksi;
#[cfg(test)]
#[path = "files/uji.rs"]
mod uji;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Files) && os.berkas_dibuka().is_none()
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        os.files.hitung_folder();
        os.muat_sampah();
        let akar = os.files.current_dir.parent().is_none();
        if akar && os.storage_info.is_empty() {
            os.storage_info = crate::mini::settings::read_storage();
        }
        let (daftar, urut) = pilihan(os);
        let (lebar, tinggi) = (os.width as f32 / SKALA - 20.0, os.height as f32 / SKALA - 246.0);
        let simpanan_kosong = Keadaan::default();
        let k = os.kadar_simpanan_baca::<Keadaan>().unwrap_or(&simpanan_kosong);
        let f = &os.files;
        let jumlah: u64 = f.entries.iter().map(|e| e.bytes).sum();
        let jejak: Vec<String> = f.current_dir.components().filter_map(|c| match c {
            std::path::Component::Normal(n) => Some(n.to_string_lossy().into_owned()),
            _ => None,
        }).collect();
        // tiga folder terakhir; akarnya bernama Storage
        let nama = |mundur: usize| match jejak.len().checked_sub(mundur) {
            Some(0) => "Storage".to_string(),
            Some(n) => jejak[n - 1].clone(),
            None => String::new(),
        };
        let folder = k.hal == Hal::Folder;
        let memilih = folder && !k.pilih.is_empty();
        let menempel = folder && !memilih && k.klip.is_some();
        let (judul, mut sub) = match (k.hal, &k.klip) {
            (Hal::Besar, _) => ("Large files".into(), "Tap one to open its folder or delete it".into()),
            (Hal::Sampah, _) if k.sampah.is_empty() => ("Trash".into(), "Deleted files wait here".into()),
            (Hal::Sampah, _) => ("Trash".into(), format!("{}, tap an item to restore it", ukuran(k.sampah.iter().map(|b| b.besar).sum()))),
            _ if memilih => {
                let b = f.entries.iter().filter(|e| k.pilih.contains(&e.name)).map(|e| e.bytes).sum();
                (format!("{} selected", k.pilih.len()), format!("{}, tap to add more", ukuran(b)))
            }
            (_, Some(c)) => (format!("{} {}", if c.salin { "Copy" } else { "Move" }, sebut(&c.nama)), "Open the folder you want, then paste".into()),
            _ if akar => {
                let pakai = os.storage_info.first().map(|s| s.1.clone());
                (nama(0), pakai.unwrap_or_else(|| ukuran(jumlah) + " used"))
            }
            _ => (nama(0), format!("{} in {} items", ukuran(jumlah), f.entries.len())),
        };
        if let Some((sebut, _)) = k.kerja.last() {
            sub = format!("{sebut}…");
        }
        let isi = !f.entries.is_empty() && folder;
        let maks = f.entries.iter().map(|e| e.bytes).max().unwrap_or(1).max(1) as f32;
        let butir_lis: Vec<FilesButir> = match k.hal {
            Hal::Folder => Vec::new(),
            Hal::Besar => {
                let maks = k.besar.first().map_or(1, |b| b.1.max(1)) as f32;
                let b = |(i, (p, b)): (usize, &(PathBuf, u64))| FilesButir {
                    i: i as f32, isi: *b as f32 / maks, ikon: crate::mini::apps::file_icon(&berkas::nama(p)), nama: berkas::nama(p),
                    tempat: tanpa_storage(p.parent().unwrap_or(p)), besar_teks: ukuran(*b),
                };
                k.besar.iter().enumerate().map(b).collect()
            }
            Hal::Sampah => {
                let b = |(i, b): (usize, &Buangan)| {
                    let n = berkas::nama(&b.asal);
                    FilesButir {
                        i: i as f32, isi: 1.0, ikon: if b.folder { MiniIcon::Folder } else { crate::mini::apps::file_icon(&n) }, nama: n,
                        tempat: format!("from {}", tanpa_storage(b.asal.parent().unwrap_or(&b.asal))), besar_teks: ukuran(b.besar),
                    }
                };
                k.sampah.iter().enumerate().map(b).collect()
            }
        };
        let (kosong_ikon, kosong_judul, kosong_ket) = match k.hal {
            Hal::Sampah => (MiniIcon::Trash, "Trash is empty", "Files you delete can be restored from here."),
            Hal::Besar => (MiniIcon::File, "No files here", "The biggest files on this phone show up here."),
            _ if menempel => (MiniIcon::Folder, "Empty folder", "Tap Paste here to put your files in it."),
            _ => (MiniIcon::Folder, "Empty folder", "Make a folder, or move files here."),
        };
        let data = FilesData {
            judul,
            sub,
            petak: isi && !daftar,
            petak_on: !daftar,
            petak_off: daftar,
            daftar: isi && daftar,
            lis: !butir_lis.is_empty(),
            kosong: if folder { f.entries.is_empty() } else { butir_lis.is_empty() && !k.mencari },
            butir: butir_lis,
            kosong_ikon,
            kosong_judul: kosong_judul.into(),
            kosong_ket: kosong_ket.into(),
            ada_bk: !folder || !akar,
            blok: if isi && !daftar { blok(&f.entries, &k.pilih, lebar, tinggi) } else { Vec::new() },
            baris: if isi && daftar {
                urutan(&f.entries, urut)
                    .into_iter()
                    .map(|i| {
                        let e = &f.entries[i];
                        let on = k.pilih.contains(&e.name);
                        FilesBaris { i: i as f32, on, biasa: !on, ikon: ikon(e), nama: e.name.clone(), besar_teks: ukuran(e.bytes), isi: if on { 1.0 } else { e.bytes as f32 / maks } }
                    })
                    .collect()
            } else {
                Vec::new()
            },
            akar: folder && akar,
            sampah: if k.sampah.is_empty() { "Trash".into() } else { format!("Trash, {}", k.sampah.len()) },
            jalur: folder && !akar,
            j1: jejak.len() >= 2,
            n1: nama(2),
            n2: nama(1),
            n3: nama(0),
            dek_biasa: folder && !memilih && !menempel,
            dek_pilih: memilih,
            dek_tempel: menempel,
            tempel_ikon: if k.klip.as_ref().is_some_and(|c| c.salin) { MiniIcon::Copy } else { MiniIcon::Move },
            dek_sampah: k.hal == Hal::Sampah && !k.sampah.is_empty(),
        };
        os.pasang(bb, files(&data), (0.0, 1.0), Aksi::Files);
        os.render_pull(bb, 280);
    }

    fn tahan(&self, os: &mut MiniOs) -> bool {
        let selesai = os.selesaikan_berkas();
        let hitung = os.files.perbarui();
        let mut pilih = false;
        // selagi memindahkan, tahan tidak memilih
        if os.kadar_simpanan_baca::<Keadaan>().is_none_or(|k| k.klip.is_none()) {
            if let Some(Aksi::Files(A::Buka(i))) = os.ditahan(|a| matches!(a, Aksi::Files(A::Buka(i)) if i != LEBIH)) {
                if let Some(n) = os.files.entries.get(i as usize).map(|e| e.name.clone()) {
                    let k = os.simpanan::<Keadaan>();
                    if !k.pilih.contains(&n) {
                        k.pilih.push(n);
                    }
                }
                pilih = true;
            }
        }
        selesai || hitung || pilih
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Files(a) = aksi else { return };
        match a {
            A::Buka(LEBIH) => {
                os.prefs.kv.insert("files.daftar".into(), "1".into());
            }
            A::Buka(i) => os.masuk_folder(i as usize),
            A::Butir(i) => match os.simpanan::<Keadaan>().hal {
                Hal::Sampah => os.lembar_sampah(i as usize),
                _ => os.lembar_besar(i as usize),
            },
            A::Naik(n) => os.naik_folder(n),
            A::Kembali => {
                self.kembali(os);
            }
            A::Hal(n) => os.halaman_berkas(if n == 2 { Hal::Sampah } else { Hal::Besar }),
            A::Tempat => os.dispatch(MiniAction::PlacesDrawer),
            A::Cari => os.open_search(),
            A::Tampil => {
                let daftar = pilihan(os).0;
                os.kadar_gulir = 0.0;
                os.prefs.kv.insert("files.daftar".into(), if daftar { "0" } else { "1" }.into());
            }
            A::Urut => {
                let kini = pilihan(os).1 as usize;
                let baris = [(MiniIcon::File, "Size"), (MiniIcon::Edit, "Name"), (MiniIcon::Folder, "Type")];
                let items = baris.into_iter().enumerate().map(|(i, (ikon, nama))| butir(if i == kini { MiniIcon::Check } else { ikon }, nama, MiniAction::FilesSort(i as u8))).collect();
                os.tanya("Sort by", "", items);
            }
            A::Baru => os.folder_baru(),
            A::Lepas => os.simpanan::<Keadaan>().pilih.clear(),
            A::Pindah | A::Salin => {
                let salin = a == A::Salin;
                if !salin && os.terpilih().iter().any(|p| os.berkas_dijaga(p)) {
                    return;
                }
                let dari = os.files.current_dir.clone();
                let k = os.simpanan::<Keadaan>();
                k.klip = Some(Klip { salin, dari, nama: std::mem::take(&mut k.pilih) });
            }
            A::Bagi => {
                let p = os.terpilih();
                if p.iter().any(|p| p.is_dir()) {
                    return os.show_toast("Compress folders to share them");
                }
                let teks = p.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\n");
                os.bagikan(if p.len() > 1 { "Share files" } else { "Share file" }, teks);
            }
            A::Buang => {
                let p = os.terpilih();
                os.buang_berkas(p);
            }
            A::Lagi => os.lagi_berkas(),
            A::Batal => os.simpanan::<Keadaan>().klip = None,
            A::Tempel => os.tempel_berkas(),
            A::Kosongkan => os.tanya_tahan("Empty Trash?", "These files cannot be restored after this.", Vec::new(), "Empty Trash", MiniAction::Fungsi(|os, _| {
                let id = os.simpanan::<Keadaan>().sampah.iter().map(|b| b.id).collect();
                os.hapus_sampah(id);
            }, 0)),
        }
    }

    fn di_dalam(&self, os: &MiniOs) -> bool {
        os.files.current_dir.parent().is_some() || os.kadar_simpanan_baca::<Keadaan>().is_some_and(|k| k.hal != Hal::Folder || !k.pilih.is_empty() || k.klip.is_some())
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        os.kadar_gulir = 0.0;
        let k = os.simpanan::<Keadaan>();
        if k.hal != Hal::Folder {
            k.hal = Hal::Folder;
            return true;
        }
        if !k.pilih.is_empty() {
            k.pilih.clear();
            return true;
        }
        os.files.go_up() || os.simpanan::<Keadaan>().klip.take().is_some()
    }

    fn tutup(&self, os: &mut MiniOs) {
        let k = os.simpanan::<Keadaan>();
        k.hal = Hal::Folder;
        k.pilih.clear();
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.active_app = Some(MiniAppId::Files);
        os.files.current_dir = if keadaan == "folder" { "/Documents".into() } else { "/".into() };
        os.storage_info = vec![(String::new(), "3.2 GB used, 6.1 GB free".into(), 0)];
        let isi = |v: &[(&str, bool, u64)]| v.iter().map(|&(n, is_dir, mb)| FileEntry { name: n.into(), is_dir, bytes: mb * 1_000_000 }).collect();
        os.files.entries = if keadaan == "folder" {
            isi(&[("Skripsi.pdf", false, 38), ("Dokumen.zip", false, 84), ("Nota belanja.txt", false, 1), ("KTP.jpg", false, 3)])
        } else {
            isi(&[("Android", true, 1980), ("Photos", true, 430), ("Videos", true, 590), ("Music", true, 102), ("Documents", true, 126)])
        };
        let k = os.simpanan::<Keadaan>();
        *k = Keadaan { contoh: true, ..Default::default() };
        let contoh = [("Videos/Liburan Sabang.mp4", 340), ("Videos/Ulang tahun Ibu.mp4", 250), ("Android/brave.apk", 184), ("Documents/Dokumen.zip", 84), ("Documents/Skripsi.pdf", 38)];
        match keadaan {
            "pilih" => k.pilih = vec!["Videos".into(), "Music".into()],
            "tempel" => k.klip = Some(Klip { salin: false, dari: "/Documents".into(), nama: vec!["Skripsi.pdf".into()] }),
            "besar" => {
                k.hal = Hal::Besar;
                k.besar = contoh.map(|(n, mb)| (Path::new("/").join(n), mb * 1_000_000)).into();
            }
            "sampah" => {
                k.hal = Hal::Sampah;
                k.sampah = contoh[..3].iter().map(|&(n, mb)| Buangan { id: mb, asal: Path::new("/").join(n), besar: mb * 1_000_000, folder: false }).collect();
            }
            "sampahkosong" => k.hal = Hal::Sampah,
            _ => {}
        }
    }
}

/// Jejak folder tanpa "Storage", kecuali di akar.
fn tanpa_storage(p: &Path) -> String {
    let t = jejak_teks(p);
    t.strip_prefix("Storage / ").map_or(t.clone(), String::from)
}

