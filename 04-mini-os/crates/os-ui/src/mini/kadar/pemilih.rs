//! Pemilih waktu dan tanggal: dua kolom yang ditarik, atau satu bulan. Dibuka lewat `os.pilih_waktu`.
use super::{Aksi, Jembatan};
use crate::apps::calendar::BULAN;
use crate::apps::layar::{pemilih, PemilihAksi as A, PemilihData, PemilihHari, PemilihKosong, PemilihNama};
use crate::apps::photos::jumlah_hari;
use crate::canvas::Backbuffer;
use crate::mini::system::days_from_civil;
use crate::mini::MiniOs;

pub(super) struct L;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(in crate::mini) struct Waktu {
    pub jam: u32,
    pub menit: u32,
    pub tahun: i64,
    pub bulan: u32,
    pub hari: u32,
}

#[derive(Default)]
struct Pemilih {
    w: Waktu,
    tanggal: bool,
    /// Kolom yang ditarik dan nilainya saat jari turun.
    pegang: Option<(u32, u32)>,
    pasang: Option<fn(&mut MiniOs, Waktu)>,
}

impl MiniOs {
    /// Buka pemilih mulai dari `w`; `pasang` dipanggil dengan pilihannya.
    #[allow(dead_code)] // di prototype pun belum ada tombol yang membukanya
    pub(in crate::mini) fn pilih_waktu(&mut self, w: Waktu, tanggal: bool, pasang: fn(&mut MiniOs, Waktu)) {
        *self.simpanan::<Pemilih>() = Pemilih { w, tanggal, pegang: None, pasang: Some(pasang) };
        self.buka_layar("pemilih");
    }
}

fn data(p: &Pemilih) -> PemilihData {
    let w = p.w;
    // Senin di kolom pertama; 1 Januari 1970 hari Kamis
    let lompat = (days_from_civil(w.tahun, w.bulan, 1) + 3).rem_euclid(7);
    let bulan = BULAN[(w.bulan.clamp(1, 12) - 1) as usize];
    PemilihData {
        judul: if p.tanggal { "Pick a day" } else { "Pick a time" }.into(),
        sub: if p.tanggal { format!("{bulan} {}", w.tahun) } else { "Drag each side".into() },
        jam: !p.tanggal,
        tanggal: p.tanggal,
        isi0: w.jam as f32 / 23.0,
        isi1: w.menit as f32 / 59.0,
        angka0: format!("{:02}", w.jam),
        angka1: format!("{:02}", w.menit),
        nama: "MTWTFSS".chars().map(|c| PemilihNama { t: c.into() }).collect(),
        kosong: (0..lompat).map(|_| PemilihKosong {}).collect(),
        hari: (1..=jumlah_hari(w.tahun, w.bulan)).map(|n| PemilihHari { n: n as f32, t: n.to_string(), pilih: n == w.hari }).collect(),
        tombol: if p.tanggal { format!("Set {} {}", &bulan[..3], w.hari) } else { format!("Set {:02}:{:02}", w.jam, w.menit) },
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.di_atas("pemilih")
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let d = data(os.simpanan::<Pemilih>());
        os.pasang(bb, pemilih(&d), (0.0, 1.0), Aksi::Pemilih);
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        let p = os.simpanan::<Pemilih>();
        p.pegang = match aksi {
            Some(Aksi::Pemilih(A::Geser(i))) => Some((i, if i == 0 { p.w.jam } else { p.w.menit })),
            _ => None,
        };
    }
    fn geser(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32, _dx: i32, dy: i32) -> bool {
        let dy = dy as f32 * super::TINGGI_DESAIN / os.height as f32;
        let p = os.simpanan::<Pemilih>();
        let Some((i, awal)) = p.pegang else { return false };
        // mockup: 10 px tiap jam, 5 px tiap menit
        let (langkah, maks) = if i == 0 { (10.0, 23.0) } else { (5.0, 59.0) };
        let nilai = (awal as f32 - dy / langkah).round().clamp(0.0, maks) as u32;
        *(if i == 0 { &mut p.w.jam } else { &mut p.w.menit }) = nilai;
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Pemilih(a) = aksi else { return };
        match a {
            A::Tab(i) => os.simpanan::<Pemilih>().tanggal = i == 1,
            A::Hari(n) => os.simpanan::<Pemilih>().w.hari = n,
            A::Geser(_) => {}
            A::Batal => os.tutup_layar("pemilih"),
            A::Pasang => {
                os.tutup_layar("pemilih");
                let p = os.simpanan::<Pemilih>();
                if let (Some(f), w) = (p.pasang, p.w) {
                    f(os, w);
                }
            }
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.locked = false;
        os.pilih_waktu(Waktu { jam: 6, menit: 30, tahun: 2026, bulan: 12, hari: 24 }, keadaan == "tanggal", |_, _| {});
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn jam_ditarik_dan_tanggal_dipilih() {
        let mut hp = Hp::baru("pemilih");
        hp.os.pilih_waktu(Waktu { jam: 6, menit: 30, tahun: 2026, bulan: 12, hari: 24 }, false, |os, w| os.show_toast(format!("{}:{} {}", w.jam, w.menit, w.hari)));
        hp.diam();
        let (x, y) = hp.os.debug_kadar(Aksi::Pemilih(A::Geser(0))).unwrap();
        hp.geser((x, y), (x, y - 100));
        assert_eq!(hp.os.simpanan::<Pemilih>().w.jam, 11);
        hp.ketuk(Aksi::Pemilih(A::Tab(1)));
        hp.ketuk(Aksi::Pemilih(A::Hari(9)));
        hp.ketuk(Aksi::Pemilih(A::Pasang));
        assert!(!hp.os.di_atas("pemilih"));
        assert_eq!(hp.os.toast.as_ref().map(|t| t.0.as_str()), Some("11:30 9"));
    }
}

#[cfg(test)]
#[test]
fn hari_dan_tanggal_bolak_balik() {
    for n in [-1, 0, 59, 19_782, 20_788, 47_540] {
        let (y, m, d) = crate::mini::system::civil_from_days(n);
        assert_eq!(days_from_civil(y, m, d), n);
    }
}
