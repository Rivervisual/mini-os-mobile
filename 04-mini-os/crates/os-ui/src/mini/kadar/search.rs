//! Search: satu kolom untuk semua yang ada di ponsel. Sebelum mengetik, yang paling mungkin dicari.
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

use super::{Aksi, Jembatan};
use crate::apps::cari::{self as logika, Butir, Grup};
use crate::apps::layar::{search, SearchAksi as A, SearchData, SearchHist, SearchOrang, SearchRec};
use crate::canvas::Backbuffer;
use crate::mini::all_apps::{app_entries, Entry};
use crate::mini::files::ukuran;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::{MiniOs, Task};

pub(super) struct L;

/// Yang terjadi saat satu hasil diketuk.
#[derive(Clone, Debug, PartialEq)]
enum Tuju {
    Aksi(MiniAction),
    /// Nomor kontak masuk ke papan angka.
    Kontak(usize),
    /// Kartu kontak.
    Kartu(usize),
    Catatan(usize),
    Berkas(PathBuf),
}

#[derive(Default)]
struct Cari {
    teks: String,
    /// Tujuan tiap baris yang sedang tampil.
    tuju: Vec<Option<Tuju>>,
    berkas: Vec<(PathBuf, u64)>,
    /// Diisi utas pengindeks.
    baru: Arc<Mutex<Option<Vec<(PathBuf, u64)>>>>,
}

fn ganti_teks(os: &mut MiniOs, teks: String) {
    let c = os.simpanan::<Cari>();
    if c.teks != teks {
        c.teks = teks;
        os.kadar_gulir = 0.0;
    }
}

fn aksi_task(os: &MiniOs, t: &Task) -> Option<MiniAction> {
    match &t.pkg {
        None => Some(MiniAction::OpenApp(t.app)),
        Some(p) => os.android.apps.iter().position(|a| &a.package == p).map(MiniAction::AndroidLaunch),
    }
}

/// Empat app terakhir.
fn terakhir(os: &MiniOs) -> Vec<(String, MiniIcon, MiniAction)> {
    os.task_list.iter().filter_map(|t| Some((t.title.clone(), if t.pkg.is_some() { MiniIcon::Android } else { t.app.icon() }, aksi_task(os, t)?))).take(4).collect()
}

fn semua(os: &mut MiniOs) -> Vec<Butir<Tuju>> {
    let butir = |grup, ikon, nama: &str, ket: String, tuju| Butir { grup, ikon, nama: nama.to_string(), ket, tuju };
    let android = &os.android.apps;
    let mut app: Vec<_> = app_entries(android)
        .into_iter()
        // tidak ada di All apps, hanya bisa dibuka dari sini
        .chain([Entry::Native(MiniAppId::Recorder), Entry::Native(MiniAppId::Compass)])
        .map(|e| {
            let ikon = if let Entry::Native(a) = e { a.icon() } else { MiniIcon::Android };
            butir(Grup::App, ikon, e.title(android), "Open".into(), Tuju::Aksi(e.action()))
        })
        .collect();
    app.sort_by_key(|b| b.nama.to_lowercase());
    app.extend(os.prefs.contacts.iter().enumerate().map(|(i, (n, no))| butir(Grup::Contact, MiniIcon::Phone, n, no.clone(), Tuju::Kontak(i))));
    app.extend(os.catatan().iter().enumerate().map(|(i, c)| butir(Grup::Note, MiniIcon::Notes, crate::apps::notes::judul(c), "Note".into(), Tuju::Catatan(i))));
    app.extend(os.simpanan::<Cari>().berkas.iter().map(|(p, b)| {
        let nama = p.file_name().unwrap_or_default().to_string_lossy();
        butir(Grup::File, crate::mini::apps::file_icon(&nama), &nama, ukuran(*b), Tuju::Berkas(p.clone()))
    }));
    app.extend(crate::mini::settings::DAFTAR.iter().map(|&(ikon, nama, aksi, _)| butir(Grup::Setting, ikon, nama, "Settings".into(), Tuju::Aksi(aksi))));
    app
}

impl MiniOs {
    /// Buka Search di atas apa pun yang sedang tampil. Kolomnya belum diketik, seperti di mockup.
    pub(in crate::mini) fn mulai_cari(&mut self) {
        let baru = self.simpanan::<Cari>().baru.clone();
        *self.simpanan::<Cari>() = Cari { baru: baru.clone(), ..Default::default() };
        self.buka_layar("search");
        self.kadar_gulir = 0.0;
        if cfg!(test) {
            return;
        }
        let mut akar = vec![self.conf_path.parent().map_or_else(|| PathBuf::from("."), PathBuf::from)];
        if cfg!(target_os = "linux") {
            let rumah = akar[0].clone();
            akar.extend(["/root", "/home", "/media", "/mnt"].map(PathBuf::from).into_iter().filter(|p| !rumah.starts_with(p)));
        }
        std::thread::spawn(move || {
            let hasil = logika::indeks(akar);
            *baru.lock().unwrap() = Some(hasil);
        });
    }

    fn buka_hasil(&mut self, tuju: Tuju) {
        let teks = std::mem::take(&mut self.simpanan::<Cari>().teks);
        logika::catat(&mut self.prefs.kv, &teks);
        self.close_keyboard();
        self.tutup_layar("search");
        match tuju {
            Tuju::Aksi(MiniAction::Settings(page)) => self.buka_setelan(page),
            Tuju::Aksi(a) => self.dispatch(a),
            Tuju::Kontak(i) => {
                self.dispatch(MiniAction::OpenApp(MiniAppId::Phone));
                if let Some((_, nomor)) = self.prefs.contacts.get(i) {
                    self.phone_num = nomor.chars().filter(|c| !c.is_whitespace()).collect();
                }
            }
            Tuju::Kartu(i) => {
                self.dispatch(MiniAction::OpenApp(MiniAppId::Contacts));
                super::person::buka_orang(self, i);
            }
            Tuju::Catatan(i) => {
                self.dispatch(MiniAction::OpenApp(MiniAppId::Notes));
                self.buka_catatan(i);
            }
            Tuju::Berkas(p) => {
                self.dispatch(MiniAction::OpenApp(MiniAppId::Files));
                if let Some(dir) = p.parent() {
                    self.files.current_dir = dir.to_path_buf();
                    self.files.refresh();
                }
            }
        }
    }

    /// Hasil yang membuka `aksi`, untuk uji.
    #[cfg(test)]
    pub(in crate::mini) fn hasil_cari(&self, aksi: MiniAction) -> Option<Aksi> {
        let i = self.kadar_simpanan_baca::<Cari>()?.tuju.iter().position(|t| *t == Some(Tuju::Aksi(aksi)))?;
        Some(Aksi::Search(A::Buka(i as u32)))
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.di_atas("search")
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let ketik = os.teks_ketik();
        if ketik.is_some() {
            let isi = os.ketik.isi.clone();
            ganti_teks(os, isi);
        }
        let teks = os.simpanan::<Cari>().teks.clone();
        let awal = teks.trim().is_empty();
        let (hasil, tuju) = if awal { (Vec::new(), Vec::new()) } else { logika::hasil(&teks, &semua(os), Tuju::Aksi(MiniAction::OpenApp(MiniAppId::Calculator))) };
        os.simpanan::<Cari>().tuju = tuju;
        let (mut rec, mut orang, mut hist) = (Vec::new(), Vec::new(), Vec::new());
        if awal {
            rec = terakhir(os).into_iter().enumerate().map(|(i, (nama, ikon, _))| SearchRec { i: i as f32, nama, ikon }).collect();
            orang = os.prefs.contacts.iter().take(4).enumerate()
                .map(|(i, c)| SearchOrang { i: i as f32, nama: c.0.split_whitespace().next().unwrap_or("").into(), huruf: c.0.chars().take(1).collect() })
                .collect();
            hist = logika::riwayat(&os.prefs.kv).into_iter().enumerate().map(|(i, teks)| SearchHist { i: i as f32, teks }).collect();
        }
        let mengetik = ketik.is_some();
        let (depan, belakang) = ketik.unwrap_or((teks.clone(), String::new()));
        let data = SearchData {
            ada_rec: !rec.is_empty(),
            ada_orang: !orang.is_empty(),
            ada_hist: !hist.is_empty(),
            kosong: !awal && hasil.is_empty(),
            rec, orang, hist, hasil,
            tinggi: os.height as f32 / SKALA - if mengetik { 446.0 } else { 194.0 },
            kaki: if mengetik { 350.0 } else { 98.0 },
            mengetik,
            diam: !mengetik,
            isian: !teks.is_empty(),
            petunjuk: teks.is_empty(),
            depan, belakang,
        };
        os.pasang(bb, search(&data), (0.0, 1.0), Aksi::Search);
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        let c = os.simpanan::<Cari>();
        let Some(b) = c.baru.lock().unwrap().take() else { return false };
        c.berkas = b;
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Search(a) = aksi else { return };
        let tuju = match a {
            A::Buka(i) => os.simpanan::<Cari>().tuju.get(i as usize).cloned().flatten(),
            A::BukaRec(i) => terakhir(os).get(i as usize).map(|r| Tuju::Aksi(r.2)),
            A::BukaOrang(i) => Some(Tuju::Kartu(i as usize)),
            A::CariHist(i) => {
                if let Some(t) = logika::riwayat(&os.prefs.kv).into_iter().nth(i as usize) {
                    ganti_teks(os, t);
                }
                None
            }
            A::Cari => {
                let isi = os.simpanan::<Cari>().teks.clone();
                os.mulai_ketik(isi, 30, |os| {
                    os.close_keyboard();
                    // Enter: hasil pertama, atau baris pertama di halaman awal
                    let awal = os.simpanan::<Cari>().teks.trim().is_empty();
                    let pertama = if awal { terakhir(os).first().map(|r| Tuju::Aksi(r.2)) } else { os.simpanan::<Cari>().tuju.iter().flatten().next().cloned() };
                    if let Some(t) = pertama {
                        os.buka_hasil(t);
                    }
                });
                None
            }
        };
        if let Some(t) = tuju {
            os.buka_hasil(t);
        }
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        let ketik = os.kb_field.is_some();
        os.close_keyboard();
        ketik
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        super::contacts::contoh(os);
        let k = std::mem::take(&mut os.prefs.contacts);
        for n in ["Ibu", "Ayu Lestari", "Budi Santoso", "Citra"] {
            os.prefs.contacts.extend(k.iter().filter(|c| c.0 == n).cloned());
        }
        // kartu app terakhir; Brave dan Aurora digantikan app bawaan karena bukan app OS
        for app in [MiniAppId::Clock, MiniAppId::Files, MiniAppId::Weather, MiniAppId::Notes] {
            os.dispatch(MiniAction::OpenApp(app));
        }
        os.dispatch(MiniAction::GoHome);
        for q in ["12*8", "ayu", "wifi"] {
            logika::catat(&mut os.prefs.kv, q);
        }
        os.mulai_cari();
        if keadaan == "hasil" || keadaan == "ketik" {
            os.simpanan::<Cari>().berkas = vec![("/Documents/Catatan rapat.txt".into(), 34_000), ("/Documents/Skripsi.pdf".into(), 38_000_000)];
            os.simpanan::<Cari>().teks = "ca".into();
        }
        if keadaan == "ketik" {
            self.ketuk(os, Aksi::Search(A::Cari));
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;
    use crate::mini::keyboard::Key;
    use crate::mini::state::SettingsPage;

    fn cari(hp: &mut Hp, q: &str) {
        hp.os.open_search();
        hp.diam();
        assert!(hp.os.kb_field.is_none(), "terbuka tanpa keyboard");
        hp.ketuk(Aksi::Search(A::Cari));
        for c in q.chars() {
            hp.os.press_key(Key::Char(c));
        }
        hp.diam();
    }

    #[test]
    fn hasil_membuka_tempatnya_dan_masuk_riwayat() {
        let mut hp = Hp::baru("search");
        cari(&mut hp, "about");
        let a = hp.os.hasil_cari(MiniAction::Settings(SettingsPage::About)).unwrap();
        hp.ketuk(a);
        assert_eq!((hp.os.active_app, hp.os.settings_page), (Some(MiniAppId::Settings), SettingsPage::About));
        cari(&mut hp, "compass");
        hp.os.press_key(Key::Enter);
        hp.diam();
        assert_eq!(hp.os.active_app, Some(MiniAppId::Compass));
        assert_eq!(logika::riwayat(&hp.os.prefs.kv), ["compass", "about"]);
        // riwayat mengisi lagi kolomnya
        hp.os.open_search();
        hp.diam();
        hp.ketuk(Aksi::Search(A::CariHist(1)));
        assert_eq!(hp.os.simpanan::<Cari>().teks, "about");
        hp.os.dispatch(MiniAction::NavBack);
        hp.diam();
        assert!(!hp.os.di_atas("search") && hp.os.active_app == Some(MiniAppId::Compass));
    }

    #[test]
    fn kontak_catatan_dan_berkas() {
        let mut hp = Hp::baru("search-isi");
        hp.os.prefs.contacts = vec![("Ayu Lestari".into(), "555 0142".into())];
        cari(&mut hp, "ayu");
        hp.os.press_key(Key::Enter);
        hp.diam();
        assert_eq!((hp.os.active_app, hp.os.phone_num.as_str()), (Some(MiniAppId::Phone), "5550142"));
        hp.os.open_search();
        hp.diam();
        hp.ketuk(Aksi::Search(A::BukaOrang(0)));
        assert_eq!((hp.os.active_app, hp.os.app_pivot), (Some(MiniAppId::Contacts), 3));
        let dir = std::env::temp_dir();
        hp.os.open_search();
        hp.os.buka_hasil(Tuju::Berkas(dir.join("x.txt")));
        assert_eq!((hp.os.active_app, &hp.os.files.current_dir), (Some(MiniAppId::Files), &dir));
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Notes));
        hp.os.catatan_baru("Belanja\nberas");
        cari(&mut hp, "belanja");
        hp.os.press_key(Key::Enter);
        hp.diam();
        assert_eq!((hp.os.active_app, hp.os.note.as_str()), (Some(MiniAppId::Notes), "Belanja\nberas"));
    }
}
