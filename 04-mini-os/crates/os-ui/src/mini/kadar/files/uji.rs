use super::*;

    use crate::apps::layar::{BukaAksi, FormulirAksi, PenampilAksi};
    use crate::mini::kadar_tests::Hp;

    fn siap(nama: &str) -> (Hp, PathBuf) {
        let akar = std::env::temp_dir().join(format!("mini-os-{nama}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&akar);
        std::fs::create_dir_all(akar.join("isi/dalam")).unwrap();
        std::fs::write(akar.join("isi/catatan.txt"), "halo").unwrap();
        let mut hp = Hp::baru(nama);
        hp.os.conf_path = akar.join("data/os.conf");
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Files));
        hp.os.files.pergi(akar.join("isi"));
        hp.diam();
        (hp, akar)
    }

    /// Tunggu pekerjaan berkas di thread lain.
    fn tunggu(hp: &mut Hp) {
        for _ in 0..400 {
            hp.os.selesaikan_berkas();
            if hp.os.simpanan::<Keadaan>().kerja.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        hp.diam();
    }

    fn pilih(hp: &mut Hp, nama: &str) {
        hp.os.simpanan::<Keadaan>().pilih = vec![nama.into()];
        hp.diam();
    }

    #[test]
    fn telusuri_folder_dari_sentuhan() {
        let (mut hp, akar) = siap("files-telusur");
        hp.ketuk(Aksi::Files(A::Buka(0)));
        assert_eq!(hp.os.files.current_dir, akar.join("isi/dalam"));
        hp.ketuk(Aksi::Files(A::Naik(1)));
        hp.ketuk(Aksi::Files(A::Tampil));
        hp.ketuk(Aksi::Files(A::Buka(1)));
        assert_eq!(hp.os.berkas_dibuka(), Some(akar.join("isi/catatan.txt").as_path()));
        // buka di Notes lewat Open with
        hp.ketuk(Aksi::Penampil(PenampilAksi::Dengan));
        std::thread::sleep(std::time::Duration::from_millis(350));
        hp.diam();
        hp.ketuk(Aksi::Buka(BukaAksi::Pilih(1)));
        hp.ketuk(Aksi::Buka(BukaAksi::Buka));
        assert_eq!((hp.os.active_app, hp.os.note.as_str()), (Some(MiniAppId::Notes), "halo"));
        std::fs::remove_dir_all(akar).unwrap();
    }

    #[test]
    fn tahan_pilih_buang_lalu_urungkan_dan_hapus_selamanya() {
        let (mut hp, akar) = siap("files-buang");
        let (x, y) = hp.os.debug_kadar(Aksi::Files(A::Buka(1))).unwrap();
        hp.os.handle_event(crate::PointerEvent::Down { x, y });
        std::thread::sleep(std::time::Duration::from_millis(540));
        hp.os.tick();
        hp.os.handle_event(crate::PointerEvent::Up { x, y });
        hp.diam();
        assert_eq!(hp.os.simpanan::<Keadaan>().pilih, ["catatan.txt"]);
        hp.ketuk(Aksi::Files(A::Buang));
        tunggu(&mut hp);
        assert!(!akar.join("isi/catatan.txt").exists());
        hp.os.dispatch(MiniAction::Undo);
        tunggu(&mut hp);
        assert!(akar.join("isi/catatan.txt").exists());
        pilih(&mut hp, "catatan.txt");
        hp.ketuk(Aksi::Files(A::Buang));
        tunggu(&mut hp);
        hp.os.halaman_berkas(Hal::Sampah);
        hp.diam();
        hp.ketuk(Aksi::Files(A::Butir(0)));
        assert!(hp.os.debug_find(MiniAction::TahanHapus).is_some());
        hp.os.dispatch(MiniAction::ModalClose);
        hp.os.hapus_sampah(vec![berkas::sampah(&akar.join("data/trash"))[0].id]);
        tunggu(&mut hp);
        assert!(hp.os.simpanan::<Keadaan>().sampah.is_empty());
        std::fs::remove_dir_all(akar).unwrap();
    }

    #[test]
    fn pindah_tempel_ganti_nama_dan_folder_baru() {
        let (mut hp, akar) = siap("files-pindah");
        pilih(&mut hp, "catatan.txt");
        hp.ketuk(Aksi::Files(A::Pindah));
        hp.ketuk(Aksi::Files(A::Buka(0)));
        hp.ketuk(Aksi::Files(A::Tempel));
        tunggu(&mut hp);
        assert!(akar.join("isi/dalam/catatan.txt").exists() && !akar.join("isi/catatan.txt").exists());
        hp.os.dispatch(MiniAction::Undo);
        tunggu(&mut hp);
        assert!(akar.join("isi/catatan.txt").exists());
        hp.ketuk(Aksi::Files(A::Kembali));
        // folder tidak bisa masuk ke dirinya sendiri
        pilih(&mut hp, "dalam");
        hp.ketuk(Aksi::Files(A::Salin));
        hp.ketuk(Aksi::Files(A::Buka(0)));
        hp.ketuk(Aksi::Files(A::Tempel));
        assert_eq!(hp.os.toast.as_ref().map(|t| t.0.as_str()), Some("A folder cannot go inside itself"));
        hp.ketuk(Aksi::Files(A::Batal));
        hp.ketuk(Aksi::Files(A::Baru));
        hp.ketuk(Aksi::Formulir(FormulirAksi::Simpan));
        assert!(akar.join("isi/dalam/New folder").is_dir());
        pilih(&mut hp, "New folder");
        hp.os.ganti_nama_berkas();
        hp.os.formulir.as_mut().unwrap().kolom[0].isi = "Foto".into();
        hp.diam();
        hp.ketuk(Aksi::Formulir(FormulirAksi::Simpan));
        assert!(akar.join("isi/dalam/Foto").is_dir());
        std::fs::remove_dir_all(akar).unwrap();
    }

    #[test]
    fn kemas_lalu_keluarkan_dari_penampil() {
        let (mut hp, akar) = siap("files-zip");
        pilih(&mut hp, "catatan.txt");
        hp.os.kemas_berkas();
        tunggu(&mut hp);
        std::fs::remove_file(akar.join("isi/catatan.txt")).unwrap();
        hp.os.buka_berkas(akar.join("isi/catatan.zip"));
        for _ in 0..200 {
            hp.diam();
            if hp.os.debug_kadar(Aksi::Penampil(PenampilAksi::Keluarkan)).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        hp.ketuk(Aksi::Penampil(PenampilAksi::Keluarkan));
        tunggu(&mut hp);
        assert_eq!(std::fs::read_to_string(akar.join("isi/catatan/catatan.txt")).unwrap(), "halo");
        assert!(hp.os.berkas_dibuka().is_none());
        std::fs::remove_dir_all(akar).unwrap();
    }
