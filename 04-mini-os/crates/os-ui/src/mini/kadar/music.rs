//! Music: lagu mengisi layar dari kiri, digeser untuk pindah posisi. Belum ada suara.
use super::{Aksi, Jembatan};
use crate::apps::layar::{music, MusicAksi as A};
use crate::apps::musik::Musik;
use crate::canvas::Backbuffer;
use crate::mini::modal::pilihan;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;

pub(super) struct L;

/// Posisi lagu saat jari turun, dan gambar terakhir (piksel terisi, detik).
#[derive(Default)]
struct Pegang {
    awal: f32,
    gambar: (i32, i32),
}

impl MiniOs {
    fn lembar_lagu(&mut self, i: usize) {
        let Some(l) = self.simpanan::<Musik>().lagu.get(i).cloned() else { return };
        let main = |os: &mut MiniOs, i: u32| {
            let m = os.simpanan::<Musik>();
            m.mainkan(i as usize);
            if !m.jalan() {
                m.putar();
            }
        };
        let susul = |os: &mut MiniOs, i: u32| {
            os.simpanan::<Musik>().susulkan(i as usize);
            os.show_toast("Plays after this song");
        };
        let bagi = |os: &mut MiniOs, i: u32| {
            if let Some(l) = os.simpanan::<Musik>().lagu.get(i as usize).cloned() {
                os.bagikan("Share song", format!("{}, {}", l.judul, l.artis));
            }
        };
        let n = i as u32;
        self.tanya(l.judul, l.artis, vec![
            pilihan(MiniIcon::Play, "Play now", MiniAction::Fungsi(main, n)),
            pilihan(MiniIcon::Playlist, "Play next", MiniAction::Fungsi(susul, n)),
            pilihan(MiniIcon::Share, "Share", MiniAction::Fungsi(bagi, n)),
        ]);
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Media)
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let dir = os.photo_dir().with_file_name("music");
        let m = os.simpanan::<Musik>();
        m.muat(dir);
        m.terima();
        m.langkah();
        let d = m.data();
        os.pasang(bb, music(&d), (0.0, 1.0), Aksi::Music);
    }
    fn turun(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32) {
        let awal = os.simpanan::<Musik>().posisi();
        os.simpanan::<Pegang>().awal = awal;
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, dx: i32, _dy: i32) -> bool {
        let bagian = dx as f32 / os.width as f32;
        let awal = os.simpanan::<Pegang>().awal;
        let m = os.simpanan::<Musik>();
        let Some(detik) = m.kini().filter(|_| aksi.is_none() && !m.antrean).map(|l| l.detik as f32) else { return false };
        m.ke(awal + bagian * detik);
        true
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        if let Some(Aksi::Music(A::Pilih(i))) = os.ditahan(|a| matches!(a, Aksi::Music(A::Pilih(_)))) {
            os.lembar_lagu(i as usize);
            return true;
        }
        let lebar = os.width as f32;
        let m = os.simpanan::<Musik>();
        if m.terima() | m.langkah() {
            return true;
        }
        if !m.jalan() || m.antrean {
            return false;
        }
        // digambar ulang hanya bila isinya bergeser sepiksel atau detiknya berganti
        let pos = m.posisi();
        let kini = ((pos / m.kini().map_or(1, |l| l.detik.max(1)) as f32 * lebar) as i32, pos as i32);
        std::mem::replace(&mut os.simpanan::<Pegang>().gambar, kini) != kini
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Music(a) = aksi else { return };
        let m = os.simpanan::<Musik>();
        match a {
            A::Mundur => m.mundur(),
            A::Maju => m.maju(),
            A::Putar => m.putar(),
            A::Acak => m.acak ^= true,
            A::Ulang => m.ulang ^= true,
            A::Pilih(i) => m.mainkan(i as usize),
            A::Antre => {
                m.antrean ^= true;
                os.kadar_gulir = 0.0;
            }
        }
    }
    fn di_dalam(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Musik>().is_some_and(|m| m.antrean)
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        std::mem::take(&mut os.simpanan::<Musik>().antrean)
    }
    fn tutup(&self, os: &mut MiniOs) {
        os.simpanan::<Musik>().segarkan();
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.locked = false;
        os.active_app = Some(MiniAppId::Media);
        if keadaan == "kosong" {
            return;
        }
        let m = os.simpanan::<Musik>();
        m.contoh();
        m.ke(83.0);
        m.antrean = keadaan == "antrean";
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn putar_geser_dan_antrean() {
        let mut hp = Hp::baru("music");
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Media));
        hp.os.simpanan::<Musik>().contoh();
        hp.diam();
        hp.ketuk(Aksi::Music(A::Maju));
        hp.geser((200, 700), (560, 700));
        let m = hp.os.simpanan::<Musik>();
        assert_eq!(m.pilih, 1);
        assert!((m.posisi() - 93.5).abs() < 0.1, "setengah layar = setengah lagu");
        hp.ketuk(Aksi::Music(A::Antre));
        hp.ketuk(Aksi::Music(A::Acak));
        hp.ketuk(Aksi::Music(A::Pilih(3)));
        let m = hp.os.simpanan::<Musik>();
        assert!(m.acak && !m.antrean && m.kini().unwrap().judul == crate::apps::musik::contoh()[3].judul);
        hp.os.lembar_lagu(0);
        hp.os.dispatch(MiniAction::ModalItem(0));
        assert!(hp.os.simpanan::<Musik>().jalan());
        hp.ketuk(Aksi::Music(A::Antre));
        hp.os.dispatch(MiniAction::NavBack);
        assert!(!hp.os.simpanan::<Musik>().antrean && hp.os.active_app == Some(MiniAppId::Media));
    }
}
