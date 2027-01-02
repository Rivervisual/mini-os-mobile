//! Aksi tile, mode edit, dan rendering tile pada layar Start.

use super::*;

impl MiniOs {
    /// App di tumpukan milik tile `app`; tile biasa hanya berisi dirinya.
    pub(in crate::mini) fn tumpukan(&self, app: MiniAppId) -> Vec<MiniAppId> {
        let baris = self.prefs.kv.get(TUMPUK).into_iter().flat_map(|s| s.lines());
        let isi: Option<Vec<_>> = baris.map(|b| b.split(',').filter_map(dari_nama).collect::<Vec<_>>()).find(|v| v.first() == Some(&app));
        isi.unwrap_or_else(|| vec![app])
    }

    /// Susunan Start pertama kali, sama dengan mockup: Weather menumpuk Calendar dan Photos.
    pub(in crate::mini) fn susunan_bawaan(&mut self) {
        self.tiles = crate::mini::state::default_tiles();
        self.simpan_tumpukan(MiniAppId::Weather, &[MiniAppId::Weather, MiniAppId::Calendar, MiniAppId::Photos]);
    }

    /// Ganti isi tumpukan milik `app`; satu app atau kosong berarti bukan tumpukan lagi.
    pub(super) fn simpan_tumpukan(&mut self, app: MiniAppId, isi: &[MiniAppId]) {
        let lama = self.prefs.kv.remove(TUMPUK).unwrap_or_default();
        let mut baris: Vec<String> = lama.lines().filter(|b| b.split(',').next() != Some(app.title())).map(String::from).collect();
        if isi.len() > 1 {
            baris.push(isi.iter().map(|a| a.title()).collect::<Vec<_>>().join(","));
        }
        if !baris.is_empty() {
            self.prefs.kv.insert(TUMPUK.into(), baris.join("\n"));
        }
        self.simpanan::<Ubah>().tampil.remove(app.title());
    }

    /// (isi tumpukan, yang sedang tampil).
    pub(super) fn tampil(&self, app: MiniAppId) -> (Vec<MiniAppId>, usize) {
        let isi = self.tumpukan(app);
        let i = self.kadar_simpanan_baca::<Ubah>().and_then(|u| u.tampil.get(app.title())).map_or(0, |i| i % isi.len());
        (isi, i)
    }

    pub(in crate::mini) fn app_tampil(&self, app: MiniAppId) -> MiniAppId {
        let (isi, i) = self.tampil(app);
        isi[i]
    }

    pub(in crate::mini) fn tile_bertumpuk(&self, i: usize) -> bool {
        self.tiles.get(i).is_some_and(|t| self.tumpukan(t.app).len() > 1)
    }

    /// Geser tumpukan ke app berikutnya (1) atau sebelumnya (-1).
    pub(in crate::mini) fn putar_tumpuk(&mut self, i: usize, arah: i32) {
        if self.tile_bertumpuk(i) {
            self.mulai_balik(self.tiles[i].app, arah);
        }
    }

    pub(super) fn mulai_balik(&mut self, app: MiniAppId, arah: i32) {
        self.selesaikan_balik();
        let kini = Instant::now();
        let u = self.simpanan::<Ubah>();
        u.balik = Some(Balik { app, mulai: kini, arah, sudah: false });
        u.berikut = Some(kini + JEDA);
        self.dirty = true;
    }

    /// Tukar wajah atau app yang tampil, sekali per gerakan.
    pub(super) fn tukar(&mut self) {
        let Some(b) = self.simpanan::<Ubah>().balik.as_mut().filter(|b| !b.sudah) else { return };
        b.sudah = true;
        let (app, arah) = (b.app, b.arah);
        let (isi, i) = self.tampil(app);
        let u = self.simpanan::<Ubah>();
        if arah != 0 {
            u.tampil.insert(app.title(), (i as i32 + arah).rem_euclid(isi.len() as i32) as usize);
        } else if !u.belakang.remove(app.title()) {
            u.belakang.insert(app.title());
        }
    }

    pub(super) fn selesaikan_balik(&mut self) {
        self.tukar();
        self.simpanan::<Ubah>().balik = None;
    }

    /// Mode edit dengan tile `i` terpilih (tahan lama pada tile).
    pub(in crate::mini) fn mulai_ubah(&mut self, i: usize) {
        self.selesaikan_balik();
        let u = self.simpanan::<Ubah>();
        (u.pilih, u.seret) = (i, None);
        self.edit_mode = true;
    }

    /// Tile yang tampak seluruhnya di layar dan punya wajah kedua atau tumpukan.
    pub(super) fn bisa_hidup(&self) -> Vec<(MiniAppId, i32)> {
        self.tile_home
            .iter()
            .filter(|r| r.2 >= 0 && r.2 + r.4 <= self.height)
            .filter_map(|r| self.tiles.get(r.0))
            .filter_map(|t| match self.tumpukan(t.app).len() {
                1 => (t.size != TileSize::S1x1 && self.punggung_ubin(t.app).is_some()).then_some((t.app, 0)),
                _ => Some((t.app, 1)),
            })
            .collect()
    }

    /// Dipanggil tiap tick; `true` bila Start perlu digambar lagi.
    pub(in crate::mini) fn start_bergerak(&mut self) -> bool {
        let terlihat = !self.edit_mode && !self.locked && !self.screen_off && self.active_app.is_none() && !self.in_apps && !self.tasks_open && self.kadar_tumpuk.is_empty();
        if !terlihat || self.turn.is_some() {
            // tile yang ditinggal di tengah gerakan langsung selesai
            if self.kadar_simpanan_baca::<Ubah>().is_some_and(|u| u.balik.is_some()) {
                self.selesaikan_balik();
            }
            return false;
        }
        let mut gerak = self.ubin_baru();
        gerak |= self.gestures.tile_tilt.is_some() && self.pressed_at.elapsed().as_millis() < 140;
        let kini = Instant::now();
        if let Some(b) = &self.simpanan::<Ubah>().balik {
            let ms = kini.duration_since(b.mulai).as_secs_f32() * 1000.0;
            if ms >= KELUAR_MS {
                self.tukar();
            }
            if ms >= KELUAR_MS + MASUK_MS {
                self.simpanan::<Ubah>().balik = None;
            }
            return true;
        }
        // jari atau lembar di atas Start menahan giliran berikutnya
        let tertahan = self.press.is_some() || self.modal.is_some();
        let jadwal = *self.simpanan::<Ubah>().berikut.get_or_insert(kini + JEDA);
        if tertahan {
            self.simpanan::<Ubah>().berikut = Some(jadwal.max(kini + JEDA / 2));
        } else if kini >= jadwal {
            let bisa = self.bisa_hidup();
            let u = self.simpanan::<Ubah>();
            u.berikut = Some(kini + JEDA);
            if !bisa.is_empty() {
                let (app, arah) = bisa[u.giliran % bisa.len()];
                u.giliran = u.giliran.wrapping_add(1);
                self.mulai_balik(app, arah);
                return true;
            }
        }
        gerak || self.ubin_bergerak()
    }

    pub(super) fn gambar_pohon(&mut self, bb: &mut Backbuffer, anak: Vec<S>) {
        let (w, h) = (self.width as f32 / SKALA, self.height as f32 / SKALA);
        let akar = Simpul { anak, ..Simpul::baru() };
        let tema = self.tema();
        mini_view::susun(akar, w, h, &mut self.kadar_huruf).gambar(bb, &mut self.kadar_huruf, &mut self.icons, &tema, &Keadaan::default());
    }

    /// Satu tile di `k` (px CSS).
    pub(super) fn gambar_ubin(&mut self, bb: &mut Backbuffer, i: usize, k: [f32; 4]) {
        let t = self.tiles[i];
        let (isi_tumpuk, kini) = self.tampil(t.app);
        let app = isi_tumpuk[kini];
        let (w, h) = t.size.span();
        let isi = self.isi_ubin(app, t.size);
        let u = Ubin { nama: app.title(), ikon: app.icon(), isi: &isi, petak: (w as usize, h as usize), kotak: k, waktu: self.waktu_ubin() };
        let belakang = isi_tumpuk.len() == 1 && w > 1 && self.kadar_simpanan_baca::<Ubah>().is_some_and(|x| x.belakang.contains(t.app.title()));
        let punggung = if belakang { self.punggung_ubin(app) } else { None };
        let mut pohon = vec![punggung.map_or_else(|| u.muka(), |p| u.punggung(&p))];
        if isi == Isi::Foto {
            self.gambar_pohon(bb, std::mem::take(&mut pohon));
            self.gambar_foto(bb, k);
            pohon.push(u.tutup_foto());
        }
        if isi_tumpuk.len() > 1 {
            pohon.push(u.titik(isi_tumpuk.len(), kini));
        }
        self.gambar_pohon(bb, pohon);
    }

    /// Foto terbaru bergantian, yang baru mendorong yang lama ke atas.
    pub(super) fn gambar_foto(&mut self, bb: &mut Backbuffer, k: [f32; 4]) {
        let (x, y, w, h) = (px(k[0]), px(k[1]), px(k[2]), px(k[3]));
        let waktu = self.waktu_ubin();
        let foto_gen = self.foto_gen();
        let foto = self.foto_ubin(w, h);
        let n = foto.len();
        if n == 0 {
            return;
        }
        let (ke, lewat) = ((waktu / FOTO_TAMPIL) as usize, waktu % FOTO_TAMPIL);
        if n == 1 || ke == 0 || lewat >= FOTO_GESER {
            let idx = ke % n;
            if let Some(list) = &mut bb.list {
                let key = (0xBu64 << 60) | (foto_gen << 24) | ((w as u64 & 0xFFF) << 12) | (idx as u64 & 0xFFF);
                let src = mini_gfx::DrawList::image_keyed(key, &foto[idx].px, w, h);
                list.quad(src, (0, 0, w, h), mini_gfx::flat(x as f32, y as f32, w as f32, h as f32), px(ubin::RADIUS), 255, true);
            } else {
                blit_pixels(bb, &foto[idx].px, w, h, Rect::new(x, y, w, h), px(ubin::RADIUS), 255);
            }
            return;
        }
        let t = lewat / FOTO_GESER;
        let e = t * t * (3.0 - 2.0 * t);
        for (i, geser) in [(ke - 1, -1.1 * e), (ke, 1.0 - e)] {
            let idx = i % n;
            let key = (0xBu64 << 60) | (foto_gen << 24) | ((w as u64 & 0xFFF) << 12) | (idx as u64 & 0xFFF);
            sepotong(bb, &foto[idx].px, key, (x, y, w, h), (geser * h as f32).round() as i32);
        }
    }

    /// Gambar tile lewat lapisan sendiri, lalu miringkan.
    pub(super) fn gambar_miring(&mut self, bb: &mut Backbuffer, i: usize, k: [f32; 4], pose: Pose) {
        let (x, y, w, h) = (px(k[0]), px(k[1]), px(k[2]), px(k[3]));
        let di_layar = y >= 0 && y + h <= self.height && x >= 0 && x + w <= self.width;
        // `layer_c` hanya dipakai turnstile, yang tidak pernah berjalan bersamaan
        let mut c = std::mem::replace(&mut self.layer_c, Backbuffer::new(0, 0));
        if !di_layar || c.width != self.width || c.height != self.height || c.list.is_some() != bb.list.is_some() {
            self.layer_c = c;
            return self.gambar_ubin(bb, i, k);
        }
        if let Some(l) = &mut c.list {
            l.clear();
        }
        let base = self.tokens().base_bg;
        c.fill_rect(0, 0, self.width, self.height, base);
        self.gambar_ubin(&mut c, i, k);
        let sudut = pose.sudut(x as f32, y as f32, w as f32, h as f32);
        let (alfa, radius) = ((pose.alfa.clamp(0.0, 1.0) * 255.0) as u8, px(ubin::RADIUS));
        if let (Some(tujuan), Some(asal)) = (&mut bb.list, &c.list) {
            let sumber = tujuan.layer(asal);
            tujuan.quad(sumber, (x, y, w, h), sudut, radius, alfa, true);
        } else {
            // tanpa GPU cukup dipipihkan
            let potongan: Vec<u32> = (y..y + h).flat_map(|r| c.pixels[(r * c.width + x) as usize..(r * c.width + x + w) as usize].iter().copied()).collect();
            let rata = |a: usize, b: usize, s: fn((f32, f32, f32)) -> f32| (s(sudut[a]) + s(sudut[b])) / 2.0;
            let (x1, x2) = (rata(0, 2, |p| p.0), rata(1, 3, |p| p.0));
            let (y1, y2) = (rata(0, 1, |p| p.1), rata(2, 3, |p| p.1));
            blit_pixels(bb, &potongan, w, h, Rect { x: x1, y: y1, w: x2 - x1, h: y2 - y1 }, radius, alfa);
        }
        self.layer_c = c;
    }

    /// Sikap tile `i` saat ini: berbalik, atau miring ke arah jari.
    pub(super) fn pose_ubin(&self, i: usize) -> Option<Pose> {
        if self.turn.is_some() || (self.pager.value > 0.004 && self.pager.value < 0.996) {
            return None;
        }
        if let Some((_, rx, ry)) = self.gestures.tile_tilt.filter(|t| t.0 == i) {
            // gesture menghitung ±7°, mockup ±6° dan mengecil 3% dalam 120 ms
            let j = mini_view::kurva(self.pressed_at.elapsed().as_secs_f32() / 0.12);
            return Some(Pose { putar: (rx * 6.0 / 7.0 * j, ry * 6.0 / 7.0 * j), skala: 1.0 - 0.03 * j, ..Pose::DIAM });
        }
        let b = self.kadar_simpanan_baca::<Ubah>()?.balik.as_ref()?;
        (b.app == self.tiles[i].app).then(|| pose_balik(b.mulai.elapsed().as_secs_f32() * 1000.0, b.arah))
    }

    /// Kalimat di bawah tanggal: acara hari ini, atau tugas yang tersisa.
    pub(super) fn ringkas_start(&self, tanggal: &str) -> String {
        let jam = self.jam_ubin();
        let acara = crate::apps::calendar::acara(&self.prefs.kv, self.today());
        let teks: Vec<String> = acara
            .iter()
            .filter(|a| a.mulai + a.lama > jam && !a.judul.is_empty())
            .take(2)
            .map(|a| format!("{} at {}", a.judul, crate::apps::calendar::pukul(a.mulai)))
            .collect();
        if !teks.is_empty() {
            return teks.join(", ");
        }
        match self.tasks.iter().filter(|x| !x.done).count() {
            0 => tanggal.to_string(),
            1 => "1 task left today".into(),
            n => format!("{n} tasks left today"),
        }
    }

    /// Lapisan di atas tile; `total` = tinggi isi, `kotak` tiap tile hanya untuk mode edit.
    pub(super) fn data_start(&mut self, ubah: bool, gulir: f32, total: f32, kotak: &[[f32; 4]]) -> StartData {
        let (lebar, layar) = (self.width as f32 / SKALA, self.height as f32 / SKALA);
        let (lebar_grid, grid_h) = (lebar - 2.0 * TEPI, total - ATAS);
        let u = self.simpanan::<Ubah>();
        let (pilih, diam) = (u.pilih, u.seret.is_none());
        let terpilih = kotak.get(pilih).filter(|_| ubah && diam);
        let tumpuk = self.tiles.get(pilih).map_or(1, |t| self.tumpukan(t.app).len());
        let [x, y, w, h] = terpilih.copied().unwrap_or_default();
        let kanan = (x + w - 36.0).min(lebar - 44.0) / lebar;
        let now = now_local(self.prefs.tz_hours, self.prefs.clock_24h);
        let (nama_hari, tanggal) = now.date.split_once(", ").unwrap_or((&now.date, ""));
        StartData {
            ubin: kotak
                .iter()
                .enumerate()
                .map(|(i, k)| StartUbin { x: (k[0] - TEPI) / lebar_grid, y: (k[1] - (ATAS - gulir)) / grid_h, w: k[2] / lebar_grid, h: k[3], i: i as f32 })
                .collect(),
            grid_y: (ATAS - gulir) / layar,
            grid_h,
            biasa: !ubah,
            hero_y: (38.0 - gulir) / layar,
            hari: format!("{nama_hari} {}", tanggal.rsplit(' ').next().unwrap_or("")),
            ringkas: self.ringkas_start(tanggal),
            semua_y: (total - gulir - 76.0) / layar,
            ubah,
            ubah_pilih: terpilih.is_some(),
            buang_x: kanan,
            buang_y: (y - 8.0) / layar,
            ukur_x: kanan,
            ukur_y: (y + h - 36.0) / layar,
            bertumpuk: terpilih.is_some() && tumpuk > 1,
            urai: format!("Unstack {tumpuk}"),
            urai_x: (x - 8.0).max(0.0) / lebar,
        }
    }

    /// Sidik isi satu tile agar cache DrawList otomatis segar saat data berubah.
    fn sidik_ubin(&self, i: usize, w_px: i32, h_px: i32) -> Option<u64> {
        use std::hash::{Hash, Hasher};
        let t = self.tiles[i];
        let (isi_tumpuk, kini) = self.tampil(t.app);
        let app = isi_tumpuk[kini];
        let isi = self.isi_ubin(app, t.size);
        let waktu = self.waktu_ubin();
        // Lewati cache selama animasi internal tile berjalan (hujan, geser foto, mosaik kontak).
        match &isi {
            Isi::Cuaca { hujan, jam, .. } if (*jam..*jam + 12).any(|h| hujan[h % 24] > 0) => return None,
            Isi::Foto if waktu % FOTO_TAMPIL < FOTO_GESER => return None,
            Isi::Kontak(_) if t.size != TileSize::S1x1 && crate::apps::ubin::mosaik_bergerak(waktu, self.prefs.contacts.len().min(8)) => return None,
            _ => {}
        }
        let belakang = isi_tumpuk.len() == 1 && t.size.span().0 > 1 && self.kadar_simpanan_baca::<Ubah>().is_some_and(|x| x.belakang.contains(t.app.title()));
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (t.app.title(), app.title(), w_px, h_px, isi_tumpuk.len(), kini, belakang).hash(&mut h);
        let tema = self.tokens();
        (tema.base_bg, tema.card_solid, tema.fg, tema.fg_sec, tema.fg_ter, tema.accent, tema.on_accent).hash(&mut h);
        // Waktu foto dibulatkan per slide (bukan per frame), jam musik per detik.
        match &isi {
            Isi::Foto => ((waktu / FOTO_TAMPIL) as u32, self.foto_gen()).hash(&mut h),
            Isi::Jam { waktu: w, isi: f, jalan, menit } => (w, f.to_bits(), jalan, menit).hash(&mut h),
            Isi::Air { gelas, target } => (gelas, target).hash(&mut h),
            Isi::Memori { total, pemilik } => (total, pemilik).hash(&mut h),
            Isi::Cuaca { suhu, hujan, jam, kota } => (suhu, hujan, jam, kota).hash(&mut h),
            Isi::Telepon { hilang, bicara } => (hilang, bicara).hash(&mut h),
            Isi::Kontak(list) => list.iter().map(|c| (&c.nama, c.suka)).collect::<Vec<_>>().hash(&mut h),
            Isi::Tugas(list) => list.hash(&mut h),
            Isi::Kalender { tanggal, hari, berikut, acara } => (tanggal, hari, berikut, acara).hash(&mut h),
            Isi::Musik { judul, artis, posisi, detik, jalan } => (judul, artis, *posisi as i32, detik.to_bits(), jalan).hash(&mut h),
            Isi::Setelan { baterai, wifi, bt } => (baterai, wifi, bt).hash(&mut h),
            Isi::Catatan(c) => c.hash(&mut h),
            Isi::Hitung { soal, hasil } => (soal, hasil).hash(&mut h),
            Isi::Berkas { folder, bebas } => (folder, bebas.map(f64::to_bits)).hash(&mut h),
            Isi::Kosong { utama, sub } => (2u8, utama, sub).hash(&mut h),
            Isi::Android { jalan, jumlah } => (3u8, jalan, jumlah).hash(&mut h),
            Isi::Pesan { jumlah, terbaru } => (4u8, jumlah, terbaru).hash(&mut h),
            Isi::Kompas { derajat } => (5u8, derajat).hash(&mut h),
            Isi::Rekam { jumlah } => (6u8, jumlah).hash(&mut h),
            Isi::Kamera => 1u8.hash(&mut h),
            Isi::Polos => 0u8.hash(&mut h),
        }
        if belakang {
            self.punggung_ubin(app).hash(&mut h);
        }
        Some(h.finish())
    }

    /// Gambar tile dengan cache DrawList lokal (di GPU mode: scroll 0 Taffy, 0 swash, 0 FBO ekstra!).
    pub(super) fn gambar_ubin_cached(&mut self, bb: &mut Backbuffer, i: usize, k: [f32; 4]) {
        if bb.list.is_none() {
            return self.gambar_ubin(bb, i, k);
        }
        let (x, y, w, h) = (px(k[0]), px(k[1]), px(k[2]), px(k[3]));
        let Some(hash) = self.sidik_ubin(i, w, h) else {
            return self.gambar_ubin(bb, i, k);
        };
        let epoch = mini_gfx::DrawList::cache_epoch();
        if let Some((cached_hash, cached)) = self
            .kadar_simpanan_baca::<TileCache>()
            .filter(|c| c.epoch == epoch)
            .and_then(|c| c.tiles.get(&i))
        {
            if *cached_hash == hash {
                if let Some(out) = &mut bb.list {
                    out.append_translated(cached, x, y);
                    return;
                }
            }
        }
        let mut scratch = Backbuffer::new(0, 0);
        scratch.width = self.width;
        scratch.height = self.height;
        scratch.list = Some(mini_gfx::DrawList::default());
        self.gambar_ubin(&mut scratch, i, [0.0, 0.0, k[2], k[3]]);
        let built = scratch.list.take().unwrap();
        if let Some(out) = &mut bb.list {
            out.append_translated(&built, x, y);
        }
        let cache = self.simpanan::<TileCache>();
        if cache.epoch != epoch {
            cache.epoch = epoch;
            cache.tiles.clear();
            cache.overlay = None;
        }
        cache.tiles.insert(i, (hash, built));
    }

    /// Start biasa: gambar, lalu daftarkan tile dan tombol All apps ke gesture lama.
    pub(in crate::mini) fn gambar_start(&mut self, bb: &mut Backbuffer) {
        if self.edit_mode {
            return self.gambar_layar("start", bb);
        }
        self.segarkan_ubin();
        let petak = susun_petak(&self.tiles);
        let (lebar, layar) = (self.width as f32 / SKALA, self.height as f32 / SKALA);
        let kol = kolom(lebar);
        let total = tinggi_isi(&petak, kol, layar, BAWAH);
        self.start_max_scroll = px(total - layar);
        let gulir = (self.start_scroll - self.reach_offset()) as f32 / SKALA;
        let base = self.tokens().base_bg;
        bb.fill_rect(0, 0, self.width, self.height, base);
        let mut bergerak = Vec::new();
        for (i, &p) in petak.iter().enumerate() {
            let k = kotak(p, kol, gulir);
            let [x, y, w, h] = k;
            if y + h < 24.0 || y > layar {
                continue;
            }
            self.tile_rects.push((i, px(x), px(y), px(w), px(h)));
            let (isi, kini) = self.tampil(self.tiles[i].app);
            self.hits.push(HitRect::new(px(x), px(y), px(w), px(h), MiniAction::OpenApp(isi[kini])));
            match self.pose_ubin(i) {
                _ if self.hide_tiles => {}
                Some(pose) => bergerak.push((i, k, pose)),
                None => self.gambar_ubin_cached(bb, i, k),
            }
        }
        for (i, k, pose) in bergerak {
            self.gambar_miring(bb, i, k, pose);
        }
        let data = self.data_start(false, 0.0, total, &[]);
        if bb.list.is_some() {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            let t = self.tokens();
            (&data.hari, &data.ringkas, total.to_bits(), lebar.to_bits(), layar.to_bits(), t.base_bg, t.fg, t.fg_sec, t.accent).hash(&mut h);
            let hash = h.finish();
            let epoch = mini_gfx::DrawList::cache_epoch();
            let hit = self
                .kadar_simpanan_baca::<TileCache>()
                .filter(|c| c.epoch == epoch)
                .and_then(|c| c.overlay.as_ref())
                .is_some_and(|(ch, _)| *ch == hash);
            if !hit {
                let mut scratch = Backbuffer::new(0, 0);
                scratch.width = self.width;
                scratch.height = self.height;
                scratch.list = Some(mini_gfx::DrawList::default());
                let tema = self.tema();
                mini_view::susun(start(&data), lebar, layar, &mut self.kadar_huruf).gambar(&mut scratch, &mut self.kadar_huruf, &mut self.icons, &tema, &Keadaan::default());
                let built = scratch.list.take().unwrap();
                let cache = self.simpanan::<TileCache>();
                if cache.epoch != epoch {
                    cache.epoch = epoch;
                    cache.tiles.clear();
                }
                cache.overlay = Some((hash, built));
            }
            if let (Some(out), Some((_, cached))) = (
                &mut bb.list,
                self.kadar_simpanan_baca::<TileCache>()
                    .filter(|c| c.epoch == epoch)
                    .and_then(|c| c.overlay.as_ref()),
            ) {
                out.append_translated(cached, 0, -px(gulir));
            }
        } else {
            let data = self.data_start(false, gulir, total, &[]);
            let tema = self.tema();
            mini_view::susun(start(&data), lebar, layar, &mut self.kadar_huruf).gambar(bb, &mut self.kadar_huruf, &mut self.icons, &tema, &Keadaan::default());
        }
        self.hits.push(HitRect::new(px(lebar - 112.0), px(total - gulir - 76.0), px(100.0), px(44.0), MiniAction::ShowApps(true)));
    }

    /// Kotak semua tile di layar (indeks, x, y, w, h), termasuk yang sedang tergulir keluar.
    pub(in crate::mini) fn kotak_semua_ubin(&self) -> Vec<(usize, i32, i32, i32, i32)> {
        let kol = kolom(self.width as f32 / SKALA);
        let gulir = (self.start_scroll - self.reach_offset()) as f32 / SKALA;
        let petak = susun_petak(&self.tiles).into_iter().enumerate();
        petak.map(|(i, p)| (i, kotak(p, kol, gulir))).map(|(i, [x, y, w, h])| (i, px(x), px(y), px(w), px(h))).collect()
    }

    /// Taruh tile `i` di atas tile `j` yang seukuran.
    pub(super) fn tumpuk_tile(&mut self, i: usize, j: usize) {
        let (atas, bawah) = (self.tiles[i].app, self.tiles[j].app);
        let mut isi = self.tumpukan(bawah);
        isi.extend(self.tumpukan(atas));
        let mut ada = BTreeSet::new();
        isi.retain(|a| ada.insert(a.title()));
        self.simpan_tumpukan(atas, &[]);
        self.simpan_tumpukan(bawah, &isi);
        self.tiles.remove(i);
        self.simpanan::<Ubah>().pilih = j - usize::from(i < j);
        self.show_toast("Stacked. Swipe it up or down");
    }

    /// Kembalikan tiap app di tumpukan jadi tile sendiri, kecuali yang sudah ada di Start.
    pub(super) fn urai_tile(&mut self, i: usize) {
        let Some(&t) = self.tiles.get(i) else { return };
        let mut isi = self.tumpukan(t.app);
        self.simpan_tumpukan(t.app, &[]);
        // yang pertama tetap di tempatnya
        isi.retain(|&a| a == t.app || !self.tiles.iter().any(|o| o.app == a));
        self.tiles.splice(i..=i, isi.into_iter().map(|app| TileItem { app, size: t.size }));
    }

    /// Lepas tile ke-`idx` beserta tumpukannya dan tawarkan "Undo".
    pub(in crate::mini) fn unpin_tile(&mut self, idx: usize) {
        if idx >= self.tiles.len() {
            return;
        }
        let tile = self.tiles.remove(idx);
        let isi = self.tumpukan(tile.app);
        self.simpan_tumpukan(tile.app, &[]);
        self.urungkan(format!("{} removed from Start", tile.app.title()), move |os| {
            let i = idx.min(os.tiles.len());
            os.tiles.insert(i, tile);
            os.simpan_tumpukan(tile.app, &isi);
            os.simpanan::<Ubah>().pilih = i;
        });
    }
}

/// Tile dan data contoh mockup.
#[cfg(any(test, feature = "contoh"))]
impl MiniOs {
    /// Untuk `os-preview --contoh`: OS berisi data mockup; konfigurasi yang asli tidak tersentuh.
    #[cfg(feature = "contoh")]
    pub fn mode_contoh(&mut self) {
        use crate::apps::pesan::{self, Utas};
        self.conf_path = std::env::temp_dir().join("mini-os-contoh").join("mini.conf");
        self.isi_contoh();
        let utas = |siapa: &str, baru, isi: &[(bool, &str)]| Utas { siapa: siapa.into(), baru, isi: isi.iter().map(|&(k, t)| (k, t.into())).collect() };
        pesan::simpan(&mut self.prefs.kv, &[
            utas("Ibu", 2, &[(false, "Jangan lupa makan"), (true, "Sudah Bu"), (false, "Nanti malam jadi makan di rumah?")]),
            utas("Budi Santoso", 1, &[(false, "Wifi kantor ganti, nanti saya kirim")]),
        ]);
        crate::apps::rekam::simpan(&mut self.prefs.kv, &[("Rapat tim".into(), 754), ("Ide lagu".into(), 96), ("Catatan suara".into(), 38)]);
    }

    #[cfg(test)]
    pub(in crate::mini) fn debug_contoh(&mut self) {
        self.isi_contoh();
    }

    pub(super) fn isi_contoh(&mut self) {
        use crate::apps::riwayat::{self, Jenis, Panggilan};
        super::super::calendar::siapkan_potret(self);
        super::super::contacts::contoh(self);
        self.locked = false;
        self.active_app = None;
        self.susunan_bawaan();
        self.timer = crate::apps::timer::Timer::contoh(612, 900);
        self.prefs.water = 5;
        self.stats.mem_total_mb = 2048;
        self.stats.mem_used_mb = 1600;
        self.stats.pemilik = [992, 272, 32, 304, 448];
        self.simpanan::<crate::apps::cuaca::Cuaca>().prakiraan = Some(crate::apps::cuaca::contoh());
        // Ayu tak terjawab pukul 16:40
        let waktu = (20_811 * 86_400 + 60_000 - i64::from(self.prefs.tz_hours) * 3600) as u64;
        let telepon = [("555 0101", Jenis::Masuk, 12), ("555 0177", Jenis::Keluar, 4), ("555 0142", Jenis::TakTerjawab, 0), ("555 0101", Jenis::Keluar, 21), ("555 0163", Jenis::Masuk, 2)];
        let telepon: Vec<_> = telepon.map(|(n, jenis, menit)| Panggilan { nomor: n.into(), jenis, menit, waktu }).into();
        self.prefs.kv.insert("phone.riwayat".into(), riwayat::tulis(&telepon));
        self.prefs.kv.remove(crate::apps::tasks::KUNCI);
        self.tasks = [("Port the timer to Rust", 60), ("Test gestures on the phone", 30), ("Back up the kernel source", 100), ("Buy a USB cable", 0), ("Write the design system", 80)]
            .map(|(nama, p)| {
                let mut t = crate::mini::state::TaskEntry { text: nama.into(), done: false };
                crate::apps::tasks::atur(&mut self.prefs.kv, &mut t, p);
                t
            })
            .into();
        crate::apps::notes::simpan(&mut self.prefs.kv, &["Tile ideas\nStacks, live faces".into(), "Shopping\nRice, eggs, coffee".into()]);
        let m = self.simpanan::<crate::apps::musik::Musik>();
        m.contoh();
        m.ke(83.0);
        self.calc = Default::default();
        "12×8=".chars().for_each(|c| self.calc.ketik(c));
        self.wifi = true;
        self.debug_hardware(|hw| {
            hw.wifi_connected_ssid = Some("Rumah".into());
            hw.battery = Some(os_hal::power::BatteryStatus { name: "uji".into(), capacity_pct: 82, status: "Discharging".into(), charging: false });
        });
        self.storage_info = vec![("/".into(), "11.90 GB of 18.00 GB used".into(), 66)];
        let folder = [("Android", 1980), ("Videos", 590), ("Photos", 430), ("Documents", 126), ("Music", 102)];
        let foto = [(0x2b_5876, 0x4e_4376), (0xf4_6b45, 0xee_a849), (0x13_4e5e, 0x71_b280), (0x3a_1c71, 0xd7_6d77)];
        let k = self.simpanan::<Kumpulan>();
        *k = Kumpulan::contoh(folder.map(|(n, mb)| (n.into(), mb * 1_000_000, crate::mini::files::ukuran(mb * 1_000_000))).into(), &foto);
        self.start_scroll = 0;
        *self.simpanan::<Ubah>() = Ubah::default();
    }
}

/// Bagian foto `w` x `h` yang masih di dalam petaknya setelah digeser `geser` px ke bawah.
fn sepotong(bb: &mut Backbuffer, foto: &[u32], key: u64, (x, y, w, h): (i32, i32, i32, i32), geser: i32) {
    let (atas, bawah) = (geser.max(0), (h + geser).min(h));
    let (dari, tinggi) = (atas - geser, bawah - atas);
    if tinggi <= 2 {
        return;
    }
    if let Some(l) = &mut bb.list {
        let sumber = mini_gfx::DrawList::image_keyed(key, foto, w, h);
        l.quad(sumber, (0, dari, w, tinggi), mini_gfx::flat(x as f32, (y + atas) as f32, w as f32, tinggi as f32), 0, 255, true);
    } else {
        blit_pixels(bb, &foto[(dari * w) as usize..((dari + tinggi) * w) as usize], w, tinggi, Rect::new(x, y + atas, w, tinggi), 0, 255);
    }
}

