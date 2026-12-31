//! Phone, tab dialpad: ketikan dicocokkan dengan nomor atau ejaan nama.
use super::{Aksi, Jembatan};
use crate::apps::layar::{phone, PhoneAksi as A};
use crate::apps::phone as logika;
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Phone) && os.app_pivot == 0
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let data = logika::data_dial(&os.kontak(), &os.phone_num);
        os.pasang(bb, phone(&data), (0.0, 1.0), Aksi::Phone);
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Phone(a) = aksi else { return };
        match a {
            A::Angka(i) => os.dispatch(MiniAction::PhoneKey(logika::TOMBOL[i as usize % 12])),
            A::Hapus => os.dispatch(MiniAction::PhoneDelete),
            A::Orang(i) => {
                if let Some(k) = os.prefs.contacts.get(i as usize) {
                    os.phone_num = logika::angka(&k.1);
                }
            }
            A::Simpan => os.kontak_baru(os.phone_num.clone()),
            A::Telepon => os.dispatch(MiniAction::PhoneCall),
            A::Tab(i) => os.dispatch(MiniAction::SetPivot(i as usize)),
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.dispatch(MiniAction::OpenApp(MiniAppId::Phone));
        os.phone_num.clear();
        super::contacts::contoh(os);
    }
}

#[cfg(test)]
mod uji {
    use super::{Aksi, A};
    use crate::apps::layar::{BicaraAksi as B, ContactsAksi as C, FormulirAksi as F, PersonAksi as P_, RecentAksi as R};
    use crate::mini::kadar_tests::Hp;
    use crate::mini::keyboard::Key;
    use crate::mini::state::{MiniAction, MiniAppId};

    #[test]
    fn telepon_simpan_buka_riwayat() {
        let mut hp = Hp::baru("phone");
        hp.os.prefs.contacts.clear();
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Phone));
        hp.diam();
        for i in [0, 8, 10] {
            hp.ketuk(Aksi::Phone(A::Angka(i)));
        }
        hp.ketuk(Aksi::Phone(A::Hapus));
        assert_eq!(hp.os.phone_num, "19");
        hp.ketuk(Aksi::Phone(A::Simpan));
        hp.ketuk(Aksi::Formulir(F::Isi(0)));
        for c in ['I', 'b', 'u'] {
            hp.os.press_key(Key::Char(c));
        }
        hp.os.close_keyboard();
        hp.diam();
        hp.ketuk(Aksi::Formulir(F::Simpan));
        assert_eq!(hp.os.prefs.contacts, [("Ibu".to_string(), "19".to_string())]);

        hp.ketuk(Aksi::Phone(A::Telepon));
        hp.ketuk(Aksi::Bicara(B::Akhiri));
        assert_eq!(hp.os.app_pivot, 1, "sesudah menelepon tampil riwayat");
        hp.ketuk(Aksi::Recent(R::Buka(0)));
        assert_eq!(hp.os.app_pivot, 3);
        hp.ketuk(Aksi::Person(P_::Suka));
        assert!(hp.os.kontak()[0].suka);
        hp.ketuk(Aksi::Person(P_::Kembali));
        hp.ketuk(Aksi::Recent(R::Tab(2)));
        hp.ketuk(Aksi::Contacts(C::Orang(0)));
        assert_eq!(hp.os.app_pivot, 3);
    }
}
