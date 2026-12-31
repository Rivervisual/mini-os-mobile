//! Bidang `data-scroll`: isi bergeser, terpotong di jendela, dan sentuhan mengikutinya.
use mini_view::taffy::prelude::*;
use mini_view::{susun_gulir, Huruf, Simpul};

fn kotak(gaya: Style, aksi: Option<u8>, gulir: bool, anak: Vec<Simpul<u8>>) -> Simpul<u8> {
    Simpul { gaya, aksi, gulir, anak, ..Simpul::baru() }
}

#[test]
fn gulir_menggeser_dan_memotong() {
    let ukuran = |h: f32| Style { size: Size { width: length(100.0_f32), height: length(h) }, flex_shrink: 0.0, ..Default::default() };
    let pohon = || {
        let anak = (0..4).map(|i| kotak(ukuran(50.0), Some(i), false, vec![])).collect();
        kotak(Style { flex_direction: FlexDirection::Column, ..ukuran(100.0) }, None, true, anak)
    };
    let mut f = Huruf::baru(include_bytes!("../../os-ui/assets/Inter.ttf"));
    let diam = susun_gulir(pohon(), 100.0, 200.0, 0.0, &mut f);
    assert_eq!(diam.gulir_maks(), 100.0);
    assert_eq!(diam.kena(20, 20), Some(0));
    assert_eq!(diam.kena(20, 220), None, "di bawah jendela");
    let digulir = susun_gulir(pohon(), 100.0, 200.0, 60.0, &mut f);
    assert_eq!(digulir.kena(20, 20), Some(1));
    assert_eq!(digulir.kena(20, 190), Some(3));
}

#[test]
fn z_index_mengatur_urutan_sentuh() {
    let gaya = Style {
        position: Position::Absolute,
        size: Size { width: length(100.0_f32), height: length(100.0_f32) },
        ..Default::default()
    };
    let atas = Simpul { gaya: gaya.clone(), aksi: Some(1u8), z: 5, ..Simpul::baru() };
    let bawah = Simpul { gaya: gaya.clone(), aksi: Some(2u8), z: 1, ..Simpul::baru() };
    let akar = Simpul { gaya, anak: vec![atas, bawah], ..Simpul::baru() };
    let mut f = Huruf::baru(include_bytes!("../../os-ui/assets/Inter.ttf"));
    let s = susun_gulir(akar, 100.0, 100.0, 0.0, &mut f);
    assert_eq!(s.kena(50, 50), Some(1), "elemen z=5 harus berada di atas z=1");
}

#[test]
fn animasi_induk_diwariskan_ke_anak() {
    use mini_ui_kit::{MiniFont, MiniIconCache, UiPainter};
    use mini_view::{Animasi, FrameKunci, Keadaan, Kurva, Tema, Warna};

    struct Catat {
        kotak: Vec<(i32, i32, i32, i32, u8)>,
    }
    impl UiPainter for Catat {
        fn width(&self) -> i32 { 200 }
        fn height(&self) -> i32 { 200 }
        fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, _rgb: u32) { self.kotak.push((x, y, w, h, 255)); }
        fn fill_rect_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, _rgb: u32, a: u8) { self.kotak.push((x, y, w, h, a)); }
        fn fill_round(&mut self, x: i32, y: i32, w: i32, h: i32, _r: i32, _rgb: u32) { self.kotak.push((x, y, w, h, 255)); }
        fn fill_round_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, _r: i32, _rgb: u32, a: u8) { self.kotak.push((x, y, w, h, a)); }
        fn stroke_round_alpha(&mut self, _x: i32, _y: i32, _w: i32, _h: i32, _r: i32, _rgb: u32, _a: u8) {}
        fn draw_alpha_mask(&mut self, x: i32, y: i32, w: i32, h: i32, _m: &[u8], _rgb: u32, a: u8) { self.kotak.push((x, y, w, h, a)); }
        fn draw_text(&mut self, _font: &mut dyn MiniFont, _x: i32, _y: i32, _t: &str, _px: u16, _rgb: u32) {}
        fn text_width(&mut self, _font: &mut dyn MiniFont, _t: &str, _px: u16) -> i32 { 0 }
    }

    let gaya_anak = Style { size: Size { width: length(20.0_f32), height: length(20.0_f32) }, ..Default::default() };
    let anak: Simpul<u8> = Simpul { gaya: gaya_anak, latar: Some(Warna::Acc), ..Simpul::baru() };
    let anim = Animasi {
        durasi: 1.0,
        tunda: 0.0,
        ulang: false,
        balik: false,
        tahan: true,
        kurva: Kurva::Linear,
        frame: vec![
            FrameKunci { p: 0.0, alfa: Some(1.0), tx: Some((0.0, false)), ty: Some((0.0, false)), sx: Some(1.0), sy: Some(1.0), rot_x: None },
            FrameKunci { p: 1.0, alfa: Some(0.5), tx: Some((10.0, false)), ty: Some((0.0, false)), sx: Some(1.0), sy: Some(1.0), rot_x: None },
        ],
    };
    let induk = Simpul {
        gaya: Style { size: Size { width: length(50.0_f32), height: length(50.0_f32) }, ..Default::default() },
        animasi: Some(anim),
        anak: vec![anak],
        ..Simpul::baru()
    };
    let mut f = Huruf::baru(include_bytes!("../../os-ui/assets/Inter.ttf"));
    let s = susun_gulir(induk, 100.0, 100.0, 0.0, &mut f);
    assert!(s.ada_animasi());
    let mut p = Catat { kotak: Vec::new() };
    let mut ikon = MiniIconCache::new(mini_ui_kit::IconMode::Mono, mini_ui_kit::StrokeWeight::Regular150);
    let tema = Tema { base: 0, card: 0, fg: 0xffffff, sec: 0, ter: 0, acc: 0x60cdff, on: 0 };
    s.gambar(&mut p, &mut f, &mut ikon, &tema, &Keadaan { ditekan: None, geser: (0.0, 1.0), waktu: 1.0 });
    // Pada SKALA=2.0, anak ikut tergeser +10 px CSS (+20 px layar) dan alfa 0.5 (~128).
    assert_eq!(p.kotak, vec![(20, 0, 40, 40, 128)]);
}

#[test]
fn keyframe_tunggal_interpolasi_dari_dasar() {
    use mini_ui_kit::{MiniFont, MiniIconCache, UiPainter};
    use mini_view::{Animasi, FrameKunci, Keadaan, Kurva, Tema, Warna};

    struct Catat(Vec<u8>);
    impl UiPainter for Catat {
        fn width(&self) -> i32 { 100 }
        fn height(&self) -> i32 { 100 }
        fn fill_rect(&mut self, _: i32, _: i32, _: i32, _: i32, _: u32) { self.0.push(255); }
        fn fill_rect_alpha(&mut self, _: i32, _: i32, _: i32, _: i32, _: u32, a: u8) { self.0.push(a); }
        fn fill_round(&mut self, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32) { self.0.push(255); }
        fn fill_round_alpha(&mut self, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32, a: u8) { self.0.push(a); }
        fn stroke_round_alpha(&mut self, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32, _: u8) {}
        fn draw_alpha_mask(&mut self, _: i32, _: i32, _: i32, _: i32, _: &[u8], _: u32, a: u8) { self.0.push(a); }
        fn draw_text(&mut self, _: &mut dyn MiniFont, _: i32, _: i32, _: &str, _: u16, _: u32) {}
        fn text_width(&mut self, _: &mut dyn MiniFont, _: &str, _: u16) -> i32 { 0 }
    }

    // Seperti `@keyframes boot { to { opacity: 1 } }` dengan opacity dasar 0.12.
    let anim = Animasi {
        durasi: 1.0, tunda: 0.0, ulang: false, balik: false, tahan: true, kurva: Kurva::Linear,
        frame: vec![FrameKunci { p: 1.0, alfa: Some(1.0), tx: None, ty: None, sx: None, sy: None, rot_x: None }],
    };
    let akar: Simpul<u8> = Simpul {
        gaya: Style { size: Size { width: length(20.0_f32), height: length(20.0_f32) }, ..Default::default() },
        latar: Some(Warna::Acc),
        alfa: 0.12,
        animasi: Some(anim),
        ..Simpul::baru()
    };
    let mut f = Huruf::baru(include_bytes!("../../os-ui/assets/Inter.ttf"));
    let s = susun_gulir(akar, 100.0, 100.0, 0.0, &mut f);
    let mut p = Catat(Vec::new());
    let mut ikon = MiniIconCache::new(mini_ui_kit::IconMode::Mono, mini_ui_kit::StrokeWeight::Regular150);
    let tema = Tema { base: 0, card: 0, fg: 0xffffff, sec: 0, ter: 0, acc: 0x60cdff, on: 0 };
    s.gambar(&mut p, &mut f, &mut ikon, &tema, &Keadaan { ditekan: None, geser: (0.0, 1.0), waktu: 0.5 });
    // 0.12 -> 1.0 pada t=0.5 = 0.56 (~143).
    assert_eq!(p.0, vec![143]);
}
