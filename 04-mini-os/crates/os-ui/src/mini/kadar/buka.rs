//! Lembar "Open X with" di atas penampil berkas.
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::{Aksi, Jembatan};
use crate::apps::berkas;
use crate::apps::layar::{buka, BukaAksi as A, BukaData, BukaPilihan};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAppId, ScreenAct};
use crate::mini::MiniOs;

pub(super) struct L;

#[derive(Clone, Copy, PartialEq)]
enum Tuju {
    Penampil,
    Catatan,
    Android,
}

impl Tuju {
    fn nama(self) -> &'static str {
        match self {
            Tuju::Penampil => "Files preview",
            Tuju::Catatan => "Notes",
            Tuju::Android => "Android apps",
        }
    }
}

#[derive(Default)]
struct Lembar {
    berkas: Option<PathBuf>,
    pilih: usize,
    selalu: bool,
    mulai: Option<Instant>,
}

/// "PDF" untuk "a.pdf"; kosong bila tanpa akhiran.
fn jenis(p: &Path) -> String {
    p.extension().map_or(String::new(), |x| x.to_string_lossy().to_uppercase())
}

fn kunci(p: &Path) -> String {
    format!("files.buka.{}", jenis(p))
}

fn tujuan(p: &Path) -> Vec<Tuju> {
    use mini_ui_kit::MiniIcon as I;
    let mut v = vec![Tuju::Penampil, Tuju::Android];
    if matches!(crate::mini::apps::file_icon(&berkas::nama(p)), I::File | I::FileText | I::FileCode) {
        v.insert(1, Tuju::Catatan);
    }
    v
}

impl MiniOs {
    pub(in crate::mini) fn buka_dengan(&mut self, p: PathBuf) {
        let simpan = self.prefs.kv.get(&kunci(&p)).cloned();
        let pilih = simpan.as_ref().and_then(|s| tujuan(&p).iter().position(|t| t.nama() == s)).unwrap_or(0);
        *self.simpanan::<Lembar>() = Lembar { berkas: Some(p), pilih, selalu: simpan.is_some(), mulai: Some(Instant::now()) };
        self.dirty = true;
    }

    /// Jalankan pilihan "Always use this" untuk jenis berkas ini, bila ada.
    pub(in crate::mini) fn buka_dengan_pilihan(&mut self, p: &Path) {
        let Some(s) = self.prefs.kv.get(&kunci(p)) else { return };
        if let Some(t) = tujuan(p).into_iter().find(|t| t.nama() == s) {
            self.serahkan(t);
        }
    }

    fn serahkan(&mut self, t: Tuju) {
        match t {
            Tuju::Penampil => {}
            Tuju::Catatan => self.screen_action(ScreenAct::NoteFromFile),
            Tuju::Android => self.belum("Opening files in Android apps"),
        }
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Files) && !os.locked && os.kadar_simpanan_baca::<Lembar>().is_some_and(|l| l.berkas.is_some())
    }
    fn lapisan(&self) -> u8 {
        1
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        os.gambar_lepas(if os.berkas_dibuka().is_some() { "penampil" } else { "files" }, bb);
        let l = os.simpanan::<Lembar>();
        let Some(p) = &l.berkas else { return };
        let j = jenis(p);
        let d = BukaData {
            judul: format!("Open {} with", berkas::nama(p)),
            pilihan: tujuan(p).iter().enumerate().map(|(i, t)| BukaPilihan { i: i as f32, isi: f32::from(i == l.pilih), on: i == l.pilih, label: t.nama().into() }).collect(),
            selalu: f32::from(l.selalu),
            untuk: if j.is_empty() { "For files like this".into() } else { format!("For every {j}") },
            nyala: if l.selalu { "On" } else { "Off" }.into(),
        };
        let maju = l.mulai.map_or(1.0, |t| mini_view::kurva((t.elapsed().as_secs_f32() / 0.3).min(1.0)));
        os.pasang(bb, buka(&d), ((1.0 - maju) * 60.0, maju), Aksi::Buka);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Lembar>().and_then(|l| l.mulai).is_some_and(|t| t.elapsed().as_millis() < 340)
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Buka(a) = aksi else { return };
        let l = os.simpanan::<Lembar>();
        match a {
            A::Diam => {}
            A::Tutup => l.berkas = None,
            A::Pilih(i) => l.pilih = i as usize,
            A::Selalu => l.selalu ^= true,
            A::Buka => {
                let (pilih, selalu) = (l.pilih, l.selalu);
                let Some(p) = l.berkas.take() else { return };
                let Some(&t) = tujuan(&p).get(pilih) else { return };
                if selalu {
                    os.prefs.kv.insert(kunci(&p), t.nama().into());
                } else {
                    os.prefs.kv.remove(&kunci(&p));
                }
                os.serahkan(t);
            }
        }
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        os.simpanan::<Lembar>().berkas = None;
        true
    }
    fn tutup(&self, os: &mut MiniOs) {
        os.simpanan::<Lembar>().berkas = None;
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        super::files::L.potret(os, "");
        os.buka_dengan("/Documents/Skripsi.pdf".into());
        os.simpanan::<Lembar>().mulai = None;
    }
}
