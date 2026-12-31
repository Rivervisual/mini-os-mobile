//! Panggilan masuk: tarik ke atas untuk menjawab, tolak, atau tolak sambil membalas pesan.
use super::{Aksi, Jembatan};
use crate::apps::irama::Tarik;
use crate::apps::layar::{panggilan, PanggilanAksi as A, PanggilanData, PanggilanKata};
use crate::apps::riwayat::Jenis;
use crate::canvas::Backbuffer;
use crate::mini::modal::pilihan;
use crate::mini::state::MiniAction;
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

pub(super) struct L;

const BALASAN: [&str; 3] = ["I will call you back", "On my way", "In a meeting"];

#[derive(Default, Clone)]
struct Masuk {
    nomor: String,
    tarik: Tarik,
}

impl MiniOs {
    /// Telepon berdering. Dipanggil modem nanti; sekarang hanya uji yang memakainya.
    #[allow(dead_code)]
    pub(in crate::mini) fn telepon_masuk(&mut self, nomor: &str) {
        if self.screen_off {
            self.wake();
        }
        self.last_input = std::time::Instant::now();
        self.modal = None;
        *self.simpanan() = Masuk { nomor: nomor.into(), ..Default::default() };
        self.buka_layar("panggilan");
    }

    fn tolak_panggilan(&mut self) {
        let nomor = std::mem::take(&mut self.simpanan::<Masuk>().nomor);
        self.catat_panggilan(nomor, Jenis::Ditolak, 0);
        self.tutup_layar("panggilan");
    }

    fn jawab_panggilan(&mut self) {
        let nomor = std::mem::take(&mut self.simpanan::<Masuk>().nomor);
        self.tutup_layar("panggilan");
        self.mulai_bicara(nomor, Jenis::Masuk);
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.di_atas("panggilan")
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let m = os.simpanan::<Masuk>().clone();
        let nama = os.nama_nomor(&m.nomor).unwrap_or_else(|| "Unknown number".into());
        let data = PanggilanData {
            isi: m.tarik.kadar(),
            ket: "No modem yet".into(),
            kata: nama.split_whitespace().take(2).map(|t| PanggilanKata { t: t.into() }).collect(),
            nomor: m.nomor,
            ajakan: if m.tarik.penuh() { "Release to answer" } else { "Drag up to answer" }.into(),
        };
        os.pasang(bb, panggilan(&data), (0.0, 1.0), Aksi::Panggilan);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Masuk>().is_some_and(|m| m.tarik.kadar() > 0.0)
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, _dx: i32, dy: i32) -> bool {
        if aksi.is_some() {
            return false;
        }
        os.simpanan::<Masuk>().tarik.tarik(dy as f32 / SKALA);
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        let jawab = os.simpanan::<Masuk>().tarik.lepas();
        if jawab {
            os.jawab_panggilan();
        }
        jawab
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Panggilan(A::Tolak) => os.tolak_panggilan(),
            Aksi::Panggilan(A::Balas) => {
                let items = BALASAN
                    .iter()
                    .enumerate()
                    .map(|(i, t)| {
                        let kirim = MiniAction::Fungsi(
                            |os, i| {
                                let nomor = os.simpanan::<Masuk>().nomor.clone();
                                os.tolak_panggilan();
                                os.kirim_pesan(&nomor, BALASAN[i as usize]);
                            },
                            i as u32,
                        );
                        pilihan(MiniIcon::Messages, *t, kirim)
                    })
                    .collect();
                os.tanya("Decline and reply", "", items);
            }
            _ => {}
        }
    }
    /// Panggilan harus dijawab atau ditolak.
    fn kembali(&self, _os: &mut MiniOs) -> bool {
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.locked = false;
        os.prefs.contacts = vec![("Ayu Lestari".into(), "555 0142".into())];
        os.telepon_masuk("555 0142");
    }
}
