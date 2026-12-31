//! Penampil berkas: satu kerangka, isinya mengikuti jenis berkas. Dibuka dari Files lewat `os.buka_berkas`.
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use super::{Aksi, Jembatan};
use crate::apps::berkas;
use crate::apps::layar::{penampil, PenampilAksi as A, PenampilBaris, PenampilData, PenampilGaris, PenampilIsizip};
use crate::apps::photos::{tutupi, Galeri, Gambar};
use crate::canvas::Backbuffer;
use crate::mini::anim::{blit_pixels, Rect};
use crate::mini::files::ukuran;
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon as I;
use mini_view::SKALA;

pub(super) struct L;

/// Isi berkas yang dimuat di thread sendiri.
enum Isi {
    Memuat,
    Pdf(u32),
    Teks(Vec<String>),
    /// `None` = jenis gambar yang belum bisa dibaca.
    Gambar(Option<Gambar>),
    Media,
    Zip(Vec<(String, u64)>),
    Lain,
    Gagal,
}

#[derive(Default)]
pub(in crate::mini) struct Penampil {
    berkas: Option<Berkas>,
}

struct Berkas {
    jalur: PathBuf,
    besar: u64,
    isi: Isi,
    muat: Option<mpsc::Receiver<Isi>>,
    halaman: u32,
    awal: u32,
    main: bool,
    /// Gambar yang sudah dipotong seukuran panelnya.
    kecil: Option<Gambar>,
}

fn muat(p: &Path) -> Isi {
    let hasil = match crate::mini::apps::file_icon(&berkas::nama(p)) {
        I::FilePdf => berkas::halaman_pdf(p).map(Isi::Pdf),
        I::FileImage => Ok(Isi::Gambar(Galeri::default().gambar(p).and_then(|g| std::rc::Rc::try_unwrap(g).ok()))),
        I::FileAudio | I::FileVideo => Ok(Isi::Media),
        I::FileZip => Ok(berkas::isi_zip(p).map_or(Isi::Lain, Isi::Zip)),
        _ => berkas::teks(p).map(|t| t.map_or(Isi::Lain, Isi::Teks)),
    };
    hasil.unwrap_or(Isi::Gagal)
}

impl MiniOs {
    /// Buka berkas di app Files; dengan app lain bila "Always use this" dipilih.
    pub(in crate::mini) fn buka_berkas(&mut self, p: PathBuf) {
        if self.active_app != Some(MiniAppId::Files) {
            self.dispatch(crate::mini::state::MiniAction::OpenApp(MiniAppId::Files));
            if let Some(d) = p.parent() {
                self.files.pergi(d.to_path_buf());
            }
        }
        let besar = p.metadata().map_or(0, |m| m.len());
        let (kirim, terima) = mpsc::channel();
        let jalur = p.clone();
        std::thread::spawn(move || {
            let _ = kirim.send(muat(&jalur));
        });
        self.kadar_gulir = 0.0;
        self.simpanan::<Penampil>().berkas =
            Some(Berkas { jalur: p.clone(), besar, isi: Isi::Memuat, muat: Some(terima), halaman: 0, awal: 0, main: false, kecil: None });
        self.dirty = true;
        self.buka_dengan_pilihan(&p);
    }

    pub(in crate::mini) fn berkas_dibuka(&self) -> Option<&Path> {
        self.kadar_simpanan_baca::<Penampil>()?.berkas.as_ref().map(|b| b.jalur.as_path())
    }

    pub(in crate::mini) fn tutup_berkas(&mut self) {
        self.simpanan::<Penampil>().berkas = None;
        self.kadar_gulir = 0.0;
        self.dirty = true;
    }
}

fn data(b: &Berkas) -> PenampilData {
    let nama = berkas::nama(&b.jalur);
    let ikon = crate::mini::apps::file_icon(&nama);
    let mut d = PenampilData {
        judul: nama,
        sub: ukuran(b.besar),
        pdf: false,
        bab: String::new(),
        garis: Vec::new(),
        media: false,
        ikon,
        main: b.main,
        lacak: false,
        lacak_nama: String::new(),
        lacak_sub: String::new(),
        isi: 0.0,
        teks: false,
        baris: Vec::new(),
        gambar: false,
        ket: String::new(),
        zip: false,
        dalam: String::new(),
        isizip: Vec::new(),
        lain: false,
        lain_judul: String::new(),
        u_buka: true,
        u_putar: false,
        putar_ikon: if b.main { I::Pause } else { I::Play },
        putar_nama: if b.main { "Pause" } else { "Play" }.into(),
        u_zip: false,
        ada_dengan: false,
    };
    match &b.isi {
        Isi::Memuat => d.sub += ", opening",
        Isi::Pdf(n) => {
            let k = b.halaman;
            d.sub += ", a sketch, no PDF reader yet";
            d.pdf = true;
            d.bab = if k == 0 { "Title page".into() } else { format!("Page {}", k + 1) };
            d.garis = [92, 100, 86, 96, 70, 100, 90, 94, 60, 98, 88, 40]
                .iter()
                .enumerate()
                .map(|(j, w)| PenampilGaris { w: (w - (k * 7 + j as u32 * 3) % 9) as f32 / 100.0 })
                .collect();
            d.lacak = true;
            d.lacak_nama = format!("Page {} of {n}", k + 1);
            d.lacak_sub = "Drag to turn".into();
            d.isi = (k + 1) as f32 / *n as f32;
        }
        Isi::Teks(t) => {
            d.teks = true;
            d.baris = t.iter().map(|l| PenampilBaris { isi: if l.is_empty() { " ".into() } else { l.clone() } }).collect();
            if t.is_empty() {
                d.baris.push(PenampilBaris { isi: "This file is empty.".into() });
            }
        }
        Isi::Gambar(g) => {
            d.gambar = true;
            match g {
                Some(g) => d.sub += &format!(", {} x {}", g.w, g.h),
                None => d.ket = "This kind of picture cannot be shown yet".into(),
            }
        }
        Isi::Media => {
            d.media = true;
            d.lacak = true;
            d.lacak_nama = if b.main { "Playing" } else { "Paused" }.into();
            d.lacak_sub = "No sound or video yet".into();
            d.u_putar = true;
        }
        Isi::Zip(v) => {
            d.zip = true;
            d.u_zip = true;
            d.dalam = format!("Inside, {} item{}", v.len(), if v.len() == 1 { "" } else { "s" });
            let maks = v.iter().map(|x| x.1).sum::<u64>().max(1) as f32;
            d.isizip = v
                .iter()
                .take(100)
                .map(|(n, z)| PenampilIsizip { isi: *z as f32 / maks, ikon: crate::mini::apps::file_icon(n), nama: n.clone(), besar: ukuran(*z) })
                .collect();
        }
        Isi::Lain => {
            d.lain = true;
            d.lain_judul = "No viewer for this file".into();
        }
        Isi::Gagal => {
            d.lain = true;
            d.lain_judul = "This file cannot be read".into();
        }
    }
    d.ada_dengan = d.u_putar || d.u_zip;
    d.u_buka = !d.ada_dengan;
    d
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Files) && os.berkas_dibuka().is_some()
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let Some(b) = &os.simpanan::<Penampil>().berkas else { return };
        let d = data(b);
        os.pasang(bb, penampil(&d), (0.0, 1.0), Aksi::Penampil);
        // foto menutupi panelnya; ketuk untuk memperbesar
        let Some((x, y, w, h)) = os.kadar.as_ref().and_then(|s| s.daerah(Aksi::Penampil(A::Perbesar))) else { return };
        let Some(b) = &mut os.simpanan::<Penampil>().berkas else { return };
        let Isi::Gambar(Some(g)) = &b.isi else { return };
        if b.kecil.as_ref().is_none_or(|k| i64::from(k.w) * i64::from(h) - i64::from(k.h) * i64::from(w) > i64::from(k.w.max(w))) {
            b.kecil = Some(tutupi(g, w, h));
        }
        let k = b.kecil.as_ref().unwrap();
        blit_pixels(bb, &k.px, k.w, k.h, Rect::new(x, y, w, h), (7.0 * SKALA) as i32, 255);
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        let selesai = os.selesaikan_berkas();
        let Some(b) = &mut os.simpanan::<Penampil>().berkas else { return selesai };
        let Some(isi) = b.muat.as_ref().and_then(|m| m.try_recv().ok()) else { return selesai };
        b.isi = isi;
        b.muat = None;
        true
    }
    fn turun(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32) {
        if let Some(b) = &mut os.simpanan::<Penampil>().berkas {
            b.awal = b.halaman;
        }
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, dx: i32, _dy: i32) -> bool {
        if aksi != Some(Aksi::Penampil(A::Halaman)) {
            return false;
        }
        if let Some(b) = &mut os.simpanan::<Penampil>().berkas {
            if let Isi::Pdf(n) = b.isi {
                b.halaman = (b.awal as f32 + dx as f32 / SKALA / 12.0).round().clamp(0.0, (n - 1) as f32) as u32;
            }
        }
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let (Aksi::Penampil(a), Some(p)) = (aksi, os.berkas_dibuka().map(Path::to_path_buf)) else { return };
        match a {
            A::Kembali => os.tutup_berkas(),
            A::Halaman => {}
            A::Perbesar => {
                os.view_file(&p);
            }
            A::Putar => {
                if let Some(b) = &mut os.simpanan::<Penampil>().berkas {
                    b.main ^= true;
                }
            }
            A::Keluarkan => {
                let nama = berkas::nama(&p);
                let ke = p.with_file_name(nama.strip_suffix(".zip").or(nama.strip_suffix(".ZIP")).map_or(format!("{nama} files"), String::from));
                if ke.exists() {
                    return os.show_toast("Already extracted here");
                }
                if os.berkas_dijaga(&ke) {
                    return;
                }
                os.kerja_berkas("Extracting", move || {
                    let hasil = berkas::keluarkan(&p, &ke);
                    Box::new(move |os| match hasil {
                        Ok(()) => {
                            if os.berkas_dibuka() == Some(p.as_path()) {
                                os.tutup_berkas();
                            }
                            os.show_toast(format!("Extracted to {}", berkas::nama(&ke)));
                        }
                        Err(_) => os.show_toast("This zip cannot be extracted"),
                    })
                });
            }
            A::Dengan => os.buka_dengan(p),
            A::Bagi => os.bagikan("Share file", p.to_string_lossy().into_owned()),
            A::Hapus => {
                if os.buang_berkas(vec![p]) {
                    os.tutup_berkas();
                }
            }
        }
    }
    fn di_dalam(&self, _os: &MiniOs) -> bool {
        true
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        os.tutup_berkas();
        true
    }
    fn tutup(&self, os: &mut MiniOs) {
        os.simpanan::<Penampil>().berkas = None;
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        let (nama, mb, isi) = match keadaan {
            "teks" => ("Nota belanja.txt", 1, Isi::Teks(["Nota belanja, contoh isi file.", "Beras 5 kg", "Minyak goreng 2 liter", "Telur 1 papan", "Kopi bubuk", "Sabun cuci", "Gas 3 kg", "Total dibayar tunai."].map(String::from).into())),
            "gambar" => ("Pantai.png", 6, Isi::Gambar(Some(Gambar { w: 9, h: 16, px: (0..144).map(|i| 0x2f5569 + i * 0x010100).collect() }))),
            "video" => ("Liburan.mp4", 340, Isi::Media),
            "zip" => ("Dokumen.zip", 84, Isi::Zip([("Foto KTP.jpg", 6), ("Ijazah.pdf", 44), ("Catatan.txt", 34)].map(|(n, z)| (n.into(), z * 1_000_000)).into())),
            "lain" => ("data.bin", 12, Isi::Lain),
            _ => ("Skripsi.pdf", 38, Isi::Pdf(12)),
        };
        super::files::L.potret(os, "");
        os.simpanan::<Penampil>().berkas =
            Some(Berkas { jalur: Path::new("/Documents").join(nama), besar: mb * 1_000_000, isi, muat: None, halaman: 0, awal: 0, main: false, kecil: None });
    }
}
