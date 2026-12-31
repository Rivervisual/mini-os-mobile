//! Aksi dan operasi berkas pada layar Files.

use super::*;

impl MiniOs {
    pub(super) fn folder_sampah(&self) -> PathBuf {
        self.folder_data().join("trash")
    }

    pub(super) fn folder_data(&self) -> PathBuf {
        self.conf_path.parent().unwrap_or(Path::new(".")).to_path_buf()
    }

    /// Beri tahu dan `true` bila berkas ini tidak boleh diubah.
    pub(in crate::mini) fn berkas_dijaga(&mut self, p: &Path) -> bool {
        let jaga = berkas::dijaga(p, &self.folder_data());
        if jaga {
            self.show_toast("This belongs to the system");
        }
        jaga
    }

    /// Jalankan `f` di thread sendiri; yang dikembalikannya dijalankan di UI, lalu Files dimuat ulang.
    pub(in crate::mini) fn kerja_berkas(&mut self, sebut: &'static str, f: impl FnOnce() -> Selesai + Send + 'static) {
        let (kirim, terima) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = kirim.send(f());
        });
        self.simpanan::<Keadaan>().kerja.push((sebut, terima));
        self.dirty = true;
    }

    /// Ambil pekerjaan yang sudah selesai; `true` bila ada.
    pub(in crate::mini) fn selesaikan_berkas(&mut self) -> bool {
        let mut hasil = Vec::new();
        self.simpanan::<Keadaan>().kerja.retain(|(_, t)| match t.try_recv() {
            Ok(h) => {
                hasil.push(Some(h));
                false
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                hasil.push(None);
                false
            }
            Err(mpsc::TryRecvError::Empty) => true,
        });
        let ada = !hasil.is_empty();
        for h in hasil {
            match h {
                Some(f) => f(self),
                None => self.show_toast("That did not work"),
            }
        }
        if ada {
            self.files.refresh();
            let dir = self.files.current_dir.clone();
            let k = self.simpanan::<Keadaan>();
            k.pilih.retain(|n| dir.join(n).symlink_metadata().is_ok());
            k.sampah_dibaca = false;
        }
        ada
    }

    /// Pindahkan ke Trash, bisa dibatalkan. `false` bila ditolak.
    pub(in crate::mini) fn buang_berkas(&mut self, isi: Vec<PathBuf>) -> bool {
        if isi.is_empty() || isi.iter().any(|p| self.berkas_dijaga(p)) {
            return false;
        }
        self.simpanan::<Keadaan>().pilih.clear();
        let dir = self.folder_sampah();
        self.kerja_berkas("Moving to Trash", move || {
            let mut sudah = Vec::new();
            let mut gagal = false;
            for p in &isi {
                match berkas::buang(&dir, p) {
                    Ok(id) => sudah.push((id, berkas::nama(p))),
                    Err(_) => gagal = true,
                }
            }
            Box::new(move |os| {
                if sudah.is_empty() {
                    return os.show_toast("This cannot be deleted");
                }
                let nama: Vec<String> = sudah.iter().map(|s| s.1.clone()).collect();
                let pesan = format!("{} in Trash{}", sebut(&nama), if gagal { ", some stayed" } else { "" });
                let besar = os.simpanan::<Keadaan>().besar.clone();
                os.simpanan::<Keadaan>().besar.retain(|b| !isi.contains(&b.0));
                os.urungkan(pesan, move |os| {
                    os.simpanan::<Keadaan>().besar = besar;
                    os.kerja_berkas("Restoring", move || {
                        let gagal = sudah.iter().any(|s| berkas::pulihkan(&dir, s.0).is_err());
                        Box::new(move |os| {
                            if gagal {
                                os.show_toast("Some files are still in Trash");
                            }
                        })
                    });
                });
            })
        });
        true
    }

    /// Jalur berkas yang dipilih.
    pub(super) fn terpilih(&mut self) -> Vec<PathBuf> {
        let dir = self.files.current_dir.clone();
        self.simpanan::<Keadaan>().pilih.iter().map(|n| dir.join(n)).collect()
    }

    pub(super) fn folder_baru(&mut self) {
        let dir = self.files.current_dir.clone();
        if self.berkas_dijaga(&dir.join("x")) {
            return;
        }
        let usul = berkas::nama_bebas(&dir, "New folder");
        let simpan = |os: &mut MiniOs, f: Formulir| {
            let dir = os.files.current_dir.clone();
            let n = f.kolom[0].isi.trim();
            if !berkas::nama_sah(n) {
                return os.show_toast("That name cannot be used");
            }
            let nama = berkas::nama_bebas(&dir, n);
            match std::fs::create_dir(dir.join(&nama)) {
                Ok(()) => os.show_toast(format!("{nama} created")),
                Err(_) => os.show_toast("The folder could not be made"),
            }
            os.files.refresh();
        };
        let di = if dir.parent().is_none() { "Storage".into() } else { berkas::nama(&dir) };
        self.isi_formulir(Formulir { sub: format!("Inside {di}"), selesai: "Create", ..Formulir::baru("New folder", satu_kolom(usul), simpan) });
    }

    pub(super) fn ganti_nama_berkas(&mut self) {
        let Some(p) = self.terpilih().into_iter().next() else { return };
        if self.berkas_dijaga(&p) {
            return;
        }
        let simpan = |os: &mut MiniOs, f: Formulir| {
            let Some(p) = os.terpilih().into_iter().next() else { return };
            let n = f.kolom[0].isi.trim();
            let ke = p.with_file_name(n);
            if ke == p {
                os.simpanan::<Keadaan>().pilih.clear();
                return;
            }
            if !berkas::nama_sah(n) {
                return os.show_toast("That name cannot be used");
            }
            if ke.symlink_metadata().is_ok() && !berkas::nama(&p).eq_ignore_ascii_case(n) {
                return os.show_toast("That name is taken");
            }
            if std::fs::rename(&p, &ke).is_err() {
                return os.show_toast("The name could not be changed");
            }
            os.simpanan::<Keadaan>().pilih.clear();
            os.files.refresh();
        };
        let sub = if p.is_dir() { "Folder" } else { "File" };
        self.isi_formulir(Formulir { sub: sub.into(), ..Formulir::baru("Rename", satu_kolom(berkas::nama(&p)), simpan) });
    }

    pub(super) fn kemas_berkas(&mut self) {
        let isi = self.terpilih();
        let dir = self.files.current_dir.clone();
        if isi.is_empty() || self.berkas_dijaga(&dir.join("x")) {
            return;
        }
        let pokok = if let [satu] = isi.as_slice() { satu.file_stem().unwrap_or_default().to_string_lossy().into_owned() } else { "Archive".into() };
        let nama = berkas::nama_bebas(&dir, &format!("{pokok}.zip"));
        self.simpanan::<Keadaan>().pilih.clear();
        self.kerja_berkas("Compressing", move || {
            let hasil = berkas::kemas(&isi, &dir.join(&nama));
            Box::new(move |os| os.show_toast(if hasil.is_ok() { format!("{nama} created") } else { "This could not be compressed".into() }))
        });
    }

    pub(super) fn rincian_berkas(&mut self) {
        let isi = self.terpilih();
        if isi.is_empty() {
            return;
        }
        let di = jejak_teks(&self.files.current_dir);
        self.kerja_berkas("Counting", move || {
            let (b, n) = isi.iter().map(|p| berkas::hitung(p)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
            let judul = sebut(&isi.iter().map(|p| berkas::nama(p)).collect::<Vec<_>>());
            Box::new(move |os| os.tanya(judul, format!("{}, {n} file{} In {di}", ukuran(b), if n == 1 { "." } else { "s." }), Vec::new()))
        });
    }

    pub(super) fn lagi_berkas(&mut self) {
        let pilih = self.simpanan::<Keadaan>().pilih.clone();
        let Some(satu) = pilih.first() else { return };
        let judul = if pilih.len() > 1 { format!("{} selected", pilih.len()) } else { satu.clone() };
        let semua = |os: &mut MiniOs, _: u32| {
            let nama = os.files.entries.iter().map(|e| e.name.clone()).collect();
            os.simpanan::<Keadaan>().pilih = nama;
        };
        let mut b = vec![butir(MiniIcon::Check, "Select all", MiniAction::Fungsi(semua, 0))];
        if pilih.len() == 1 {
            b.push(butir(MiniIcon::Edit, "Rename", MiniAction::Fungsi(|os, _| os.ganti_nama_berkas(), 0)));
        }
        b.push(butir(MiniIcon::Folder, "Compress to zip", MiniAction::Fungsi(|os, _| os.kemas_berkas(), 0)));
        b.push(butir(MiniIcon::Info, "Details", MiniAction::Fungsi(|os, _| os.rincian_berkas(), 0)));
        self.tanya(judul, "", b);
    }

    pub(super) fn tempel_berkas(&mut self) {
        let ke = self.files.current_dir.clone();
        let Some(k) = &self.simpanan::<Keadaan>().klip else { return };
        let (menyalin, dari, nama) = (k.salin, k.dari.clone(), k.nama.clone());
        if !menyalin && dari == ke {
            return self.show_toast("Already in this folder");
        }
        if nama.iter().any(|n| ke.starts_with(dari.join(n))) {
            return self.show_toast("A folder cannot go inside itself");
        }
        if self.berkas_dijaga(&ke.join("x")) {
            return;
        }
        self.simpanan::<Keadaan>().klip = None;
        self.kerja_berkas(if menyalin { "Copying" } else { "Moving" }, move || {
            let (mut sudah, mut gagal) = (Vec::new(), false);
            for n in &nama {
                let (asal, tuju) = (dari.join(n), ke.join(berkas::nama_bebas(&ke, n)));
                let hasil = if menyalin { berkas::salin(&asal, &tuju) } else { berkas::pindah(&asal, &tuju) };
                gagal |= hasil.is_err();
                if hasil.is_ok() {
                    sudah.push((asal, tuju));
                }
            }
            Box::new(move |os| {
                if sudah.is_empty() {
                    return os.show_toast("That could not be pasted");
                }
                let nama: Vec<String> = sudah.iter().map(|s| berkas::nama(&s.1)).collect();
                let pesan = format!("{} {}{}", sebut(&nama), if menyalin { "copied" } else { "moved" }, if gagal { ", some were not" } else { "" });
                let dir = os.folder_sampah();
                os.urungkan(pesan, move |os| {
                    os.kerja_berkas("Undoing", move || {
                        let mut gagal = false;
                        for (asal, tuju) in &sudah {
                            // salinan yang dibatalkan masuk Trash, bukan langsung hilang
                            gagal |= if menyalin { berkas::buang(&dir, tuju).is_err() } else { berkas::pindah(tuju, asal).is_err() };
                        }
                        Box::new(move |os| {
                            if gagal {
                                os.show_toast("Some files stayed where they are");
                            }
                        })
                    });
                });
            })
        });
    }

    pub(super) fn halaman_berkas(&mut self, hal: Hal) {
        self.kadar_gulir = 0.0;
        let akar = self.files.current_dir.clone();
        let sampah = self.folder_sampah();
        let k = self.simpanan::<Keadaan>();
        k.hal = hal;
        k.pilih.clear();
        k.sampah_dibaca = false;
        if hal == Hal::Besar && !k.mencari {
            k.mencari = true;
            k.besar.clear();
            let akar = akar.ancestors().last().unwrap_or(&akar).to_path_buf();
            self.kerja_berkas("Looking through your files", move || {
                let v = berkas::terbesar(&akar, 7, &sampah);
                Box::new(move |os| {
                    let k = os.simpanan::<Keadaan>();
                    k.besar = v;
                    k.mencari = false;
                })
            });
        }
    }

    pub(super) fn muat_sampah(&mut self) {
        let dir = self.folder_sampah();
        let k = self.simpanan::<Keadaan>();
        #[cfg(test)]
        if k.contoh {
            return;
        }
        if !k.sampah_dibaca {
            k.sampah_dibaca = true;
            k.sampah = berkas::sampah(&dir);
        }
    }

    pub(super) fn lembar_besar(&mut self, i: usize) {
        let Some((p, b)) = self.simpanan::<Keadaan>().besar.get(i).cloned() else { return };
        fn ambil(os: &mut MiniOs, i: u32) -> Option<PathBuf> {
            os.simpanan::<Keadaan>().besar.get(i as usize).map(|b| b.0.clone())
        }
        let buka = |os: &mut MiniOs, i: u32| {
            if let Some(p) = ambil(os, i) {
                os.buka_berkas(p);
            }
        };
        let tunjuk = |os: &mut MiniOs, i: u32| {
            let Some(p) = ambil(os, i) else { return };
            let k = os.simpanan::<Keadaan>();
            k.hal = Hal::Folder;
            k.pilih = vec![berkas::nama(&p)];
            os.files.pergi(p.parent().unwrap_or(&p).to_path_buf());
        };
        let buang = |os: &mut MiniOs, i: u32| {
            if let Some(p) = ambil(os, i) {
                os.buang_berkas(vec![p]);
            }
        };
        let n = i as u32;
        self.tanya(berkas::nama(&p), format!("{} in {}", ukuran(b), jejak_teks(p.parent().unwrap_or(&p))), vec![
            butir(MiniIcon::ExternalLink, "Open", MiniAction::Fungsi(buka, n)),
            butir(MiniIcon::Folder, "Show in folder", MiniAction::Fungsi(tunjuk, n)),
            butir(MiniIcon::Trash, "Move to Trash", MiniAction::Fungsi(buang, n)),
        ]);
    }

    pub(super) fn lembar_sampah(&mut self, i: usize) {
        let Some(b) = self.simpanan::<Keadaan>().sampah.get(i).cloned() else { return };
        let pulih = |os: &mut MiniOs, i: u32| {
            let dir = os.folder_sampah();
            let Some(b) = os.simpanan::<Keadaan>().sampah.get(i as usize).cloned() else { return };
            os.kerja_berkas("Restoring", move || {
                let hasil = berkas::pulihkan(&dir, b.id);
                Box::new(move |os| match hasil {
                    Ok(p) => os.show_toast(format!("Restored to {}", p.parent().map_or(String::new(), berkas::nama))),
                    Err(_) => os.show_toast("This could not be restored"),
                })
            });
        };
        let hapus = |os: &mut MiniOs, i: u32| {
            if let Some(b) = os.simpanan::<Keadaan>().sampah.get(i as usize).cloned() {
                os.hapus_sampah(vec![b.id]);
            }
        };
        let n = i as u32;
        self.tanya_tahan(berkas::nama(&b.asal), ukuran(b.besar), vec![butir(MiniIcon::Sync, "Restore", MiniAction::Fungsi(pulih, n))], "Delete forever", MiniAction::Fungsi(hapus, n));
    }

    pub(super) fn hapus_sampah(&mut self, id: Vec<u64>) {
        let dir = self.folder_sampah();
        self.kerja_berkas("Deleting", move || {
            let gagal = id.iter().filter(|i| berkas::hapus(&dir, **i).is_err()).count();
            Box::new(move |os| {
                if gagal > 0 {
                    os.show_toast("Some files could not be deleted");
                }
            })
        });
    }

    pub(super) fn masuk_folder(&mut self, i: usize) {
        let Some(e) = self.files.entries.get(i) else { return };
        let (nama, folder) = (e.name.clone(), e.is_dir);
        let dir = self.files.current_dir.clone();
        let k = self.simpanan::<Keadaan>();
        if !k.pilih.is_empty() {
            match k.pilih.iter().position(|n| *n == nama) {
                Some(j) => drop(k.pilih.remove(j)),
                None => k.pilih.push(nama),
            }
            return;
        }
        if folder {
            if k.klip.as_ref().is_some_and(|c| !c.salin && c.dari == dir && c.nama.contains(&nama)) {
                return self.show_toast("A folder cannot go inside itself");
            }
        } else if k.klip.is_some() {
            return self.show_toast("Finish or cancel pasting first");
        }
        self.kadar_gulir = 0.0;
        self.dispatch(MiniAction::FilesOpen(i));
    }

    pub(super) fn naik_folder(&mut self, n: u32) {
        self.kadar_gulir = 0.0;
        self.simpanan::<Keadaan>().pilih.clear();
        for _ in 0..n {
            self.files.go_up();
        }
    }
}

