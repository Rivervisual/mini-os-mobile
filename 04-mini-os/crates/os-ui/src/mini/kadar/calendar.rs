use super::{Aksi, Jembatan};
use crate::apps::calendar as logika;
use crate::apps::layar::{calendar, CalendarAksi as A};
use super::formulir::{Formulir, Jenis, Kolom};
use crate::canvas::Backbuffer;
use crate::mini::modal::pilihan;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;

/// Tanggal yang sedang dipilih: (tahun, bulan, hari).
pub(super) fn terpilih(os: &MiniOs) -> (i64, u32, u32) {
    let hari_ini = os.today();
    let (tahun, bulan, _, jumlah) = crate::mini::screens::month_of(hari_ini, os.system.month_offset);
    let hari = match os.system.day {
        0 if os.system.month_offset == 0 => hari_ini.2,
        0 => 1,
        d => d.min(jumlah),
    };
    (tahun, bulan, hari)
}

pub(super) struct L;

/// Acara yang sedang diganti namanya.
#[derive(Default)]
struct Ganti(usize);

/// Tahan atau ketuk satu acara (`hold:ev` di mockup).
fn lembar_acara(os: &mut MiniOs, i: usize) {
    let Some(a) = logika::acara(&os.prefs.kv, terpilih(os)).into_iter().nth(i) else { return };
    let jam = |os: &mut MiniOs, i: u32| {
        let i = i as usize;
        if let Some(a) = logika::acara(&os.prefs.kv, terpilih(os)).get(i) {
            *os.simpanan::<logika::Draf>() = logika::Draf { indeks: Some(i), mulai: a.mulai, lama: a.lama };
            os.dispatch(MiniAction::SetPivot(1));
        }
    };
    let hapus = |os: &mut MiniOs, i: u32| {
        let hari = terpilih(os);
        let semula = logika::acara(&os.prefs.kv, hari);
        let mut kini = semula.clone();
        kini.remove(i as usize);
        logika::tulis(&mut os.prefs.kv, hari, kini);
        os.urungkan("Event deleted", move |os| logika::tulis(&mut os.prefs.kv, hari, semula));
    };
    let n = i as u32;
    let judul = if a.judul.is_empty() { "Event".to_string() } else { a.judul.clone() };
    os.tanya(judul, a.rentang(), vec![
        pilihan(MiniIcon::Clock, "Change time", MiniAction::Fungsi(jam, n)),
        pilihan(MiniIcon::Edit, "Rename", MiniAction::Fungsi(|os, i| ganti_nama(os, i as usize), n)),
        pilihan(MiniIcon::Trash, "Delete", MiniAction::Fungsi(hapus, n)),
    ]);
}

fn ganti_nama(os: &mut MiniOs, i: usize) {
    let Some(a) = logika::acara(&os.prefs.kv, terpilih(os)).into_iter().nth(i) else { return };
    os.simpanan::<Ganti>().0 = i;
    os.isi_formulir(Formulir::baru("Rename event", vec![Kolom { label: "Title", isi: a.judul, jenis: Jenis::Teks }], |os, f| {
        let (i, hari) = (os.simpanan::<Ganti>().0, terpilih(os));
        let mut semua = logika::acara(&os.prefs.kv, hari);
        if let Some(a) = semua.get_mut(i) {
            a.judul = f.kolom[0].isi.trim().to_string();
            logika::tulis(&mut os.prefs.kv, hari, semua);
        }
    }));
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Calendar) && os.app_pivot == 0
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let hari_ini = os.today();
        let bulan = crate::mini::screens::month_of(hari_ini, os.system.month_offset);
        let data = logika::data_bulan(&os.prefs.kv, bulan, terpilih(os).2, hari_ini);
        os.pasang(bb, calendar(&data), (0.0, 1.0), Aksi::Calendar);
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Calendar(a) = aksi else { return };
        match a {
            A::Hari(n) => os.system.day = n,
            A::Mundur | A::Maju => {
                os.system.month_offset += if a == A::Maju { 1 } else { -1 };
                os.system.day = 0;
            }
            A::Baru => {
                *os.simpanan::<logika::Draf>() = Default::default();
                os.dispatch(MiniAction::SetPivot(1));
            }
            A::Acara(i) => lembar_acara(os, i as usize),
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        siapkan_potret(os);
    }
}

/// Keadaan mockup: 24 Desember 2026. Jam uji digeser lewat zona waktu.
#[cfg(any(test, feature = "contoh"))]
pub(super) fn siapkan_potret(os: &mut MiniOs) {
    os.dispatch(MiniAction::OpenApp(MiniAppId::Calendar));
    // hari ke-20811 sejak 1970 = 24 Desember 2026
    let kini = (crate::mini::system::epoch_secs() / 86_400) as i32;
    os.prefs.tz_hours = (20_811 - kini) * 24;
    assert_eq!(os.today(), (2026, 12, 24));
    os.prefs.kv.retain(|k, _| !k.starts_with("calendar."));
    for (hari, mulai, lama, judul) in [
        (3, 9.0, 2.0, "Sprint review"), (8, 13.0, 1.0, "Dentist"), (10, 8.0, 3.0, "Workshop"), (10, 14.0, 3.0, "Workshop"),
        (15, 10.0, 1.0, "Call with Ayu"), (17, 9.0, 4.0, "Site visit"), (22, 9.0, 2.0, "Planning"), (22, 13.0, 2.0, "Design"),
        (22, 16.0, 2.0, "Review"), (24, 9.0, 1.5, "Stand-up and mail"), (24, 13.0, 2.0, "Flash test on phone"),
        (24, 19.0, 2.0, "Dinner with Ibu"), (25, 8.0, 8.0, "Family day"), (29, 10.0, 2.0, "Year review"), (31, 20.0, 4.0, "New Year’s Eve"),
    ] {
        logika::Draf { indeks: None, mulai, lama }.simpan(&mut os.prefs.kv, (2026, 12, hari), judul);
    }
}

#[cfg(test)]
mod uji {
    use super::{terpilih, Aksi, A};
    use crate::apps::calendar::{acara, Acara};
    use crate::apps::layar::{EventAksi as E, FormulirAksi as F};
    use crate::mini::keyboard::Key;
    use crate::mini::kadar_tests::Hp;
    use crate::mini::state::{MiniAction, MiniAppId};

    #[test]
    fn acara_dari_sentuhan() {
        let mut hp = Hp::baru("calendar");
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Calendar));
        hp.diam();
        hp.ketuk(Aksi::Calendar(A::Maju));
        hp.ketuk(Aksi::Calendar(A::Hari(9)));
        let hari = terpilih(&hp.os);
        assert_eq!(hari.2, 9);
        hp.ketuk(Aksi::Calendar(A::Baru));
        // blok turun 50 px CSS = 2 jam, tepi bawah turun 25 px CSS = +1 jam
        let (x, y) = hp.os.debug_kadar(Aksi::Event(E::Blok)).unwrap();
        // tepi atas blok: bagian bawahnya tertutup gagang, sama seperti mockup
        hp.geser((x, y - 16), (x, y + 84));
        let (x, y) = hp.os.debug_kadar(Aksi::Event(E::Gagang)).unwrap();
        hp.geser((x, y), (x, y + 50));
        hp.ketuk(Aksi::Event(E::Simpan));
        isi_judul(&mut hp, "Rapat");
        assert_eq!(acara(&hp.os.prefs.kv, hari), [Acara::baru(15.0, 2.0, "Rapat")]);
        // ganti nama, ubah jam, lalu hapus dan urungkan
        hp.ketuk(Aksi::Calendar(A::Acara(0)));
        hp.os.dispatch(MiniAction::ModalItem(1));
        hp.diam();
        isi_judul(&mut hp, "x");
        assert_eq!(acara(&hp.os.prefs.kv, hari)[0].judul, "Rapatx");
        hp.ketuk(Aksi::Calendar(A::Acara(0)));
        hp.os.dispatch(MiniAction::ModalItem(0));
        hp.diam();
        hp.ketuk(Aksi::Event(E::Simpan));
        assert_eq!((hp.os.app_pivot, acara(&hp.os.prefs.kv, hari).len()), (0, 1));
        hp.ketuk(Aksi::Calendar(A::Acara(0)));
        hp.os.dispatch(MiniAction::ModalItem(2));
        assert!(acara(&hp.os.prefs.kv, hari).is_empty());
        hp.os.dispatch(MiniAction::Undo);
        assert_eq!(acara(&hp.os.prefs.kv, hari).len(), 1);
        hp.diam();
        // kembali dari layar acara tidak menyimpan
        hp.ketuk(Aksi::Calendar(A::Baru));
        hp.os.dispatch(MiniAction::NavBack);
        hp.diam();
        assert_eq!((hp.os.app_pivot, acara(&hp.os.prefs.kv, hari).len()), (0, 1));
    }

    fn isi_judul(hp: &mut Hp, teks: &str) {
        hp.ketuk(Aksi::Formulir(F::Isi(0)));
        for c in teks.chars() {
            hp.os.press_key(Key::Char(c));
        }
        hp.os.close_keyboard();
        hp.diam();
        hp.ketuk(Aksi::Formulir(F::Simpan));
    }
}
