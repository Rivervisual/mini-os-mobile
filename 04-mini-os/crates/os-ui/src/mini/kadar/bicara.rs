//! Sedang menelepon: lama bicara, gelombang suara, dan tombol Mute, Speaker, Dialpad.
//! Belum ada modem, jadi layarnya jalan tanpa suara dan mengatakannya.
use std::f32::consts::PI;
use std::time::Instant;

use super::{Aksi, Jembatan};
use crate::apps::layar::{bicara, BicaraAksi as A, BicaraData, BicaraSuara};
use crate::apps::riwayat::{self, Jenis, Panggilan};
use crate::canvas::Backbuffer;
use crate::mini::system::epoch_secs;
use crate::mini::MiniOs;

pub(super) struct L;

#[derive(Default, Clone)]
struct Bicara {
    nomor: String,
    keluar: bool,
    mulai: Option<Instant>,
    /// Mute, Speaker, Dialpad.
    tombol: [bool; 3],
}

fn angka(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

impl MiniOs {
    pub(in crate::mini) fn riwayat(&self) -> Vec<Panggilan> {
        riwayat::baca(self.prefs.kv.get("phone.riwayat"))
    }

    pub(in crate::mini) fn catat_panggilan(&mut self, nomor: String, jenis: Jenis, menit: u32) {
        let mut daftar = self.riwayat();
        daftar.insert(0, Panggilan { nomor, jenis, menit, waktu: epoch_secs() });
        self.prefs.kv.insert("phone.riwayat".into(), riwayat::tulis(&daftar));
    }

    pub(in crate::mini) fn nama_nomor(&self, nomor: &str) -> Option<String> {
        self.prefs.contacts.iter().find(|k| angka(&k.1) == angka(nomor)).map(|k| k.0.clone())
    }

    pub(in crate::mini) fn mulai_bicara(&mut self, nomor: String, jenis: Jenis) {
        *self.simpanan() = Bicara { nomor, keluar: jenis == Jenis::Keluar, mulai: Some(Instant::now()), tombol: [false; 3] };
        self.buka_layar("bicara");
    }

    fn akhiri_bicara(&mut self) {
        let b = std::mem::take(self.simpanan::<Bicara>());
        let menit = b.mulai.map_or(1, |t| (t.elapsed().as_secs_f32() / 60.0).round().max(1.0) as u32);
        self.catat_panggilan(b.nomor, if b.keluar { Jenis::Keluar } else { Jenis::Masuk }, menit);
        self.phone_num.clear();
        self.tutup_layar("bicara");
        if self.active_app == Some(crate::mini::state::MiniAppId::Phone) {
            self.app_pivot = 1;
        }
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.di_atas("bicara")
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let b = os.simpanan::<Bicara>().clone();
        let nama = os.nama_nomor(&b.nomor).unwrap_or_else(|| b.nomor.clone());
        let t = b.mulai.map_or(0.0, |t| t.elapsed().as_secs_f32());
        let suara = |i: usize| {
            let i = i as f32;
            if b.tombol[0] {
                return 3.0;
            }
            4.0 + 110.0 * ((i * 0.7 + t * 3.1).sin() * (i * 0.21 - t * 1.7).sin()).abs() * (i / 44.0 * PI).sin()
        };
        let data = BicaraData {
            huruf: nama.chars().next().map_or(String::new(), |c| c.to_uppercase().collect()),
            nama: nama.split_whitespace().next().filter(|_| nama != b.nomor).unwrap_or(&nama).to_string(),
            lama: format!("{:02}:{:02}", t as u32 / 60, t as u32 % 60),
            suara: (0..45).map(|i| BicaraSuara { t: suara(i) }).collect(),
            bisu: b.tombol[0],
            keras: b.tombol[1],
            tuts: b.tombol[2],
        };
        os.pasang(bb, bicara(&data), (0.0, 1.0), Aksi::Bicara);
    }
    fn bergerak(&self, _os: &MiniOs) -> bool {
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let i = match aksi {
            Aksi::Bicara(A::Bisu) => 0,
            Aksi::Bicara(A::Keras) => 1,
            Aksi::Bicara(A::Tuts) => 2,
            Aksi::Bicara(A::Akhiri) => return os.akhiri_bicara(),
            _ => return,
        };
        os.simpanan::<Bicara>().tombol[i] ^= true;
    }
    /// Kembali tidak memutus panggilan.
    fn kembali(&self, _os: &mut MiniOs) -> bool {
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.prefs.contacts = vec![("Ibu".into(), "555 0101".into())];
        os.mulai_bicara("5550101".into(), Jenis::Keluar);
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::apps::layar::PanggilanAksi as M;
    use crate::mini::kadar_tests::Hp;
    use crate::mini::state::MiniAction;

    #[test]
    fn telepon_masuk_dijawab_ditolak_dan_tercatat() {
        let mut hp = Hp::baru("panggilan");
        hp.os.prefs.contacts = vec![("Ayu Lestari".into(), "555 0142".into())];
        hp.os.telepon_masuk("5550142");
        hp.os.render(&mut hp.bb);
        hp.ketuk(Aksi::Panggilan(M::Tolak));
        assert!(hp.os.kadar_tumpuk.is_empty());
        hp.os.telepon_masuk("5550142");
        hp.os.render(&mut hp.bb);
        hp.geser((360, 1000), (360, 300));
        assert!(hp.os.di_atas("bicara"));
        hp.ketuk(Aksi::Bicara(A::Bisu));
        hp.os.dispatch(MiniAction::GoHome);
        assert!(hp.os.di_atas("bicara"), "Home tidak memutus panggilan");
        hp.os.render(&mut hp.bb);
        hp.ketuk(Aksi::Bicara(A::Akhiri));
        let r = hp.os.riwayat();
        assert_eq!((r[0].jenis, r[0].menit, r[1].jenis), (Jenis::Masuk, 1, Jenis::Ditolak));
    }
}
