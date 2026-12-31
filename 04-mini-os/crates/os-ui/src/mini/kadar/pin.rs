use mini_ui_kit::components::PinKey;
use mini_ui_kit::MiniIcon;

use super::{Aksi, Jembatan};
use crate::apps::layar::{pin, PinAksi as A, PinData};
use crate::canvas::Backbuffer;
use crate::mini::pin::Tampilan;
use crate::mini::MiniOs;

pub(super) struct L;

fn data(t: Tampilan) -> PinData {
    let ada = |i| i < t.kotak;
    let warna = |i| if i < t.terisi { 100.0 } else { 22.0 };
    PinData {
        ikon: if t.baru { MiniIcon::Key } else { MiniIcon::Lock },
        judul: t.judul.into(),
        pesan: t.pesan,
        // latar terisi setinggi angka yang sudah dimasukkan, sampai tepi atas tombol
        tinggi: t.terisi as f32 / t.kotak as f32 * 262.0,
        pudar: 34.0,
        ada0: ada(0), warna0: warna(0),
        ada1: ada(1), warna1: warna(1),
        ada2: ada(2), warna2: warna(2),
        ada3: ada(3), warna3: warna(3),
        ada4: ada(4), warna4: warna(4),
        ada5: ada(5), warna5: warna(5),
        bisa_kembali: t.bisa_kembali,
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.pin.is_some()
    }
    fn lapisan(&self) -> u8 {
        1
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let Some(t) = os.pin_tampilan() else { return };
        // selagi keypad terbuka, hanya keypad yang bisa disentuh
        os.hits.clear();
        os.sliders.clear();
        os.notes.rects.clear();
        os.pasang(bb, pin(&data(t)), (0.0, 1.0), Aksi::Pin);
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let tombol = match aksi {
            Aksi::Pin(A::Angka(d)) => PinKey::Digit(d as u8),
            Aksi::Pin(A::Hapus) => PinKey::Delete,
            Aksi::Pin(A::Batal) => PinKey::Cancel,
            _ => return,
        };
        os.pin_key(tombol);
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        os.pin = None;
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        if keadaan == "baru" {
            return os.open_pin(crate::mini::pin::PinMode::New);
        }
        os.locked = true;
        os.prefs.lock_pin = Some(crate::mini::pin::PinHash::new("123456"));
        os.open_pin(crate::mini::pin::PinMode::Unlock);
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn pin_angka_hapus_batal_dan_buka_kunci() {
        let mut hp = Hp::baru("pin");
        hp.os.locked = true;
        hp.os.prefs.lock_pin = Some(crate::mini::pin::PinHash::new("123456"));
        hp.os.open_pin(crate::mini::pin::PinMode::Unlock);
        hp.diam();
        for d in [1, 2, 9] {
            hp.ketuk(Aksi::Pin(A::Angka(d)));
        }
        hp.ketuk(Aksi::Pin(A::Hapus));
        for d in [3, 4, 5, 6] {
            hp.ketuk(Aksi::Pin(A::Angka(d)));
        }
        assert!(!hp.os.locked && hp.os.pin.is_none());

        hp.os.open_pin(crate::mini::pin::PinMode::New);
        hp.diam();
        hp.ketuk(Aksi::Pin(A::Batal));
        assert!(hp.os.pin.is_none());
    }
}
