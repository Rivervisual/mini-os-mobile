//! Task View: kartu berisi gambar app yang sebenarnya. Geser ke samping memindah, ke atas menutup,
//! usap bilah RAM memilih app. Bingkainya `ui/taskview.html`.
use std::time::{Duration, Instant};

use mini_view::SKALA;

use crate::apps::layar::{taskview, TaskviewAksi};
use crate::canvas::Backbuffer;

use super::anim::{blit_icon, blit_pixels, Rect};
use super::kadar::taskview::{data, ruas, Kartu, Ram};
use super::kadar::Aksi;
use super::state::{MiniAction, MiniAppId};
use super::{MiniOs, Task};

/// Skala kartu terhadap layar.
const KECIL: f32 = 0.52;
/// Jarak antar kartu dan sudutnya, px layar.
const SELA: f32 = 36.0;
const SUDUT: i32 = 28;
/// `MO.close` dan `MO.tasks` di mockup (`kadar.src.html`).
const TERBANG: f32 = 0.26;
const MASUK_TASKS_MS: f32 = 280.0;
const JEDA: Duration = Duration::from_millis(40);

#[derive(Default)]
struct Keadaan {
    /// App yang tidak ikut "Close all".
    semat: Vec<(MiniAppId, Option<String>)>,
    diukur: Option<Instant>,
    /// Pengukuran RAM/CPU `/proc` dijalankan di background thread agar Task View frame 1 instan.
    pending_stats: Option<std::sync::mpsc::Receiver<super::stats::LiveStats>>,
    /// Kartu yang baru ditutup, melayang ke atas.
    terbang: Vec<(Task, Rect, Instant)>,
    /// Saat Task View dibuka dari Home (animasi `scale(1.12) -> 1`, 280 ms).
    masuk_dari: Option<Instant>,
}

/// Gambar isi kartu; `alfa` 0..255.
fn isi_kartu(bb: &mut Backbuffer, task: &Task, r: Rect, layar: (i32, i32), alfa: u8) {
    if let (Some(list), Some(live)) = (bb.list.as_mut(), task.live.as_ref()) {
        let source = list.layer(live);
        list.quad(source, (0, 0, layar.0, layar.1), mini_gfx::flat(r.x, r.y, r.w, r.h), SUDUT, alfa, true);
    } else if !task.thumb.is_empty() {
        blit_pixels(bb, &task.thumb, r.w.round() as i32, r.h.round() as i32, r, SUDUT, alfa);
    }
}

/// RAM app sebagai isi kartu: rata di atas, mengikuti sudut kartu di bawah.
fn isi_ram(bb: &mut Backbuffer, r: Rect, bagian: f32, warna: u32) {
    let (x, y, w, h) = (r.x.round() as i32, r.y.round() as i32, r.w.round() as i32, r.h.round() as i32);
    let tinggi = ((h as f32 * bagian) as i32).clamp(4, h);
    let atas = y + h - tinggi;
    let lurus = (tinggi - SUDUT).max(0);
    bb.fill_rect_alpha(x, atas, w, lurus, warna, 117);
    for b in lurus..tinggi {
        let d = (SUDUT - (tinggi - 1 - b)).max(0) as f32;
        let masuk = SUDUT - ((SUDUT * SUDUT) as f32 - d * d).max(0.0).sqrt() as i32;
        bb.fill_rect_alpha(x + masuk, atas + b, w - masuk * 2, 1, warna, 117);
    }
    bb.fill_rect_alpha(x, atas, w, 4.min(tinggi), warna, 255);
}

impl MiniOs {
    /// Ukuran kartu, px layar.
    fn kartu(&self) -> (f32, f32) {
        // 146 px CSS di atas dan 148 di bawah milik angka RAM, bilah, dan dek
        let muat = (self.height as f32 - 294.0 * SKALA) / self.height as f32;
        let s = KECIL.min(muat.max(0.2));
        ((self.width as f32 * s).round(), (self.height as f32 * s).round())
    }

    fn pitch(&self) -> f32 {
        self.kartu().0 + SELA
    }

    pub(super) fn card_rect(&self, idx: usize) -> Rect {
        let (w, h) = self.kartu();
        let lega = (self.height as f32 - 294.0 * SKALA - h - 13.0 * SKALA).max(0.0);
        Rect::new(
            ((self.width as f32 - w) / 2.0 + idx as f32 * self.pitch() - self.task_scroll.value).round() as i32,
            (146.0 * SKALA + lega / 2.0).round() as i32,
            w as i32,
            h as i32,
        )
    }

    /// Kartu yang dituju karusel.
    fn kartu_kini(&self) -> usize {
        ((self.task_scroll.value / self.pitch()).round().max(0.0) as usize).min(self.task_list.len().saturating_sub(1))
    }

    /// Ambil thumbnail yang masih tertunda (lihat `render`).
    pub(super) fn flush_thumbnail(&mut self) {
        if std::mem::take(&mut self.pending_thumb) {
            self.capture_thumbnail();
        }
    }

    pub(super) fn capture_thumbnail(&mut self) {
        let Some(app) = self.task_list.first().map(|t| t.app) else { return };
        // Frame Android hanya milik task itu bila app-nya masih yang aktif.
        if app == MiniAppId::Android && self.task_list[0].pkg != self.android.active_pkg {
            return;
        }
        let mut layer = Backbuffer::new(self.width as u32, self.height as u32);
        // Bila GPU yang menggambar, kartu cukup dicatat. Kartu app Android memakai gambar
        // layar yang sama dengan animasinya, jadi tidak diunggah dua kali.
        layer.list = self.gpu_frame.then(Default::default);
        let plane = std::mem::take(&mut self.app_plane);
        self.draw_layer(&mut layer, |os, l| {
            os.render_app(l, app);
            os.status_bar(l);
        });
        self.app_plane = plane;
        let recorded = layer.list.take();
        let (w, h) = self.kartu();
        let thumb = if recorded.is_none() { layer.capture_thumbnail(w as i32, h as i32) } else { Vec::new() };
        let live = self.android_fb_valid && self.android.launching_name.is_none();
        if let Some(t) = self.task_list.first_mut() {
            if t.pkg.is_some() && live {
                t.snapshot.clone_from(&self.android_fb.pixels);
            }
            t.thumb = thumb;
            t.live = recorded;
        }
    }

    fn daftar_kartu(&self) -> Vec<Kartu> {
        let semat = self.kadar_simpanan_baca::<Keadaan>().map_or(&[][..], |k| &k.semat);
        self.task_list
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let r = self.card_rect(i);
                Kartu {
                    nama: t.title.clone(),
                    ikon: t.app.icon(),
                    apk: self.ikon_apk(t).is_some(),
                    android: t.pkg.is_some(),
                    mb: t.pkg.as_ref().and_then(|p| self.stats.app.get(p).copied()).unwrap_or(0),
                    semat: semat.iter().any(|s| s.0 == t.app && s.1 == t.pkg),
                    kotak: [r.x / SKALA, r.y / SKALA, r.w / SKALA, r.h / SKALA],
                }
            })
            .collect()
    }

    fn ikon_apk(&self, t: &Task) -> Option<&[u32]> {
        let pkg = t.pkg.as_ref()?;
        self.android.apps.iter().find(|a| &a.package == pkg)?.icon.as_deref().map(Vec::as_slice)
    }

    fn ram(&self) -> Ram {
        let s = &self.stats;
        Ram { total: s.mem_total_mb, bebas: s.mem_total_mb.saturating_sub(s.mem_used_mb), mini: s.ui_rss_kb / 1024 }
    }

    pub(super) fn render_task_view(&mut self, bb: &mut Backbuffer) {
        let masuk = if cfg!(test) {
            None
        } else {
            self.kadar_simpanan_baca::<Keadaan>().and_then(|k| k.masuk_dari)
        };
        if let Some(mulai) = masuk {
            let t = mulai.elapsed().as_secs_f32() * 1000.0 / MASUK_TASKS_MS;
            if t >= 1.0 {
                self.simpanan::<Keadaan>().masuk_dari = None;
            } else {
                let e = mini_view::kurva(t.clamp(0.0, 1.0));
                let s = 1.12 - 0.12 * e;
                let (w, h) = (self.width as f32, self.height as f32);
                let rect = Rect { x: (w - w * s) * 0.5, y: (h - h * s) * 0.5, w: w * s, h: h * s };
                let alfa = (e * 255.0).round().clamp(0.0, 255.0) as u8;
                let mut layer = std::mem::replace(&mut self.screen_layer, Backbuffer::new(0, 0));
                if let Some(list) = &mut layer.list {
                    list.clear();
                }
                self.gambar_isi_task_view(&mut layer);
                super::anim::blit_scaled(bb, &layer, rect, 0, alfa);
                self.screen_layer = layer;
                return;
            }
        }
        self.gambar_isi_task_view(bb);
    }

    fn gambar_isi_task_view(&mut self, bb: &mut Backbuffer) {
        if !cfg!(test) {
            // Ambil hasil pengukuran background bila sudah selesai (non-blocking).
            let done = self
                .simpanan::<Keadaan>()
                .pending_stats
                .as_ref()
                .and_then(|rx| match rx.try_recv() {
                    Ok(s) => Some(Ok(s)),
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(Err(())),
                    Err(std::sync::mpsc::TryRecvError::Empty) => None,
                });
            if let Some(res) = done {
                self.simpanan::<Keadaan>().pending_stats = None;
                if let Ok(fresh) = res {
                    self.stats = fresh;
                }
            }
            let perlu = {
                let k = self.simpanan::<Keadaan>();
                k.pending_stats.is_none() && k.diukur.is_none_or(|t| t.elapsed() > Duration::from_secs(3))
            };
            if perlu {
                let mut snapshot = self.stats.clone();
                let started = self.started;
                let (tx, rx) = std::sync::mpsc::channel();
                self.simpanan::<Keadaan>().diukur = Some(Instant::now());
                self.simpanan::<Keadaan>().pending_stats = Some(rx);
                let _ = std::thread::Builder::new().stack_size(128 * 1024).spawn(move || {
                    snapshot.refresh(started);
                    snapshot.rinci();
                    let _ = tx.send(snapshot);
                });
            }
        }
        let (kartu, kini) = (self.daftar_kartu(), self.kartu_kini());
        let layar = (self.width as f32 / SKALA, self.height as f32 / SKALA);
        let d = data(&kartu, &self.ram(), kini, layar);
        self.pasang_gesture(bb, taskview(&d), 0, Aksi::Taskview, |_, a| match a {
            Aksi::Taskview(TaskviewAksi::Buka(i)) => MiniAction::TaskOpen(i as usize),
            a => MiniAction::Layar("taskview", a),
        });
        let (lebar, warna, ukuran) = (self.width as f32, self.tokens().accent, (self.width, self.height));
        for (i, (task, k)) in self.task_list.iter().zip(&kartu).enumerate() {
            let mut r = self.card_rect(i);
            if r.x > lebar || r.x + r.w < 0.0 {
                continue;
            }
            if let Some(px) = self.ikon_apk(task) {
                blit_icon(bb, px, r.x as i32 + 4, r.y as i32 - 56, 40);
            }
            if let Some((_, v)) = self.task_lift.filter(|l| l.0 == i) {
                // alasnya tertinggal selagi kartu diangkat
                bb.fill_rect(r.x as i32, r.y as i32, r.w as i32, r.h as i32, self.tokens().base_bg);
                r.y += v;
                bb.fill_squircle(r.x as i32, r.y as i32, r.w as i32, r.h as i32, SUDUT, self.tokens().card_solid);
            }
            isi_kartu(bb, task, r, ukuran, 255);
            if task.live.is_none() && task.thumb.is_empty() {
                self.icons.draw(bb, k.ikon, (r.x + r.w / 2.0) as i32, (r.y + r.h / 2.0) as i32, 96, warna);
            }
            if k.mb > 0 {
                isi_ram(bb, r, (k.mb as f32 / 1024.0).min(1.0), warna);
            }
        }
        self.gambar_terbang(bb);
    }

    fn gambar_terbang(&mut self, bb: &mut Backbuffer) {
        let ukuran = (self.width, self.height);
        let Some(k) = self.kadar_simpanan.get_mut(&std::any::TypeId::of::<Keadaan>()).and_then(|b| b.downcast_mut::<Keadaan>()) else { return };
        k.terbang.retain(|t| t.2.elapsed().as_secs_f32() < TERBANG);
        for (task, r, mulai) in &k.terbang {
            let t = mulai.elapsed().as_secs_f32() / TERBANG;
            // makin cepat ke atas, seperti cubic-bezier(.4,0,1,1)
            let e = t * t;
            let r = Rect { y: r.y - 520.0 * SKALA * e, ..*r };
            isi_kartu(bb, task, r, ukuran, ((1.0 - e) * 255.0) as u8);
        }
    }

    pub(super) fn mulai_masuk_tasks(&mut self) {
        if !cfg!(test) {
            self.simpanan::<Keadaan>().masuk_dari = Some(Instant::now());
        }
    }

    pub(super) fn kartu_terbang(&self) -> bool {
        self.kadar_simpanan_baca::<Keadaan>().is_some_and(|k| {
            !k.terbang.is_empty()
                || k.masuk_dari.is_some_and(|t| t.elapsed().as_secs_f32() * 1000.0 < MASUK_TASKS_MS)
        })
    }

    /// Kartu di bawah titik sentuh awal.
    fn card_at(&self, x: i32) -> Option<usize> {
        (0..self.task_list.len()).find(|&i| {
            let r = self.card_rect(i);
            x as f32 >= r.x && (x as f32) < r.x + r.w
        })
    }

    /// `y` berada di bilah RAM.
    fn di_bilah(&self, y: i32) -> bool {
        y >= self.height - (140.0 * SKALA) as i32
    }

    /// Kartu milik ruas RAM di bawah jari dibawa ke tengah.
    fn pilih_ruas(&mut self, x: i32) {
        let lebar = self.width as f32 / SKALA - 24.0;
        let f = (x as f32 / SKALA - 12.0) / lebar;
        let kena = ruas(&self.daftar_kartu(), &self.ram(), lebar).into_iter().find(|r| f >= r.2 && f <= r.2 + r.3);
        if let Some(i) = kena.and_then(|r| r.0) {
            self.task_scroll.target = i as f32 * self.pitch();
        }
    }

    pub(super) fn drag_tasks(&mut self, dx: i32, dy: i32, start_y: i32, scroll: f32, start_x: i32) {
        if self.di_bilah(start_y) {
            self.gestures.moved = true;
            return self.pilih_ruas(start_x + dx);
        }
        if dx.abs() > 14 || dy.abs() > 14 {
            self.gestures.moved = true;
        }
        if !self.gestures.moved {
            return;
        }
        let r = self.card_rect(0);
        let in_card = start_y as f32 >= r.y && (start_y as f32) < r.y + r.h;
        if self.task_lift.is_some() || (dy.abs() > dx.abs() && in_card) {
            let idx = self.task_lift.map(|l| l.0).or_else(|| self.card_at(start_x));
            if let Some(i) = idx {
                // ke bawah terasa berat
                self.task_lift = Some((i, dy as f32 / if dy > 0 { 6.0 } else { 1.0 }));
            }
        } else {
            let max = self.task_list.len().saturating_sub(1) as f32 * self.pitch();
            self.task_scroll.set_immediate((scroll - dx as f32).clamp(-120.0, max + 120.0));
        }
    }

    pub(super) fn release_tasks(&mut self, x: i32, y: i32, dx: i32, dy: i32) {
        if self.di_bilah(y - dy) {
            return self.pilih_ruas(x);
        }
        if let Some((i, lift)) = self.task_lift.take() {
            if lift < -80.0 * SKALA {
                self.close_task(i);
            }
            return;
        }
        if !self.gestures.moved {
            let hit = self.hits.iter().rev().find(|h| h.contains(x, y)).map(|h| h.action);
            match hit {
                // kartu di samping dibawa ke tengah dulu
                Some(MiniAction::TaskOpen(i)) if i != self.kartu_kini() => self.task_scroll.target = i as f32 * self.pitch(),
                Some(a) => self.dispatch(a),
                None => {}
            }
            return;
        }
        let pitch = self.pitch();
        let awal = ((self.task_scroll.value + dx as f32) / pitch).round();
        let langkah = if dx.abs() as f32 > 40.0 * SKALA { -(dx.signum() as f32) * (dx.abs() as f32 / pitch).round().max(1.0) } else { 0.0 };
        let max = self.task_list.len().saturating_sub(1) as f32;
        self.task_scroll.target = (awal + langkah).clamp(0.0, max) * pitch;
    }

    fn terbangkan(&mut self, idx: usize, tunda: Duration) {
        let r = self.card_rect(idx);
        let task = self.task_list.remove(idx);
        if task.app == MiniAppId::Android {
            if let Some(pkg) = task.pkg.as_deref() {
                if !self.android.pending_stop_pkgs.iter().any(|p| p == pkg) {
                    self.android.pending_stop_pkgs.push(pkg.to_string());
                }
                if self.android.active_pkg.as_deref() == Some(pkg) {
                    self.android.active_pkg = None;
                    self.android_fb_valid = false;
                }
            }
        }
        self.simpanan::<Keadaan>().terbang.push((task, r, Instant::now() + tunda));
    }

    pub(super) fn close_task(&mut self, idx: usize) {
        if idx >= self.task_list.len() {
            return;
        }
        self.terbangkan(idx, Duration::ZERO);
        // Kartu di kanan meluncur mengisi celah.
        let max = self.task_list.len().saturating_sub(1) as f32 * self.pitch();
        self.task_scroll.value -= self.pitch();
        self.task_scroll.target = (idx as f32 * self.pitch()).min(max);
        self.dirty = true;
    }

    /// "Close all": yang disematkan tetap terbuka.
    pub(super) fn tutup_semua_task(&mut self) {
        let semat: Vec<bool> = self.daftar_kartu().iter().map(|k| k.semat).collect();
        let tutup: Vec<usize> = (0..semat.len()).filter(|&i| !semat[i]).collect();
        for (n, &i) in tutup.iter().enumerate().rev() {
            self.terbangkan(i, JEDA * n as u32);
        }
        self.task_scroll.set_immediate(0.0);
        self.dirty = true;
    }

    /// Sematkan atau lepas app di tengah.
    pub(super) fn semat_task(&mut self) {
        let Some(t) = self.task_list.get(self.kartu_kini()) else { return };
        let k = (t.app, t.pkg.clone());
        let s = &mut self.simpanan::<Keadaan>().semat;
        match s.iter().position(|x| *x == k) {
            Some(i) => {
                s.remove(i);
            }
            None => s.push(k),
        }
        self.dirty = true;
    }

    /// Buka lalu tinggalkan app, untuk potret dan uji.
    #[cfg(test)]
    pub(super) fn contoh_task(&mut self, app: MiniAppId, pkg: Option<(&str, &str)>) {
        self.active_app = Some(app);
        self.android.active_pkg = pkg.map(|p| p.0.to_string());
        let title = pkg.map_or(app.title(), |p| p.1).to_string();
        let page = self.settings_page;
        let stack = if app == MiniAppId::Settings { self.settings_stack.clone() } else { Vec::new() };
        self.task_list.insert(0, Task { app, pkg: self.android.active_pkg.clone(), title, thumb: Vec::new(), live: None, snapshot: Vec::new(), page, stack, pivot: 0, scroll: 0 });
        if app != MiniAppId::Android {
            self.capture_thumbnail();
        }
        self.active_app = None;
    }
}
