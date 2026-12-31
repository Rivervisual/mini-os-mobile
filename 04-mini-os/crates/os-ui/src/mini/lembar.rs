//! Lembar bawah Kadar (`ui/sheet.html`): izin, bagikan, dialog, dan daftar pilihan.
//! Keadaannya tetap `ModalKind`; berkas ini hanya menggambar dan memasang kotak sentuh.
use mini_ui_kit::components::HitRect;
use mini_ui_kit::MiniIcon;
use mini_view::{Keadaan, SKALA};

use super::modal::{ModalKind, Pilihan};
use super::state::{MiniAction, ScreenAct};
use super::MiniOs;
use crate::apps::layar::{sheet, SheetAksi as A, SheetBaris, SheetData, SheetPetak, SheetTumpuk, SheetTumpukutama};
use crate::canvas::Backbuffer;

/// Pecah pesan menjadi paling banyak dua baris; penerjemah belum membungkus teks.
fn dua_baris(pesan: &str, lebar: usize) -> (String, String) {
    let mut satu = String::new();
    let mut kata = pesan.split_whitespace().peekable();
    while let Some(k) = kata.peek() {
        if !satu.is_empty() && satu.chars().count() + 1 + k.chars().count() > lebar {
            break;
        }
        if !satu.is_empty() {
            satu.push(' ');
        }
        satu.push_str(k);
        kata.next();
    }
    let sisa: Vec<&str> = kata.collect();
    (satu, sisa.join(" "))
}

fn kosong() -> SheetData {
    SheetData {
        ada_ikon: false,
        ikon: MiniIcon::Info,
        tanpa_ikon: true,
        judul: String::new(),
        ada_judul2: false,
        judul2: String::new(),
        ada_pesan: false,
        pesan: String::new(),
        ada_pesan2: false,
        pesan2: String::new(),
        ada_petak: false,
        petak: Vec::new(),
        ada_baris: false,
        baris: Vec::new(),
        ada_tumpuk: false,
        tumpukutama: Vec::new(),
        tumpuk: Vec::new(),
        ada_aksi: false,
        ada_batal: false,
        ada_tahan: false,
        tahan: String::new(),
        tahan_isi: 0.0,
        batal: "Cancel".into(),
        utama: false,
        bahaya: false,
        oke: String::new(),
    }
}

impl MiniOs {
    /// `false` bila modal ini bukan lembar (menu digambar `render_menu`).
    pub(super) fn render_lembar(&mut self, bb: &mut Backbuffer, kind: &ModalKind, p: f32) -> bool {
        let mut d = kosong();
        let mut aksi: Vec<(A, MiniAction)> = vec![(A::Tutup, MiniAction::ModalClose)];
        let mut pesan = String::new();
        match kind {
            ModalKind::Dialog { title, message, confirm, danger, action } => {
                d.judul = title.clone();
                pesan = message.clone();
                d.ada_aksi = true;
                d.ada_batal = action.is_some();
                d.utama = !danger;
                d.bahaya = *danger;
                d.oke = (*confirm).into();
                aksi.push((A::Batal, MiniAction::ModalClose));
                aksi.push((A::Oke, if action.is_some() { MiniAction::ModalConfirm } else { MiniAction::ModalClose }));
            }
            ModalKind::Permission { title, message } => {
                d.ada_ikon = true;
                d.ikon = MiniIcon::Camera;
                d.judul = title.clone();
                pesan = message.clone();
                d.ada_tumpuk = true;
                d.tumpukutama = vec![SheetTumpukutama { i: 0.0, label: "While it is open".into() }];
                d.tumpuk = vec![
                    SheetTumpuk { i: 1.0, label: "Only this time".into() },
                    SheetTumpuk { i: 2.0, label: "Do not allow".into() },
                ];
                for (i, act) in [ScreenAct::AllowCamera, ScreenAct::AllowCameraOnce, ScreenAct::DenyCamera].into_iter().enumerate() {
                    aksi.push((A::Pilih(i as u32), MiniAction::Screen(act)));
                }
            }
            ModalKind::Share { title, items } => {
                d.judul = title.clone();
                pesan = "Bigger means you send there more often.".into();
                d.ada_petak = true;
                // bobot = 1 + berapa kali tujuan itu sudah dipakai
                let bobot: Vec<f32> = items.iter().map(|i| self.bobot_bagikan(&i.nama)).collect();
                let jumlah: f32 = bobot.iter().sum();
                let kotak = mini_view::petak(&bobot, 340.0, 170.0, 0.045);
                for (i, (item, k)) in items.iter().zip(kotak).enumerate() {
                    let warna = (14.0 + bobot[i] / jumlah * 160.0).min(100.0);
                    let jauh = k[2] * 340.0 > 94.0;
                    d.petak.push(SheetPetak {
                        x: k[0],
                        y: k[1],
                        w: k[2],
                        h: k[3] * 170.0,
                        i: i as f32,
                        warna,
                        tua: warna > 70.0,
                        jauh: jauh && warna <= 70.0,
                        dekat: !jauh && warna <= 70.0,
                        ikon: item.ikon,
                        label: item.nama.clone(),
                    });
                    aksi.push((A::Item(i as u32), MiniAction::ModalItem(i)));
                }
            }
            ModalKind::Sheet { title, pesan: isi, items, tahan } => {
                d.judul = title.clone();
                pesan = isi.clone();
                if let Some((nama, _)) = tahan {
                    d.ada_aksi = true;
                    d.ada_batal = true;
                    d.ada_tahan = true;
                    d.tahan = (*nama).into();
                    d.tahan_isi = self.maju_tahan();
                    aksi.push((A::Batal, MiniAction::ModalClose));
                    aksi.push((A::Tahan, MiniAction::TahanHapus));
                }
                lengkapi_baris(&mut d, &mut aksi, items);
            }
            ModalKind::Drawer { title, items } => {
                d.judul = (*title).into();
                lengkapi_baris(&mut d, &mut aksi, items);
            }
            ModalKind::App { .. } => return false,
        }
        let (satu, dua) = dua_baris(&pesan, 50);
        let (judul, judul2) = dua_baris(&d.judul, 31);
        d.judul = judul;
        d.ada_judul2 = !judul2.is_empty();
        d.judul2 = judul2;
        d.tanpa_ikon = !d.ada_ikon;
        d.ada_pesan = !satu.is_empty();
        d.ada_pesan2 = !dua.is_empty();
        d.pesan = satu;
        d.pesan2 = dua;

        let tema = self.tema();
        let (w, h) = (self.width as f32 / SKALA, self.height as f32 / SKALA);
        let susunan = mini_view::susun(sheet(&d), w, h, &mut self.kadar_huruf);
        let keadaan = Keadaan { ditekan: None, geser: ((1.0 - p) * 60.0, p), waktu: 0.0 };
        susunan.gambar(bb, &mut self.kadar_huruf, &mut self.icons, &tema, &keadaan);
        // Selagi lembar terbuka, hanya lembar yang bisa disentuh.
        self.hits.push(HitRect::new(0, 0, self.width, self.height, MiniAction::ModalClose));
        // lembarnya sendiri menahan ketukan agar tidak dianggap menutup
        if let Some((x, y, w, h)) = susunan.daerah(A::Diam) {
            self.hits.push(HitRect::new(x, y, w, h, MiniAction::Diam));
        }
        for (a, act) in aksi.into_iter().skip(1) {
            if let Some((x, y, w, h)) = susunan.daerah(a) {
                self.hits.push(HitRect::new(x, y, w, h, act));
            }
        }
        true
    }

    pub(super) fn bobot_bagikan(&self, tujuan: &str) -> f32 {
        1.0 + self.prefs.kv.get(&format!("share.{tujuan}")).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0)
    }
}

fn lengkapi_baris(d: &mut SheetData, aksi: &mut Vec<(A, MiniAction)>, items: &[Pilihan]) {
    d.ada_baris = true;
    for (i, item) in items.iter().enumerate() {
        d.baris.push(SheetBaris { i: i as f32, ikon: item.ikon, label: item.nama.clone(), nilai: item.nilai.into() });
        aksi.push((A::Item(i as u32), MiniAction::ModalItem(i)));
    }
}
