//! Ujung ke ujung: sentuhan sungguhan pada frame yang benar-benar digambar, tanpa jendela.
use std::thread::sleep;
use std::time::Duration;

use super::state::{default_tiles, MiniAction as A, MiniAppId as App, MiniPrefs};
use super::kadar::Aksi;
use super::MiniOs;
use crate::apps::layar::TimerAksi as T;
use crate::canvas::Backbuffer;
use crate::PointerEvent as P;

pub(super) struct Hp {
    pub(super) os: MiniOs,
    pub(super) bb: Backbuffer,
}

impl Hp {
    pub(super) fn baru(nama: &str) -> Self {
        Self::ukuran(nama, 720, 1280)
    }

    pub(super) fn ukuran(nama: &str, w: i32, h: i32) -> Self {
        let mut os = MiniOs::new(w, h, "uji");
        os.conf_path = std::env::temp_dir().join(format!("mini-os-kadar-{nama}-{}.conf", std::process::id()));
        os.prefs = MiniPrefs::default();
        os.tiles = default_tiles();
        os.timer = crate::apps::timer::Timer::baru(300);
        os.prefs.timer_secs = 300;
        os.debug_hardware(|hw| hw.backlight = None);
        let mut hp = Hp { os, bb: Backbuffer::new(w as u32, h as u32) };
        hp.geser((w / 2, h * 25 / 32), (w / 2, h * 25 / 64));
        assert!(!hp.os.locked);
        hp.os.dispatch(A::OpenApp(App::Clock));
        hp.diam();
        hp
    }

    pub(super) fn diam(&mut self) {
        super::tests::tunggu_diam(&mut self.os, 90);
        self.os.render(&mut self.bb);
    }

    pub(super) fn geser(&mut self, dari: (i32, i32), ke: (i32, i32)) {
        self.os.handle_event(P::Down { x: dari.0, y: dari.1 });
        for i in 1..=4 {
            self.os.handle_event(P::Move { x: dari.0 + (ke.0 - dari.0) * i / 4, y: dari.1 + (ke.1 - dari.1) * i / 4 });
        }
        self.os.handle_event(P::Up { x: ke.0, y: ke.1 });
        self.diam();
    }

    pub(super) fn ketuk(&mut self, aksi: Aksi) {
        let (x, y) = self.os.debug_kadar(aksi).unwrap_or_else(|| panic!("tombol {aksi:?} tidak ada"));
        self.os.handle_event(P::Down { x, y });
        self.os.handle_event(P::Up { x, y });
        self.diam();
    }

    fn layar(&self) -> String {
        self.os.timer.data().waktu
    }
}

#[test]
fn timer_dari_sentuhan() {
    let mut hp = Hp::baru("sentuh");
    assert_eq!(hp.layar(), "05:00");
    hp.ketuk(Aksi::Timer(T::Pra(10)));
    assert_eq!(hp.layar(), "10:00");
    hp.ketuk(Aksi::Timer(T::Tambah));
    assert_eq!(hp.layar(), "11:00");
    // tarik 100 px layar ke atas = 50 px CSS = +300 detik
    hp.geser((360, 900), (360, 800));
    assert_eq!(hp.layar(), "16:00");
    hp.ketuk(Aksi::Timer(T::Jalan));
    assert!(hp.os.timer.berjalan());
    sleep(Duration::from_millis(1100));
    hp.diam();
    assert!(hp.layar().starts_with("15:5"), "{}", hp.layar());
    hp.ketuk(Aksi::Timer(T::Jalan));
    assert!(!hp.os.timer.berjalan());
    hp.ketuk(Aksi::Timer(T::Ulang));
    assert_eq!(hp.layar(), "16:00");
}

#[test]
fn tab_pindah_ke_stopwatch_dan_gesture_start_tetap_jalan() {
    let mut hp = Hp::baru("tab");
    hp.ketuk(Aksi::Timer(T::Tab(1)));
    assert_eq!(hp.os.app_pivot, 1);
    hp.os.dispatch(A::OpenApp(App::Clock));
    hp.diam();
    hp.geser((360, 1262), (360, 900));
    assert_eq!(hp.os.active_app, None, "swipe pill harus tetap pulang");
}

#[test]
fn durasi_tersimpan_setelah_dimuat_ulang() {
    let mut hp = Hp::baru("simpan");
    hp.ketuk(Aksi::Timer(T::Pra(25)));
    sleep(Duration::from_millis(1100));
    hp.diam();
    let isi = std::fs::read_to_string(&hp.os.conf_path).expect("berkas simpan");
    let saved = super::system::decode(&isi, super::system::Saved { prefs: MiniPrefs::default(), tiles: Vec::new(), tasks: Vec::new(), note: String::new() });
    assert_eq!(saved.prefs.timer_secs, 1500);
}

/// Potret untuk `tools/uji_kadar.py`: tiap `KADAR_OUT/<layar>.keadaan` disiapkan jembatan layarnya.
#[test]
#[ignore]
fn potret_kadar() {
    let dir = std::path::PathBuf::from(std::env::var("KADAR_OUT").expect("KADAR_OUT"));
    let angka = |nama: &str, bawaan: &str| -> Vec<usize> {
        std::env::var(nama).unwrap_or_else(|_| bawaan.into()).split(['/', 'x']).map(|n| n.parse().expect(nama)).collect()
    };
    // KADAR_BAGIAN=i/n: layar dibagi ke beberapa proses. KADAR_FRAME: banyak frame untuk K6.
    let (bagian, ukuran, frame) = (angka("KADAR_BAGIAN", "0/1"), angka("KADAR_UKURAN", "720x1280"), angka("KADAR_FRAME", "0")[0]);
    let mut ada: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|b| b.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "keadaan")).collect();
    ada.sort();
    for (_, berkas) in ada.iter().enumerate().filter(|(i, _)| i % bagian[1] == bagian[0]) {
        let nama = berkas.file_stem().unwrap().to_str().unwrap();
        let isi = std::fs::read_to_string(berkas).unwrap();
        // "layar:keadaan" bila satu layar OS dipotret dalam beberapa keadaan
        let cari = |n: &str| super::kadar::daftar().find(|(d, _)| *d == n).map(|(_, l)| l);
        let (layar, keadaan) = isi.trim().split_once(':').and_then(|(n, k)| Some((cari(n)?, k))).or_else(|| Some((cari(nama)?, isi.trim()))).expect(nama);
        let mut hp = Hp::ukuran(&format!("potret-{nama}"), ukuran[0] as i32, ukuran[1] as i32);
        layar.potret(&mut hp.os, keadaan);
        hp.diam();
        let rgb: Vec<u8> = hp.bb.pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
        std::fs::write(dir.join(format!("{nama}.rgb")), rgb).unwrap();
        if frame > 0 {
            let mulai = std::time::Instant::now();
            for _ in 0..frame {
                hp.os.render(&mut hp.bb);
            }
            std::fs::write(dir.join(format!("{nama}.ms")), format!("{:.2}", mulai.elapsed().as_secs_f64() * 1000.0 / frame as f64)).unwrap();
        }
    }
}

#[test]
fn simpanan_layar_bertahan() {
    let mut p = MiniPrefs::default();
    p.kv.insert("notes.isi".into(), "dua\nbaris \\ =".into());
    let isi = super::system::encode(&p, &[], &[], "");
    let s = super::system::decode(&isi, super::system::Saved { prefs: MiniPrefs::default(), tiles: Vec::new(), tasks: Vec::new(), note: String::new() });
    assert_eq!(s.prefs.kv, p.kv);
}

#[test]
fn water_dari_sentuhan_dan_tersimpan() {
    use crate::apps::layar::WaterAksi as W;
    let mut hp = Hp::baru("water");
    hp.os.dispatch(A::OpenApp(App::Health));
    hp.diam();
    hp.ketuk(Aksi::Water(W::Tambah));
    hp.ketuk(Aksi::Water(W::Tambah));
    hp.ketuk(Aksi::Water(W::Kurang));
    assert_eq!(hp.os.prefs.water, 1);
    // tarik 256 px layar ke atas = 128 px CSS = +2 gelas
    hp.geser((360, 800), (360, 544));
    assert_eq!(hp.os.prefs.water, 3);
    sleep(Duration::from_millis(1100));
    hp.diam();
    let isi = std::fs::read_to_string(&hp.os.conf_path).expect("berkas simpan");
    assert!(isi.contains("water=3\n"), "{isi}");
}

#[test]
fn kalkulator_dari_sentuhan() {
    use crate::apps::layar::CalculatorAksi as C;
    let mut hp = Hp::baru("calc");
    hp.os.dispatch(A::OpenApp(App::Calculator));
    hp.diam();
    // 7 + 8 × 2 =
    for i in [3, 14, 4, 6, 12, 17] {
        hp.ketuk(Aksi::Calculator(C::Tombol(i)));
    }
    let d = hp.os.calc.data();
    assert_eq!((d.jawab.as_str(), d.hasil0.as_str()), ("23", "23"));
}

#[test]
fn stopwatch_dari_sentuhan() {
    use crate::apps::layar::StopwatchAksi as S;
    let mut hp = Hp::baru("stopwatch");
    hp.ketuk(Aksi::Timer(T::Tab(1)));
    hp.ketuk(Aksi::Stopwatch(S::Jalan));
    hp.ketuk(Aksi::Stopwatch(S::Putaran));
    hp.ketuk(Aksi::Stopwatch(S::Jalan));
    assert!(!hp.os.stopwatch.berjalan());
    assert_eq!(hp.os.stopwatch.data().putaran.len(), 1);
}

#[test]
fn timer_habis_lalu_ditarik_untuk_berhenti() {
    let mut hp = Hp::baru("habis");
    hp.os.timer = crate::apps::timer::Timer::contoh(1, 60);
    hp.ketuk(Aksi::Timer(T::Jalan));
    sleep(Duration::from_millis(1100));
    hp.diam();
    assert!(hp.os.timer.selesai.is_some(), "layar Time is up");
    // tarikan pendek tidak menghentikan
    hp.geser((360, 900), (360, 700));
    assert!(hp.os.timer.selesai.is_some());
    hp.geser((360, 1000), (360, 300));
    assert!(hp.os.timer.selesai.is_none());
}

#[test]
fn alarm_tambah_nyala_geser_ubah_hapus() {
    use crate::apps::layar::{AlarmformAksi as F, AlarmsAksi as L};
    let mut hp = Hp::baru("alarm");
    hp.ketuk(Aksi::Timer(T::Tab(2)));
    hp.ketuk(Aksi::Alarms(L::Tambah));
    hp.ketuk(Aksi::Alarmform(F::Simpan));
    let baca = |hp: &Hp| hp.os.prefs.alarms[0].map(|a| (a.hour, a.minute, a.on));
    assert_eq!(baca(&hp), Some((6, 30, true)));
    hp.ketuk(Aksi::Alarms(L::Baris(0)));
    assert_eq!(baca(&hp), Some((6, 30, false)));
    // geser 40 px layar = 20 px CSS = +80 menit; menggeser menyalakan lagi
    let (_, y) = hp.os.debug_kadar(Aksi::Alarms(L::Baris(0))).unwrap();
    hp.geser((300, y), (340, y));
    assert_eq!(baca(&hp), Some((7, 50, true)));
    // tahan = ubah; tahan Delete sampai penuh = hapus
    let (x, y) = hp.os.debug_kadar(Aksi::Alarms(L::Baris(0))).unwrap();
    hp.os.handle_event(P::Down { x, y });
    sleep(Duration::from_millis(560));
    hp.diam();
    hp.os.handle_event(P::Up { x, y });
    assert!(hp.os.alarm_form.is_some(), "form terbuka");
    let (x, y) = hp.os.debug_kadar(Aksi::Alarmform(F::Hapus)).unwrap();
    hp.os.handle_event(P::Down { x, y });
    hp.os.handle_event(P::Up { x, y });
    hp.diam();
    assert!(baca(&hp).is_some(), "ketuk singkat tidak menghapus");
    hp.os.handle_event(P::Down { x, y });
    sleep(Duration::from_millis(850));
    hp.diam();
    hp.os.handle_event(P::Up { x, y });
    assert_eq!(baca(&hp), None);
}

#[test]
fn geser_tegak_menggulir_isi_dan_tidak_mengetuk() {
    use mini_view::taffy::prelude::*;
    use mini_view::Simpul;
    let mut hp = Hp::baru("gulir");
    let kotak = |gaya, aksi, gulir, anak| Simpul { gaya, aksi, gulir, anak, ..Simpul::baru() };
    let ukuran = |h: f32| Style { size: Size { width: length(360.0_f32), height: length(h) }, flex_shrink: 0.0, ..Default::default() };
    let tombol = Aksi::Timer(T::Jalan);
    let pohon = kotak(Style { flex_direction: FlexDirection::Column, ..ukuran(640.0) }, None, true, vec![kotak(ukuran(1000.0), Some(tombol), false, vec![])]);
    // bidang gulir dipasang di atas layar Timer yang aktif
    hp.os.kadar = Some(mini_view::susun(pohon, 360.0, 640.0, &mut hp.os.kadar_huruf));
    hp.os.handle_event(P::Down { x: 360, y: 900 });
    for y in [840, 700, 500] {
        hp.os.handle_event(P::Move { x: 360, y });
    }
    // 340 px layar sesudah mulai menggulir = 170 px CSS
    assert_eq!(hp.os.kadar_gulir, 170.0);
    hp.os.handle_event(P::Up { x: 360, y: 500 });
    assert!(!hp.os.timer.berjalan(), "menggulir bukan mengetuk");
}

#[test]
fn hapus_di_lembar_harus_ditahan() {
    use super::state::MiniAction as A;
    let mut hp = Hp::baru("lembar-tahan");
    hp.os.locked = false;
    let buka = |hp: &mut Hp| {
        hp.os.tanya_tahan("a.txt", "", Vec::new(), "Delete forever", A::Fungsi(|os, _| os.show_toast("hapus"), 0));
        hp.diam();
        hp.os.debug_find(A::TahanHapus).expect("tombol tahan")
    };
    let (x, y) = buka(&mut hp);
    hp.os.handle_event(crate::PointerEvent::Down { x, y });
    hp.os.handle_event(crate::PointerEvent::Up { x, y });
    hp.diam();
    assert!(hp.os.modal.is_some() && hp.os.toast.is_none(), "ketukan singkat tidak menghapus");
    hp.os.handle_event(crate::PointerEvent::Down { x, y });
    std::thread::sleep(std::time::Duration::from_millis(850));
    hp.os.tick();
    hp.os.handle_event(crate::PointerEvent::Up { x, y });
    assert!(hp.os.modal.is_none() && hp.os.toast.is_some());
}
