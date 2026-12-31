//! Satu kontak: nama besar, menit bicara delapan minggu, telepon, pesan, ubah, bagikan.
use super::{Aksi, Jembatan};
use crate::apps::layar::{person, PersonAksi as A};
use crate::apps::phone::{self as logika, Tambahan};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::system::epoch_secs;
use crate::mini::MiniOs;

pub(super) struct L;

/// (urutan di `prefs.contacts`, tab asal di Phone).
#[derive(Default)]
pub(super) struct Orang(pub usize, usize);

pub(super) fn buka_orang(os: &mut MiniOs, indeks: usize) {
    let asal = os.app_pivot;
    os.close_keyboard();
    *os.simpanan() = Orang(indeks, asal);
    os.dispatch(MiniAction::SetPivot(3));
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        matches!(os.active_app, Some(MiniAppId::Phone | MiniAppId::Contacts)) && os.app_pivot == 3
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let i = os.simpanan::<Orang>().0;
        let k = os.kontak().into_iter().find(|k| k.i == i).unwrap_or_else(|| logika::Kontak { nama: "No contact".into(), ..Default::default() });
        let x = Tambahan::baca(&os.prefs.kv, &k.nama);
        let data = logika::data_orang(&k, &x, &os.riwayat(), epoch_secs());
        os.pasang(bb, person(&data), (0.0, 1.0), Aksi::Person);
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Person(a) = aksi else { return };
        let i = os.simpanan::<Orang>().0;
        match a {
            A::Kembali => drop(self.kembali(os)),
            A::Suka => os.suka_kontak(i),
            A::Telepon => os.telepon_kontak(i),
            A::Pesan => os.pesan_kontak(i),
            A::Ubah => os.ubah_kontak(i),
            A::Bagi => {
                if let Some((nama, nomor)) = os.prefs.contacts.get(i).cloned() {
                    os.bagikan("Share contact", format!("{nama}\n{nomor}"));
                }
            }
        }
    }
    fn di_dalam(&self, _os: &MiniOs) -> bool {
        true
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        let asal = os.simpanan::<Orang>().1;
        os.dispatch(MiniAction::SetPivot(asal));
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        super::contacts::L.potret(os, "telepon");
        // menit per minggu seperti di mockup
        let r: Vec<_> = [3, 9, 4, 14, 6, 2, 11, 21]
            .into_iter()
            .enumerate()
            .map(|(i, menit)| crate::apps::riwayat::Panggilan {
                nomor: "555 0142".into(), jenis: crate::apps::riwayat::Jenis::Masuk, menit, waktu: epoch_secs() - (7 - i as u64) * 7 * 86_400,
            })
            .collect();
        os.prefs.kv.insert("phone.riwayat".into(), crate::apps::riwayat::tulis(&r));
        buka_orang(os, 0);
    }
}
