//! All apps: daftar app dengan batang waktu layar hari ini. Digambar lewat `gambar_app` dan disentuh
//! lewat gesture lama (geser ke Start, tahan untuk menu), seperti Start.
use std::collections::HashMap;

use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

use super::{Aksi, Jembatan};
use crate::apps::layar::{allapps, AllappsAksi as A, AllappsBaris, AllappsData};
use crate::canvas::Backbuffer;
use crate::mini::all_apps::{app_entries, Entry};
use crate::mini::anim::blit_icon_baris;
use crate::mini::state::{Field, MiniAction, MiniAppId};
use crate::mini::{system, MiniOs};

pub(super) struct L;

const KUNCI_URUT: &str = "allapps.urut";
const PAKAI: &str = "pakai.";
const PAKAI_HARI: &str = "pakai.hari";

#[derive(Default)]
struct Keadaan {
    /// Detik terpakai yang belum genap semenit, per app.
    detik: HashMap<String, u32>,
    #[cfg(test)]
    contoh: Vec<(&'static str, MiniIcon, u32)>,
}

/// Satu app di daftar.
pub(in crate::mini) struct Baris {
    pub nama: String,
    pub ikon: MiniIcon,
    /// Indeks app Android yang membawa gambar ikonnya sendiri.
    pub gambar: Option<usize>,
    pub menit: u32,
    pub aksi: MiniAction,
}

impl MiniOs {
    pub(in crate::mini) fn menit_pakai(&self, kunci: &str) -> u32 {
        self.prefs.kv.get(&format!("{PAKAI}{kunci}")).and_then(|v| v.parse().ok()).unwrap_or(0)
    }

    #[cfg(test)]
    pub(in crate::mini) fn catat_contoh(&mut self, kunci: &str, menit: u32) {
        self.prefs.kv.insert(format!("{PAKAI}{kunci}"), menit.to_string());
    }

    /// App yang tampil di daftar, setelah disaring dan diurutkan.
    pub(in crate::mini) fn baris_app(&self) -> Vec<Baris> {
        #[cfg(test)]
        if let Some(k) = self.kadar_simpanan_baca::<Keadaan>().filter(|k| !k.contoh.is_empty()) {
            return k.contoh.iter().map(|&(nama, ikon, menit)| Baris { nama: nama.into(), ikon, gambar: None, menit, aksi: MiniAction::Diam }).collect();
        }
        let android = &self.android.apps;
        let cari = self.cmd_query.trim().to_lowercase();
        let mut baris: Vec<Baris> = app_entries(android)
            .into_iter()
            .filter(|e| e.title(android).to_lowercase().contains(&cari))
            .map(|e| {
                let (ikon, gambar, menit) = match e {
                    Entry::Native(app) => (app.icon(), None, self.menit_pakai(app.title())),
                    Entry::Android(i) => (MiniIcon::Android, android[i].icon.is_some().then_some(i), self.menit_pakai(&android[i].package)),
                };
                Baris { nama: e.title(android).to_string(), ikon, gambar, menit, aksi: e.action() }
            })
            .collect();
        if self.prefs.kv.get(KUNCI_URUT).is_some_and(|v| v == "1") {
            baris.sort_by_key(|b| std::cmp::Reverse(b.menit));
        }
        baris
    }

    /// Pane All apps. Hasil: batas gulir (px layar).
    pub(in crate::mini) fn gambar_app(&mut self, bb: &mut Backbuffer) -> i32 {
        let baris = self.baris_app();
        let maks = baris.iter().map(|b| b.menit).max().unwrap_or(0).max(1) as f32;
        let mengetik = self.kb_field == Some(Field::Search);
        let urut = self.prefs.kv.get(KUNCI_URUT).is_some_and(|v| v == "1");
        let (depan, belakang) = self.cmd_query.split_at(if mengetik { self.caret.pos.min(self.cmd_query.len()) } else { self.cmd_query.len() });
        let ada_kata = !self.cmd_query.is_empty();
        let kaki = if mengetik { 350.0 } else { 98.0 };
        let data = AllappsData {
            baris: baris
                .iter()
                .enumerate()
                .map(|(i, b)| AllappsBaris {
                    i: i as f32,
                    nama: b.nama.clone(),
                    ikon: b.ikon,
                    ada_ikon: b.gambar.is_none(),
                    isi: b.menit as f32 / maks,
                    sub: format!("{} min", b.menit),
                })
                .collect(),
            kosong: baris.is_empty(),
            tinggi: self.height as f32 / SKALA - 96.0 - kaki,
            kaki,
            diam: !mengetik,
            mengetik,
            petunjuk: !mengetik && !ada_kata,
            isian: mengetik || ada_kata,
            depan: depan.to_string(),
            belakang: belakang.to_string(),
            urut_on: urut,
            urut_off: !urut,
        };
        let aksi: Vec<MiniAction> = baris.iter().map(|b| b.aksi).collect();
        let cache_key = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            (self.width, self.height, urut, mengetik, &self.cmd_query, if mengetik { self.caret.pos } else { 0 }).hash(&mut h);
            for b in &baris {
                (&b.nama, b.menit, b.gambar.is_some()).hash(&mut h);
            }
            h.finish()
        };
        let maks = self.pasang_gesture_cached(bb, cache_key, || allapps(&data), self.apps_scroll, Aksi::Allapps, move |_, a| match a {
            Aksi::Allapps(A::Buka(i)) => aksi[i as usize],
            a => MiniAction::Layar("allapps", a),
        });
        if let Some(susunan) = &self.kadar {
            for (i, b) in baris.iter().enumerate() {
                let aksi = Aksi::Allapps(A::Buka(i as u32));
                let gambar = b.gambar.and_then(|g| self.android.apps.get(g)?.icon.as_deref());
                if let (Some(px), Some(k), Some(jendela)) = (gambar, susunan.daerah(aksi), susunan.jendela(aksi)) {
                    blit_icon_baris(bb, px, k.0 + 24, k.1 + (k.3 - 48) / 2, 48, jendela);
                }
            }
        }
        self.kembalikan_gesture_cached(cache_key);
        maks
    }

    /// Dipanggil tiap detik: waktu layar app yang sedang dibuka. Ditulis ke simpanan tiap menit.
    pub(in crate::mini) fn catat_pakai(&mut self) {
        let hari = ((system::epoch_secs() as i64 + i64::from(self.prefs.tz_hours) * 3600) / 86_400).to_string();
        if self.prefs.kv.get(PAKAI_HARI) != Some(&hari) {
            self.prefs.kv.retain(|k, _| !k.starts_with(PAKAI));
            self.prefs.kv.insert(PAKAI_HARI.into(), hari);
        }
        if self.locked || self.screen_off || self.tasks_open {
            return;
        }
        let kunci = match (self.active_app, &self.android.active_pkg) {
            (Some(MiniAppId::Android), Some(paket)) => paket.clone(),
            (Some(app), _) => app.title().to_string(),
            _ => return,
        };
        let detik = self.simpanan::<Keadaan>().detik.entry(kunci.clone()).or_default();
        *detik += 1;
        if *detik >= 60 {
            *detik = 0;
            let menit = self.menit_pakai(&kunci) + 1;
            self.prefs.kv.insert(format!("{PAKAI}{kunci}"), menit.to_string());
        }
    }
}

impl Jembatan for L {
    fn aktif(&self, _os: &MiniOs) -> bool {
        false
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        os.gambar_app(bb);
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Allapps(A::Urut) => {
                let nyala = os.prefs.kv.get(KUNCI_URUT).is_some_and(|v| v == "1");
                os.prefs.kv.insert(KUNCI_URUT.into(), if nyala { "0" } else { "1" }.into());
                os.apps_scroll = 0;
            }
            Aksi::Allapps(A::Cari) => {
                os.apps_scroll = 0;
                os.open_keyboard(Field::Search);
            }
            _ => {}
        }
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.potret_app();
    }
}

#[cfg(test)]
impl MiniOs {
    /// All apps dengan daftar mockup.
    pub(super) fn potret_app(&mut self) {
        self.active_app = None;
        self.in_apps = true;
        self.pager.set_immediate(1.0);
        self.simpanan::<Keadaan>().contoh = vec![
            ("Calculator", MiniIcon::Calculator, 4),
            ("Calendar", MiniIcon::Calendar, 11),
            ("Camera", MiniIcon::Camera, 7),
            ("Clock", MiniIcon::Clock, 6),
            ("Contacts", MiniIcon::Users, 2),
            ("Files", MiniIcon::Files, 9),
            ("Memory", MiniIcon::Memory, 2),
            ("Music", MiniIcon::Media, 38),
            ("Notes", MiniIcon::Notes, 16),
            ("Phone", MiniIcon::Phone, 41),
            ("Photos", MiniIcon::Photos, 23),
            ("Settings", MiniIcon::Settings, 5),
            ("Tasks", MiniIcon::Tasks, 8),
            ("Water", MiniIcon::Water, 1),
            ("Weather", MiniIcon::Weather, 3),
        ];
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    fn buka(nama: &str) -> Hp {
        let mut hp = Hp::baru(nama);
        hp.os.dispatch(MiniAction::GoHome);
        hp.diam();
        hp.geser((600, 700), (150, 700));
        assert!(hp.os.in_apps);
        hp
    }

    fn ketuk(hp: &mut Hp, aksi: MiniAction) {
        let (x, y) = hp.os.debug_find(aksi).unwrap_or_else(|| panic!("{aksi:?} tidak ada"));
        hp.geser((x, y), (x, y));
    }

    #[test]
    fn cari_app_lalu_buka() {
        let mut hp = buka("allapps-cari");
        ketuk(&mut hp, MiniAction::Layar("allapps", Aksi::Allapps(A::Cari)));
        assert_eq!(hp.os.kb_field, Some(Field::Search));
        for c in "cal".chars() {
            hp.os.press_key(crate::mini::keyboard::Key::Char(c));
        }
        hp.diam();
        let nama: Vec<String> = hp.os.baris_app().into_iter().map(|b| b.nama).collect();
        assert_eq!(nama[..2], ["Calculator", "Calendar"]);
        ketuk(&mut hp, MiniAction::OpenApp(MiniAppId::Calendar));
        assert_eq!((hp.os.active_app, hp.os.kb_field), (Some(MiniAppId::Calendar), None));
        assert!(hp.os.cmd_query.is_empty(), "saringan tidak tertinggal");
    }

    #[test]
    fn waktu_layar_tercatat_dan_mengurutkan() {
        let mut hp = buka("allapps-pakai");
        hp.os.active_app = Some(MiniAppId::Notes);
        for _ in 0..180 {
            hp.os.catat_pakai();
        }
        hp.os.active_app = None;
        hp.diam();
        ketuk(&mut hp, MiniAction::Layar("allapps", Aksi::Allapps(A::Urut)));
        let pertama = hp.os.baris_app().remove(0);
        assert_eq!((pertama.nama.as_str(), pertama.menit), ("Notes", 3));
        // hari berganti: mulai dari nol
        hp.os.prefs.kv.insert(PAKAI_HARI.into(), "0".into());
        hp.os.catat_pakai();
        assert_eq!(hp.os.menit_pakai("Notes"), 0);
    }
}
