//! Menu mengambang: tahan app di All apps (barisnya ikut tersorot).
//! Keadaannya `ModalKind::App`; berkas ini menggambar dan memasang kotak sentuh.
use mini_ui_kit::components::HitRect;
use mini_ui_kit::MiniIcon;
use mini_view::{Keadaan, SKALA};

use super::Jembatan;
use crate::apps::layar::{menu, MenuAksi as A, MenuButir, MenuData};
use crate::canvas::Backbuffer;
use crate::mini::modal::{pilihan, Items, ModalKind};
use crate::mini::state::{MiniAction, SettingsPage};
use crate::mini::MiniOs;

pub(super) struct L;

impl MiniOs {
    /// Buka menu untuk baris ke-`n` di All apps.
    pub(in crate::mini) fn menu_app(&mut self, n: usize) {
        let Some(baris) = self.baris_app().into_iter().nth(n) else { return };
        let semat = match baris.aksi {
            MiniAction::OpenApp(app) if self.tiles.iter().any(|t| t.app == app) => pilihan(MiniIcon::PinOff, "Unpin from Start", MiniAction::Unpin(app)),
            MiniAction::OpenApp(app) => pilihan(MiniIcon::Pin, "Pin to Start", MiniAction::Pin(app)),
            _ => pilihan(MiniIcon::Pin, "Pin to Start", MiniAction::Belum("Pinning Android apps")),
        };
        let info = match baris.aksi {
            MiniAction::AndroidLaunch(_) => MiniAction::Settings(SettingsPage::Android),
            _ => MiniAction::Belum("App info"),
        };
        let items = vec![
            pilihan(MiniIcon::ExternalLink, "Open", baris.aksi),
            semat,
            pilihan(MiniIcon::Info, "App info", info),
            pilihan(MiniIcon::Trash, "Uninstall", MiniAction::Belum("Uninstall")),
        ];
        self.open_modal(ModalKind::App { baris: n, items });
    }

    /// `false` bila modal ini bukan menu.
    pub(in crate::mini) fn render_menu(&mut self, bb: &mut Backbuffer, kind: &ModalKind, p: f32) -> bool {
        let (lebar, tinggi) = (self.width as f32 / SKALA, self.height as f32 / SKALA);
        let mut data = MenuData {
            ada_sorot: false,
            sorot_y: 0.0,
            sorot_nama: String::new(),
            sorot_ikon: MiniIcon::Grid,
            sorot_ada_ikon: true,
            sorot_isi: 0.0,
            sorot_sub: String::new(),
            menu_x: 0.0,
            menu_y: 0.0,
            butir: Vec::new(),
        };
        let (x, y, items): (f32, f32, &Items) = match kind {
            ModalKind::App { baris, items } => {
                let semua = self.baris_app();
                let maks = semua.iter().map(|b| b.menit).max().unwrap_or(0).max(1) as f32;
                // baris yang ditahan tetap di tempatnya, menu di bawahnya atau di atasnya bila tidak muat
                let y = (96.0 + *baris as f32 * 52.0 - self.apps_scroll as f32 / SKALA).clamp(96.0, tinggi - 150.0);
                if let Some(b) = semua.get(*baris) {
                    data.ada_sorot = true;
                    data.sorot_y = y / tinggi;
                    data.sorot_nama = b.nama.clone();
                    data.sorot_ikon = b.ikon;
                    data.sorot_isi = b.menit as f32 / maks;
                    data.sorot_sub = format!("{} min", b.menit);
                }
                (56.0, if y > tinggi / 2.0 - 20.0 { y - 204.0 } else { y + 56.0 }, items)
            }
            _ => return false,
        };
        data.menu_x = x / lebar;
        data.menu_y = y / tinggi;
        data.butir = items.iter().enumerate().map(|(i, b)| MenuButir { i: i as f32, ikon: b.ikon, nama: b.nama.clone() }).collect();

        let tema = self.tema();
        let susunan = mini_view::susun(menu(&data), lebar, tinggi, &mut self.kadar_huruf);
        susunan.gambar(bb, &mut self.kadar_huruf, &mut self.icons, &tema, &Keadaan { ditekan: None, geser: ((1.0 - p) * 60.0, p), waktu: 0.0 });
        self.hits.extend(susunan.tombol().map(|(a, k)| {
            let aksi = match a {
                A::Pilih(i) => MiniAction::ModalItem(i as usize),
                A::Tutup => MiniAction::ModalClose,
                A::Diam => MiniAction::Diam,
            };
            HitRect::new(k.0, k.1, k.2, k.3, aksi)
        }));
        true
    }
}

impl Jembatan for L {
    fn aktif(&self, _os: &MiniOs) -> bool {
        false
    }

    fn gambar(&self, _os: &mut MiniOs, _bb: &mut Backbuffer) {}

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.potret_app();
        os.menu_app(2);
    }
}
