use super::*;

    use crate::mini::kadar_tests::Hp;

    fn beranda(nama: &str) -> Hp {
        let mut hp = Hp::baru(nama);
        hp.os.dispatch(MiniAction::GoHome);
        hp.diam();
        hp
    }

    fn app(hp: &Hp) -> Vec<MiniAppId> {
        hp.os.tiles.iter().map(|t| t.app).collect()
    }

    /// Majukan jam gerakan tanpa menunggu.
    fn mundurkan(hp: &mut Hp, ms: u64) {
        let u = hp.os.simpanan::<Ubah>();
        let lama = Duration::from_millis(ms);
        u.balik.as_mut().unwrap().mulai -= lama;
    }

    #[test]
    fn petak_tidak_bertumpuk() {
        let t = |size| TileItem { app: MiniAppId::Clock, size };
        let p = susun_petak(&[t(TileSize::S2x2), t(TileSize::S1x1), t(TileSize::S4x2), t(TileSize::S1x1)]);
        assert_eq!(p, vec![(0, 0, 2, 2), (2, 0, 1, 1), (0, 2, 4, 2), (3, 0, 1, 1)]);
    }

    #[test]
    fn mode_edit_dari_sentuhan() {
        let mut hp = beranda("start");
        hp.os.edit_mode = true;
        hp.diam();
        let awal = app(&hp);
        let ukuran = hp.os.tiles[1].size;
        hp.ketuk(Aksi::Start(A::Tile(1)));
        assert!(hp.os.active_app.is_none(), "mengetuk tile di mode edit tidak membuka app");
        hp.ketuk(Aksi::Start(A::Ukur));
        assert_eq!(hp.os.tiles[1].size, ukuran.next());
        let dari = hp.os.debug_kadar(Aksi::Start(A::Tile(0))).unwrap();
        let ke = hp.os.debug_kadar(Aksi::Start(A::Tile(1))).unwrap();
        hp.geser(dari, ke);
        assert_eq!(hp.os.tiles[1].app, awal[0], "beda ukuran: pindah tempat, tidak ditumpuk");
        let banyak = hp.os.tiles.len();
        hp.ketuk(Aksi::Start(A::Buang));
        assert_eq!(hp.os.tiles.len(), banyak - 1);
        hp.ketuk(Aksi::Start(A::Selesai));
        assert!(!hp.os.edit_mode);
    }

    #[test]
    fn tumpuk_putar_lepas_urai() {
        let mut hp = beranda("start-tumpuk");
        hp.os.edit_mode = true;
        hp.diam();
        let awal = app(&hp);
        let dari = hp.os.debug_kadar(Aksi::Start(A::Tile(0))).unwrap();
        let ke = hp.os.debug_kadar(Aksi::Start(A::Tile(1))).unwrap();
        hp.geser(dari, ke);
        assert_eq!(app(&hp), awal[1..], "tile pertama masuk ke tumpukan tile kedua");
        assert_eq!(hp.os.tumpukan(awal[1]), [awal[1], awal[0]]);

        // buang lalu Undo: tumpukannya ikut kembali
        hp.ketuk(Aksi::Start(A::Buang));
        assert_eq!(hp.os.tumpukan(awal[1]), [awal[1]]);
        hp.os.dispatch(MiniAction::Undo);
        hp.diam();
        assert_eq!(hp.os.tumpukan(awal[1]).len(), 2);

        // usap ke atas di Start: app berikutnya, dan ketukan membuka yang tampil
        hp.ketuk(Aksi::Start(A::Selesai));
        let (x, y) = hp.os.debug_find(MiniAction::OpenApp(awal[1])).unwrap();
        hp.geser((x, y), (x, y - 80));
        assert!(hp.os.active_app.is_none() && hp.os.start_scroll == 0);
        assert_eq!(hp.os.tampil(awal[1]).1, 1);
        assert!(hp.os.debug_find(MiniAction::OpenApp(awal[0])).is_some());

        hp.os.mulai_ubah(0);
        hp.diam();
        hp.ketuk(Aksi::Start(A::Urai));
        assert_eq!(app(&hp)[..2], [awal[1], awal[0]]);
        assert!(!hp.os.prefs.kv.contains_key(TUMPUK));
    }

    #[test]
    fn hanya_tile_berwajah_dua_yang_berbalik() {
        let mut hp = beranda("start-hidup");
        hp.os.isi_contoh();
        hp.os.start_scroll = 0;
        hp.diam();
        let bisa = hp.os.bisa_hidup();
        assert_eq!(bisa.first(), Some(&(MiniAppId::Weather, 1)), "tumpukan cuaca");
        assert!(bisa.iter().all(|b| b.0 != MiniAppId::Clock && b.0 != MiniAppId::Files));
        assert!(bisa.contains(&(MiniAppId::Phone, 0)));

        hp.os.mulai_balik(MiniAppId::Phone, 0);
        assert!(hp.os.start_bergerak());
        hp.os.render(&mut hp.bb);
        assert!(!hp.os.simpanan::<Ubah>().belakang.contains("Phone"));
        mundurkan(&mut hp, 210);
        hp.os.start_bergerak();
        assert!(hp.os.simpanan::<Ubah>().belakang.contains("Phone"), "wajah bertukar di tengah putaran");
        hp.os.render(&mut hp.bb);
        mundurkan(&mut hp, 300);
        hp.os.start_bergerak();
        assert!(hp.os.simpanan::<Ubah>().balik.is_none());
    }

    #[test]
    fn semua_ukuran_tergambar() {
        for (w, h) in [(720, 1280), (1080, 2400), (800, 1280)] {
            let mut hp = Hp::ukuran(&format!("start-ukuran-{w}"), w, h);
            for k in ["", "bawah", "ubah", "kecil", "lebar", "besar", "panjang"] {
                L.potret(&mut hp.os, k);
                hp.os.render(&mut hp.bb);
                assert_eq!(hp.os.edit_mode, k == "ubah");
            }
        }
    }

    #[test]
    fn pose_mulai_dan_selesai_diam() {
        for arah in [0, 1, -1] {
            let (a, b) = (pose_balik(0.0, arah), pose_balik(460.0, arah));
            for p in [a, b] {
                assert!(p.putar.0.abs() < 0.1 && p.turun.abs() < 0.1 && p.alfa > 0.99);
            }
        }
        // tegak lurus: tingginya habis
        let s = pose_balik(199.99, 0).sudut(0.0, 0.0, 300.0, 100.0);
        assert!((s[0].1 - s[2].1).abs() < 1.0);
    }
