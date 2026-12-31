//! Penyusunan frame: layar dasar, lapisan animasi, overlay, dan chrome.

use mini_ui_kit::components::{draw_press_overlay, draw_scrollbar, HitRect};
use mini_ui_kit::{Radius, Scroller, Spring, UiTokens};

use crate::canvas::Backbuffer;

use super::anim::{blit_scaled, copy_offset, compose, Warp, Rect};
use super::chrome::{
    render_gesture_overlays, render_reach_banner, render_status_bar, render_thumb_map,
    StatusInfo,
};
use super::gestures::ActiveDrag;
use super::state::{MiniAction, MiniAppId};
use super::turnstile::{Turn, TurnKind, APP_ORIGIN, PERSPECTIVE, TILE_HIT, TILE_ORIGIN, TILE_SPREAD};
use super::{system, LayerUse, MiniOs, Owner, STATUS_H};

impl MiniOs {
    pub(super) fn tokens(&self) -> UiTokens {
        UiTokens::from_config(self.prefs.ui)
    }

    pub(super) fn full_rect(&self) -> Rect {
        Rect::new(0, 0, self.width, self.height)
    }

    pub(super) fn reach_offset(&self) -> i32 {
        if self.reach {
            210
        } else {
            0
        }
    }

    /// Pane Start (`apps == false`) atau All apps.
    pub(super) fn render_pane(&mut self, bb: &mut Backbuffer, apps: bool) {
        if apps {
            self.apps_max_scroll = self.gambar_app(bb);
            self.apps_scroll = self.apps_scroll.min(self.apps_max_scroll);
            return;
        }
        let first = self.tile_rects.len();
        self.gambar_start(bb);
        // mode edit tidak mendaftarkan rect: posisi terakhir yang dipakai animasi dibiarkan
        if self.tile_rects.len() > first {
            self.tile_home = self.tile_rects[first..].to_vec();
        }
    }

    /// Layar diam di bawah semua overlay.
    fn render_base(&mut self, bb: &mut Backbuffer) {
        if self.tasks_open {
            self.render_task_view(bb);
        } else if let Some(app) = self.active_app {
            self.render_app(bb, app);
        } else {
            self.render_pane(bb, self.in_apps);
        }
    }

    pub(super) fn status_bar(&mut self, bb: &mut Backbuffer) {
        let now = system::now_local(self.prefs.tz_hours, self.prefs.clock_24h);
        let t = self.tokens();
        let fsr_badge = match self.fsr_mode() {
            "off" => None,
            m => {
                let tag = if m == "ultra" { "UL" } else { "3T" };
                Some(match self.stats.fsr_fps {
                    Some(v) => format!("{tag} · {v} FPS"),
                    None => format!("FSR {tag}"),
                })
            }
        };
        let info = StatusInfo {
            time: &now.time,
            wifi: self.wifi && (self.hw.wifi_connected_ssid.is_some() || !self.hw.radio.has_wifi()),
            bluetooth: self.bt && self.hw.radio.has_bluetooth(),
            airplane: self.airplane,
            battery: self.hw.battery.as_ref().map(|b| (b.capacity_pct, b.charging)),
            fsr_badge,
        };
        // layar Kadar mengisi sampai tepi atas: status bar tanpa alas, seperti di mockup
        let start = self.active_app.is_none() && !self.tasks_open;
        let alas = if start || self.layar_kadar().is_some() {
            0
        } else if self.active_app == Some(MiniAppId::Android) {
            255
        } else {
            225
        };
        render_status_bar(bb, &mut self.fonts, &mut self.icons, &t, self.width, &info, &mut self.hits, alas);
    }

    /// Simpan layar tertentu ke layer (dipakai animasi). Hitbox-nya dibuang.
    pub(super) fn draw_layer(&mut self, layer: &mut Backbuffer, draw: impl FnOnce(&mut Self, &mut Backbuffer)) {
        let (hits, sliders, tiles) = (self.hits.len(), self.sliders.len(), self.tile_rects.len());
        draw(self, layer);
        self.hits.truncate(hits);
        self.sliders.truncate(sliders);
        self.tile_rects.truncate(tiles);
    }

    /// Simpan layar yang sedang tampil sebagai "layar lama" turnstile, sebelum state berubah.
    /// Tanpa status bar: di mockup jam dan ikonnya diam di atas layar yang berputar.
    fn potret_layar(&mut self, mut layer: Backbuffer) -> Backbuffer {
        if let Some(list) = &mut layer.list {
            list.clear();
        }
        // lubang bidang app Android tidak bisa ikut berputar
        let plane = std::mem::take(&mut self.app_plane);
        self.draw_layer(&mut layer, |os, l| os.render_base(l));
        self.app_plane = plane;
        layer
    }

    /// Layar lama untuk `TurnKind::Open`.
    pub(super) fn capture_under(&mut self) {
        let layer = std::mem::replace(&mut self.layer_a, Backbuffer::new(0, 0));
        self.layer_a = self.potret_layar(layer);
    }

    /// Layar lama untuk `TurnKind::Close`.
    pub(super) fn capture_closing(&mut self) {
        let layer = std::mem::replace(&mut self.layer_c, Backbuffer::new(0, 0));
        self.layer_c = self.potret_layar(layer);
    }

    pub(super) fn start_turn(&mut self, kind: TurnKind, app: MiniAppId) {
        self.transition = None;
        self.slide = None;
        self.layer_use = LayerUse::None;
        self.turn = Some(Turn::new(kind, app));
    }

    /// Lapisan: `a` = latar Start tanpa tile, `b` = Start dengan tile, `c` = app.
    /// Untuk `Open`: `a` = layar lama, `b` = latar polos.
    fn render_turn(&mut self, bb: &mut Backbuffer) {
        let Some(mut turn) = self.turn.take() else { return };
        let (mut a, mut b) = self.take_layers();
        let mut c = std::mem::replace(&mut self.layer_c, Backbuffer::new(0, 0));
        let home = turn.kind != TurnKind::Open;

        if !turn.ready {
            turn.ready = true;
            if home {
                let (hits, tiles) = (self.hits.len(), self.tile_rects.len());
                self.hide_tiles = true;
                self.render_pane(&mut a, false);
                self.hide_tiles = false;
                self.hits.truncate(hits);
                self.tile_rects.truncate(tiles);
                self.render_pane(&mut b, false);
                turn.home_hits = self.hits.split_off(hits);
                turn.tiles = self.tile_rects.split_off(tiles);
            }
            if !home {
                let base = self.tokens().base_bg;
                b.fill_rect(0, 0, self.width, self.height, base);
            }
            // app yang ditutup sudah dipotret sebelum keadaannya berubah
            if !matches!(turn.kind, TurnKind::TilesIn | TurnKind::Close) {
                let (hits, sliders) = (self.hits.len(), self.sliders.len());
                self.render_app(&mut c, turn.app);
                turn.app_hits = self.hits.split_off(hits);
                self.sliders.truncate(sliders);
            }
            // Waktu menyiapkan lapisan jangan memotong awal animasi.
            self.last_frame = std::time::Instant::now();
        }

        // Hindari tumpang-tindih semi-transparan antara tiles dan layar app:
        // - Launch: sembunyikan tiles begitu app mulai masuk (alpha > 0.15).
        // - Close : tunda tiles sampai sisa app hampir hilang (alpha < 0.20),
        //           lalu sembunyikan ghost app agar tidak tampak "ter-masking" tiles.
        let app_pose = turn.app_pose();
        let hidden = match turn.kind {
            TurnKind::Launch(_) => app_pose.is_some_and(|(_, alpha)| alpha > 0.15),
            TurnKind::Close => app_pose.is_some_and(|(_, alpha)| alpha >= 0.20),
            _ => false,
        };
        let mut warps = Vec::new();
        if home && !hidden {
            self.turn_tiles(&mut warps, &b, &turn);
        }
        // Titik pandang perspektif disamakan di tengah layar agar ayunan app dan tile selaras.
        let (w, h) = (self.width, self.height);
        let engsel = APP_ORIGIN * w as f32;
        let center = (w as f32 / 2.0, h as f32 / 2.0);
        let layar = |src, (angle, alpha)| {
            Warp::new((w, h), src, (0, 0, w, h), engsel, center, PERSPECTIVE, angle, alpha, 0)
        };
        if !home {
            warps.extend(layar(&a, turn.lama_pose()));
        }
        let show_app = match turn.kind {
            TurnKind::Close => app_pose.filter(|&(_, alpha)| alpha >= 0.20),
            _ => app_pose,
        };
        if let Some(pose) = show_app {
            warps.extend(layar(&c, pose));
        }
        compose(bb, if home { &a } else { &b }, &warps);
        drop(warps);

        // Ketukan selama animasi mengenai tujuan akhirnya.
        match turn.kind {
            TurnKind::Open => self.hits.extend_from_slice(&turn.app_hits),
            TurnKind::Launch(_) if turn.app_pose().is_some() => self.hits.extend_from_slice(&turn.app_hits),
            TurnKind::Launch(_) => {}
            TurnKind::Close | TurnKind::TilesIn => {
                self.hits.extend_from_slice(&turn.home_hits);
                self.tile_rects.extend_from_slice(&turn.tiles);
            }
        }
        self.layer_a = a;
        self.layer_b = b;
        self.layer_c = c;
        self.turn = Some(turn);
    }

    fn turn_tiles<'a>(&self, warps: &mut Vec<Warp<'a>>, layer: &'a Backbuffer, turn: &Turn) {
        // Titik pandang = tengah grid, dihitung dari semua tile termasuk yang di luar layar.
        let grid = self.kotak_semua_ubin();
        let atas = grid.iter().map(|r| r.2).min().unwrap_or(0);
        let bawah = grid.iter().map(|r| r.2 + r.4).max().unwrap_or(0);
        let center = (self.width as f32 / 2.0, (atas + bawah) as f32 / 2.0);

        // Jeda keluar sebanding jarak dari tile yang diketuk (0..140ms); tile itu sendiri 160ms.
        let tapped = match turn.kind {
            TurnKind::Launch(idx) => turn.tiles.iter().find(|r| r.0 == idx).copied(),
            _ => None,
        };
        let mid = |r: &(usize, i32, i32, i32, i32)| ((r.1 + r.3 / 2) as f32, (r.2 + r.4 / 2) as f32);
        let dist = |r: &(usize, i32, i32, i32, i32)| {
            tapped.as_ref().map_or(0.0, |t| (mid(r).0 - mid(t).0).hypot(mid(r).1 - mid(t).1))
        };
        let max = grid.iter().map(dist).fold(1.0f32, f32::max);

        for r in &turn.tiles {
            let delay = if tapped.is_some_and(|t| t.0 == r.0) { TILE_HIT } else { dist(r) / max * TILE_SPREAD };
            let (angle, alpha) = turn.tile_pose(r.0, delay);
            let &(_, x, y, w, h) = r;
            warps.extend(Warp::new(
                (self.width, self.height), layer, (x, y, w, h), x as f32 + TILE_ORIGIN * w as f32, center,
                PERSPECTIVE, angle, alpha, (crate::apps::ubin::RADIUS * mini_view::SKALA) as i32,
            ));
        }
    }

    fn take_layers(&mut self) -> (Backbuffer, Backbuffer) {
        (
            std::mem::replace(&mut self.layer_a, Backbuffer::new(0, 0)),
            std::mem::replace(&mut self.layer_b, Backbuffer::new(0, 0)),
        )
    }

    /// Kotak kartu yang mengikuti jari saat swipe-up dari app Android yang sedang hidup
    /// (gambarnya bidang panel sendiri, jadi hanya bisa mengecil). App lain: `ikuti_jari`.
    pub(super) fn drag_card(&self) -> Option<Rect> {
        let g = &self.gestures;
        if g.drag != ActiveDrag::BottomPill || self.active_app != Some(MiniAppId::Android) || self.android.active_pkg.is_none() || self.tasks_open {
            return None;
        }
        if g.dy > -40 || g.dy.abs() < g.dx.abs() {
            return None;
        }
        let k = ((-g.dy - 40) as f32 / 620.0).clamp(0.0, 1.0);
        let s = 1.0 - 0.52 * k;
        let (w, h) = (self.width as f32 * s, self.height as f32 * s);
        Some(Rect {
            x: (self.width as f32 - w) / 2.0 + g.dx as f32 * 0.6,
            y: (self.height as f32 - h) / 2.0 - 60.0 * k,
            w,
            h,
        })
    }

    /// Dua layer: `a` = latar, `b` = app yang di-zoom.
    fn render_zoom(&mut self, bb: &mut Backbuffer, app: MiniAppId, under_tasks: bool, fresh: bool, rect: Rect, alpha: u8) {
        let (mut under, mut card) = self.take_layers();
        if fresh {
            self.draw_layer(&mut under, |os, l| {
                if under_tasks {
                    os.render_task_view(l);
                } else {
                    os.render_pane(l, os.in_apps);
                }
                os.status_bar(l);
            });
            self.draw_layer(&mut card, |os, l| {
                os.render_app(l, app);
                os.status_bar(l);
            });
            // Waktu menyiapkan lapisan jangan memotong awal animasi.
            self.last_frame = std::time::Instant::now();
        }
        compose(bb, &under, &[]);
        let k = 1.0 - (rect.w / self.width as f32).clamp(0.0, 1.0);
        blit_scaled(bb, &card, rect, (44.0 * k) as i32 + 4, alpha);
        self.layer_a = under;
        self.layer_b = card;
    }

    /// Selagi kartu app Android mengikuti jari, panel sendiri yang mengecilkan buffer app:
    /// cukup dilubangi di tempat kartunya, tanpa salinan dan tetap hidup.
    fn shrink_app_plane(&mut self, bb: &mut Backbuffer, card: Rect, alpha: u8) {
        let Some(list) = &mut bb.list else { return };
        let (w, h) = (self.width as f32, self.height as f32);
        let (sx, sy) = (card.w / w, card.h / h);
        let app_h = self.height - STATUS_H - super::NAV_H;
        // Tempat app di dalam kartu, lalu dipotong ke layar (bidang panel tidak boleh keluar).
        let (x, y) = (card.x, card.y + STATUS_H as f32 * sy);
        let (x0, y0) = (x.max(0.0), y.max(0.0));
        let (x1, y1) = ((x + card.w).min(w), (y + app_h as f32 * sy).min(h));
        if x1 - x0 < 16.0 || y1 - y0 < 16.0 {
            return;
        }
        let dst = [x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32];
        let src = [((x0 - x) / sx) as i32, ((y0 - y) / sy) as i32, ((x1 - x0) / sx) as i32, ((y1 - y0) / sy) as i32];
        list.hole(dst[0], dst[1], dst[2], dst[3], alpha);
        self.app_rect = Some([src, dst]);
    }

    fn render_pager(&mut self, bb: &mut Backbuffer) {
        let (mut a, mut b) = self.take_layers();
        if self.layer_use != LayerUse::Pager {
            self.layer_use = LayerUse::Pager;
            self.draw_layer(&mut a, |os, l| os.render_pane(l, false));
            self.draw_layer(&mut b, |os, l| os.render_pane(l, true));
        }
        let off = (self.pager.value.clamp(0.0, 1.0) * self.width as f32) as i32;
        copy_offset(bb, &a, -off, 0);
        copy_offset(bb, &b, self.width - off, 0);
        self.layer_a = a;
        self.layer_b = b;
    }

    fn render_slide(&mut self, bb: &mut Backbuffer) {
        let Some((forward, p, ready)) = self.slide.as_ref().map(|s| (s.forward, s.p.value.clamp(0.0, 1.0), s.ready)) else { return };
        let (old, mut new) = self.take_layers();
        if !ready {
            if let Some(app) = self.active_app {
                self.draw_layer(&mut new, |os, l| {
                    os.render_app(l, app);
                    os.status_bar(l);
                });
            }
            if let Some(s) = self.slide.as_mut() {
                s.ready = true;
            }
            self.last_frame = std::time::Instant::now();
        }
        let w = self.width;
        let off = (p * w as f32) as i32;
        if forward {
            copy_offset(bb, &old, -off / 3, 0);
            copy_offset(bb, &new, w - off, 0);
        } else {
            copy_offset(bb, &new, -(w - off) / 3, 0);
            copy_offset(bb, &old, off, 0);
        }
        self.layer_a = old;
        self.layer_b = new;
    }

    pub fn render(&mut self, bb: &mut Backbuffer) {
        // Lapisan transisi ikut mencatat bila layar digambar GPU.
        for layer in [&mut self.layer_a, &mut self.layer_b, &mut self.layer_c, &mut self.screen_layer] {
            match (&bb.list, &layer.list) {
                (Some(_), None) => layer.list = Some(Default::default()),
                (None, Some(_)) => layer.list = None,
                _ => {}
            }
        }
        self.gpu_frame = bb.list.is_some();
        self.kadar_animasi = false;
        self.app_rect = None;
        self.hits.clear();
        self.atas.clear();
        self.sliders.clear();
        self.tile_rects.clear();
        self.notes.rects.clear();
        self.text_area = None;
        self.content.rows.clear();
        self.text_stops.clear();
        if self.screen_off {
            bb.fill_rect(0, 0, self.width, self.height, 0);
            return;
        }

        // Thumbnail Task View diambil di sini: pada titik ini runner sudah menyalin frame Android.
        // Ditunda sampai animasi selesai (~20 ms kerja), kecuali Task View sudah diminta.
        let moving = self.turn.is_some() || self.transition.is_some() || self.slide.is_some() || self.drag_card().is_some();
        if self.pending_thumb && (self.tasks_open || !moving) {
            self.flush_thumbnail();
        }

        if let Some(tr) = self.transition.as_ref() {
            let e = tr.p.value.clamp(0.0, 1.0);
            let rect = Rect::lerp(tr.from, tr.to, e);
            let alpha = (tr.alpha.0 + (tr.alpha.1 - tr.alpha.0) * e).clamp(0.0, 1.0);
            let (app, under_tasks, ready) = (tr.app, tr.under_tasks, tr.ready);
            let fresh = !ready || self.layer_use != LayerUse::Transition;
            self.layer_use = LayerUse::Transition;
            let alpha = (alpha * 255.0) as u8;
            let on_plane = self.app_plane && self.android_shrinking();
            // Bidang app: kartunya tidak digambar di sini, cukup latar lalu dilubangi.
            self.render_zoom(bb, app, under_tasks, fresh, rect, if on_plane { 0 } else { alpha });
            if on_plane {
                self.shrink_app_plane(bb, rect, alpha);
            }
            if let Some(tr) = self.transition.as_mut() {
                tr.ready = true;
            }
            self.pill(bb);
            return;
        }
        if let (Some(rect), Some(app)) = (self.drag_card(), self.active_app) {
            let fresh = self.layer_use != LayerUse::Drag;
            self.layer_use = LayerUse::Drag;
            self.render_zoom(bb, app, false, fresh, rect, 255);
            if app == MiniAppId::Android && self.app_plane {
                self.shrink_app_plane(bb, rect, 255);
            }
            self.pill(bb);
            return;
        }
        if self.slide.is_some() {
            self.render_slide(bb);
            self.pill(bb);
            return;
        }

        let paging = self.active_app.is_none() && !self.tasks_open && (self.pager.value > 0.004 && self.pager.value < 0.996);
        // Lock screen yang diam menutupi semuanya, jadi layar di bawahnya tidak perlu digambar.
        // Saat panel/search sedang meluncur masuk/keluar, layar di bawahnya tetap terlihat.
        let covered = (!self.kadar_tumpuk.is_empty() && !self.tumpuk_bergerak())
            || self.locked && self.lock.value >= -0.5 && self.turn.is_none();
        if self.turn.is_some() {
            self.render_turn(bb);
        } else if paging {
            self.render_pager(bb);
        } else {
            if matches!(self.layer_use, LayerUse::Pager | LayerUse::Drag) {
                self.layer_use = LayerUse::None;
            }
            if !covered {
                self.render_screen_base(bb);
            }
        }
        if self.reach && !self.tasks_open {
            let t = self.tokens();
            render_reach_banner(bb, &mut self.fonts, &t, self.width, &mut self.hits);
        }
        if !self.locked {
            self.status_bar(bb);
        }

        if self.kb_field.is_some() {
            self.render_keyboard(bb);
        }

        if self.thumb_map {
            render_thumb_map(bb, &mut self.fonts, self.width, self.height);
        }

        if self.locked {
            self.hits.clear();
            self.sliders.clear();
            let mut curtain = std::mem::replace(&mut self.screen_layer, Backbuffer::new(0, 0));
            let kosong = curtain.list.as_ref().is_some_and(|l| l.as_bytes().is_empty());
            let diam = self.lock.value >= -0.5 && self.lock.target >= 0.0;
            let siap = self.kadar_layar == "lock" && !kosong && curtain.list.is_some();
            if diam || !siap {
                if let Some(list) = &mut curtain.list {
                    list.clear();
                }
                self.gambar_layar("lock", &mut curtain);
            }
            copy_offset(bb, &curtain, 0, self.lock.value as i32);
            self.screen_layer = curtain;
        }

        if !self.locked {
            self.scroll_indicators(bb);
        }
        self.render_viewer(bb);
        self.render_pin(bb);
        self.render_tumpuk(bb);
        // Di atas lock screen juga: menu daya harus bisa dibuka selagi terkunci.
        self.render_modal(bb);
        if self.daya_terbuka() {
            self.gambar_layar("power", bb);
            self.status_bar(bb);
        }
        if !self.locked || !self.kadar_tumpuk.is_empty() {
            self.gambar_lepas("toast", bb);
            self.render_heads_up(bb);
        }
        self.gambar_lepas("volume", bb);
        self.press_feedback(bb);
        self.pill(bb);

        // Peredup perangkat lunak hanya bila tidak ada backlight sungguhan.
        if self.hw.backlight.is_none() && self.prefs.brightness < 100 {
            let dim = (((100 - self.prefs.brightness) * 180) / 100).clamp(0, 180) as u8;
            bb.fill_rect_alpha(0, 0, self.width, self.height, 0x000000, dim);
        }
    }

    /// Di jalur GPU layar dasar direkam ke lapisan sendiri: selama isinya sama (tirai,
    /// keyboard, atau menu bergerak di atasnya), GPU memakai tekstur yang sudah jadi.
    fn render_screen_base(&mut self, bb: &mut Backbuffer) {
        // Lubang bidang app tidak boleh berada di lapisan: alpha-nya harus sampai ke panel.
        // Tanpa lapisan di atasnya, menggambar langsung lebih murah (mis. saat gulir).
        let covered = self.kb_field.is_some() || self.modal.is_some();
        if bb.list.is_none() || self.app_plane || !covered {
            self.render_base(bb);
            return;
        }
        let mut layer = std::mem::replace(&mut self.screen_layer, Backbuffer::new(0, 0));
        if let Some(list) = &mut layer.list {
            list.clear();
        }
        self.render_base(&mut layer);
        if let (Some(list), Some(content)) = (&mut bb.list, &layer.list) {
            let source = list.layer(content);
            let (w, h) = (self.width, self.height);
            let corners = mini_gfx::flat(0.0, 0.0, w as f32, h as f32);
            list.quad(source, (0, 0, w, h), corners, 0, 255, true);
        }
        self.screen_layer = layer;
    }

    /// Ada animasi yang jalannya sudah pasti (jari tidak sedang menggerakkannya).
    /// `pager` dan `locked` sengaja tidak ikut `render_ahead`:
    /// - `pager` langsung meluncur via cached `layer_a`/`layer_b` tanpa freeze ~150 ms.
    /// - `locked` harus maju bersama `self.lock.step()` di `tick()` (kalau masuk
    ///   `render_ahead`, tirai lockscreen beku sampai seluruh frame turn selesai).
    pub fn animating_ahead(&self) -> bool {
        let finger = self.owner == Owner::Gesture && self.gestures.moved;
        !finger
            && !self.locked
            && (self.turn.as_ref().is_some_and(|t| !t.dipegang())
                || self.slide.is_some()
                || self.transition.is_some())
    }

    /// Sisa animasi sebagai deretan frame `[panjang u32][daftar]`, satu per refresh layar,
    /// untuk diputar program GPU sendiri. Keadaan animasi dikembalikan sesudahnya.
    pub fn render_ahead(&mut self, bb: &mut Backbuffer) -> Option<Vec<u8>> {
        if !self.animating_ahead() {
            return None;
        }
        let speed = self.prefs.speed;
        let step = super::FRAME * 1000.0 / speed.multiplier();
        let tiles = self.tiles.len();
        let saved = (
            self.turn.as_ref().map(|t| (t.t, t.jari)),
            self.pager,
            self.slide.as_ref().map(|s| s.p),
            self.transition.as_ref().map(|t| t.p),
        );
        let mut lists: Vec<Vec<u8>> = Vec::new();
        let mut more = true;
        let mut aborted = false;
        let mut budget_t0: Option<std::time::Instant> = None;
        while more && lists.len() < 60 {
            if let Some(list) = &mut bb.list {
                list.clear();
            }
            self.render(bb);
            lists.push(bb.list.as_ref()?.as_bytes().to_vec());
            // Mulai hitung budget setelah frame pertama selesai menyiapkan layer_a/b/c.
            // Bila terlalu lambat (> 6 ms), batalkan pra-render agar frame pertama langsung tampil
            // lewat jalur GPU asinkron biasa — dan WAJIB pulihkan state `saved` di bawah.
            let t0 = *budget_t0.get_or_insert_with(std::time::Instant::now);
            if t0.elapsed().as_millis() >= 6 {
                aborted = true;
                break;
            }

            more = false;
            if let Some(turn) = self.turn.as_mut() {
                more |= turn.maju(step, tiles);
            }
            more |= self.pager.step(super::FRAME, speed);
            if let Some(s) = self.slide.as_mut() {
                more |= s.p.step(super::FRAME, speed) && s.p.value < 0.995;
            }
            if let Some(t) = self.transition.as_mut() {
                more |= t.p.step(super::FRAME, speed) && t.p.value < 0.995;
            }
        }
        if let (Some(turn), Some(t)) = (self.turn.as_mut(), saved.0) {
            (turn.t, turn.jari) = t;
        }
        self.pager = saved.1;
        if let (Some(s), Some(p)) = (self.slide.as_mut(), saved.2) {
            s.p = p;
        }
        if let (Some(t), Some(p)) = (self.transition.as_mut(), saved.3) {
            t.p = p;
        }
        if aborted {
            mini_gfx::DrawList::rollback_layers();
            return None;
        }

        let mut textures = mini_gfx::DrawList::take_textures();
        let mut out = Vec::new();
        for list in lists {
            out.extend_from_slice(&((textures.len() + list.len()) as u32).to_le_bytes());
            out.append(&mut textures);
            out.extend_from_slice(&list);
        }
        Some(out)
    }

    fn pill(&mut self, bb: &mut Backbuffer) {
        let t = self.tokens();
        render_gesture_overlays(bb, &mut self.fonts, &mut self.icons, &t, self.width, self.height, &self.gestures);
    }

    /// Scrollbar selagi daftar bergerak, dan cahaya tepi saat mentok.
    fn scroll_indicators(&mut self, bb: &mut Backbuffer) {
        if self.tasks_open || self.jump_open || self.turn.is_some() {
            return;
        }
        let (value, max) = self.scroll_state();
        let dragging = self.owner == Owner::Gesture && self.gestures.moved;
        let edge = self.scroller.edge;
        if max <= 0 || !(dragging || self.scroller.moving() || edge != 0.0) {
            return;
        }
        let t = self.tokens();
        let view = (0, STATUS_H, self.width, self.height - STATUS_H - super::NAV_H);
        draw_scrollbar(bb, &t, view, view.3 + max, value);
        let glow = (edge.abs() / Scroller::EDGE_MAX * 26.0) as i32;
        for i in 0..glow {
            let alpha = (90 * (glow - i) / glow) as u8;
            let y = if edge < 0.0 { view.1 + i } else { view.1 + view.3 - 1 - i };
            bb.fill_rect_alpha(0, y, self.width, 1, t.accent, alpha);
        }
    }

    fn press_feedback(&mut self, bb: &mut Backbuffer) {
        let Some((px, py)) = self.press else { return };
        if self.gestures.moved || matches!(self.owner, Owner::Keyboard | Owner::Slider(..)) || py < STATUS_H {
            return;
        }
        let hit: Option<HitRect<MiniAction>> = self.hits.iter().rev().find(|h| h.contains(px, py)).copied();
        if let Some(h) = hit {
            if h.w < self.width {
                let t = self.tokens();
                draw_press_overlay(bb, &t, (h.x, h.y, h.w, h.h), Radius::TILE);
            }
        }
    }

    /// Spring 0→1 standar untuk transisi.
    pub(super) fn ramp() -> Spring {
        let mut p = Spring::gentle(0.0);
        p.target = 1.0;
        p
    }
}
