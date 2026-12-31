//! Kerangka app (hero + isi yang bisa digulir + dek tombol bawah) dan isi tiap app.

use mini_ui_kit::components::{
    draw_hero, draw_pivot_row, HitRect,
};
use mini_ui_kit::MiniIcon;

use crate::canvas::Backbuffer;

use super::painter_adapter::BackbufferFont;
use super::settings::{row, segmented, Tail};
use super::state::{MiniAction, MiniAppId, SettingsPage};
use super::ui::Ui;
use super::{MiniOs, NAV_H, STATUS_H};


/// Salin frame Android ke bawah status bar.
fn blit_rows(bb: &mut Backbuffer, src: &[u32], src_w: i32, view_h: i32, plane: bool) {
    blit_rows_alpha(bb, src, src_w, view_h, plane, 255);
}

fn blit_rows_alpha(bb: &mut Backbuffer, src: &[u32], src_w: i32, view_h: i32, plane: bool, alpha: u8) {
    if let Some(list) = &mut bb.list {
        if plane {
            list.hole(0, super::STATUS_H, src_w, view_h, 255);
            return;
        }
        let rows = view_h.min(src.len() as i32 / src_w.max(1));
        if rows > 0 && src_w > 0 {
            // Hanya terlihat selagi app mengecil atau berputar: setengah resolusi cukup,
            // dan unggahannya empat kali lebih ringan (3,3 MB butuh ~150 ms).
            let (w, h) = (src_w / 2, rows / 2);
            let half: Vec<u32> = (0..h).flat_map(|y| (0..w).map(move |x| src[((y * 2) * src_w + x * 2) as usize])).collect();
            let source = mini_gfx::DrawList::stream_image(&half, w, h);
            let corners = mini_gfx::flat(0.0, super::STATUS_H as f32, src_w as f32, rows as f32);
            list.quad(source, (0, 0, w, h), corners, 0, alpha, true);
        }
        return;
    }
    let copy_w = src_w.min(bb.width) as usize;
    let rows = (src.len() as i32 / src_w.max(1)).min(view_h);
    for y in 0..rows {
        let s = (y * src_w) as usize;
        let d = ((y + STATUS_H) * bb.width) as usize;
        bb.pixels[d..d + copy_w].copy_from_slice(&src[s..s + copy_w]);
    }
}

fn pivots(app: MiniAppId) -> &'static [&'static str] {
    match app {
        MiniAppId::Clock => &["Timer", "Stopwatch", "Alarms"],
        _ => &[],
    }
}

pub(super) fn file_icon(name: &str) -> MiniIcon {
    let ext = name.rsplit_once('.').map_or(String::new(), |(_, e)| e.to_ascii_lowercase());
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" => MiniIcon::FileImage,
        "mp3" | "ogg" | "wav" | "flac" => MiniIcon::FileAudio,
        "mp4" | "mkv" | "webm" => MiniIcon::FileVideo,
        "zip" | "gz" | "xz" | "apk" => MiniIcon::FileZip,
        "pdf" => MiniIcon::FilePdf,
        "rs" | "c" | "h" | "py" | "sh" | "toml" | "json" => MiniIcon::FileCode,
        "txt" | "md" | "log" | "conf" => MiniIcon::FileText,
        _ => MiniIcon::File,
    }
}

/// Ikon garis untuk app Android yang dikenal.
pub(super) fn ikon_android(paket: &str) -> MiniIcon {
    match paket {
        p if p.contains("browser") || p.contains("chrome") || p.contains("firefox") => MiniIcon::Globe,
        p if p.contains("aurora") || p.contains("vending") || p.contains("fdroid") => MiniIcon::Store,
        _ => MiniIcon::Android,
    }
}

impl MiniOs {
    /// Layar Kadar dipilih dari `active_app`, jadi app yang sudah ditinggalkan (kartu Task View,
    /// kartu yang mengecil) digambar seolah masih aktif.
    pub(super) fn render_app(&mut self, bb: &mut Backbuffer, app: MiniAppId) {
        let aktif = self.active_app.replace(app);
        let tasks = std::mem::take(&mut self.tasks_open);
        self.render_app_aktif(bb, app);
        self.active_app = aktif;
        self.tasks_open = tasks;
    }

    fn render_app_aktif(&mut self, bb: &mut Backbuffer, app: MiniAppId) {
        let t = self.tokens();
        let (w, h) = (self.width, self.height);
        bb.fill_rect(0, 0, w, h, t.base_bg);
        if app == MiniAppId::Android && self.android.active_pkg.is_some() {
            self.render_android_surface(bb);
            return;
        }
        if let Some(layar) = self.layar_app() {
            self.render_kadar(bb, layar);
            return;
        }
        let (pad, cw) = (24, w - 48);
        let hero_y = STATUS_H + self.reach_offset();
        let (title, sub) = (app.title(), app.subtitle());
        let hero_h = 134;
        let body_top = hero_y + hero_h;
        // Dek hanya berisi tab; kembali dan Start lewat gesture (58px terbawah zona pill).
        let tabs = pivots(app);
        let deck_h = if tabs.is_empty() { 58 } else { 128 };
        let deck_y = h - deck_h;
        let first_hit = self.hits.len();
        let y = body_top + 12 - self.app_scroll;

        let content = match app {
            MiniAppId::Android => self.render_android_list(bb, pad, y, cw),
            MiniAppId::Terminal => {
                let typing = (self.kb_field == Some(super::state::Field::Terminal)).then_some(self.caret);
                let bottom = if typing.is_some() { super::keyboard::top(h) } else { deck_y };
                let mut ui = Ui { bb, fonts: &mut self.fonts, icons: &mut self.icons, t, hits: &mut self.hits };
                let (used, found) = self.term.render(&mut ui, pad, y, cw, bottom, typing);
                if typing.is_some() {
                    self.text_area = Some((super::state::Field::Terminal, found.text));
                    self.text_stops = found.stops;
                }
                used
            }
            MiniAppId::SystemInfo => self.render_system_info(bb, pad, y, cw),
            _ => self.render_body(bb, app, pad, y, cw),
        };
        self.app_max_scroll = (content + 36 - (deck_y - body_top)).max(0);
        self.app_scroll = self.app_scroll.min(self.app_max_scroll);

        // Tutup bagian isi yang tergulir ke balik header & dek, beserta hitbox-nya.
        bb.fill_rect(0, 0, w, body_top, t.base_bg);
        let mut i = first_hit;
        while i < self.hits.len() {
            let r = self.hits[i];
            let mid = r.y + r.h / 2;
            if mid < body_top || mid >= deck_y {
                self.hits.remove(i);
            } else {
                i += 1;
            }
        }
        self.sliders.retain(|s| s.2 >= body_top && s.2 + 44 <= deck_y);
        self.content.rows.retain(|r| r.1 .1 >= body_top && r.1 .1 + r.1 .3 <= deck_y);
        self.render_pull(bb, body_top);

        let mut bf = BackbufferFont(&mut self.fonts);
        draw_hero(bb, &mut bf, &mut self.icons, &t, pad, hero_y - 8, cw, &title, &sub, Some(app.icon()), false);

        bb.fill_rect(0, deck_y, w, deck_h, t.base_bg);
        if !tabs.is_empty() {
            bb.fill_rect(0, deck_y, w, deck_h, t.card_solid);
            bb.fill_rect_alpha(0, deck_y, w, 1, t.stroke, t.stroke_alpha);
            for (px, py, pw, ph, idx) in draw_pivot_row(bb, &mut bf, &t, pad, deck_y + 10, cw, 52, tabs, self.app_pivot) {
                self.hits.push(HitRect::new(px, py, pw, ph, MiniAction::SetPivot(idx)));
            }
        }
    }

    fn render_system_info(&mut self, bb: &mut Backbuffer, x: i32, y: i32, w: i32) -> i32 {
        let t = self.tokens();
        let report = self.hw.hw_report.clone();
        let s = self.stats.clone();
        let mut ui = Ui { bb, fonts: &mut self.fonts, icons: &mut self.icons, t, hits: &mut self.hits };
        let memory = if s.mem_total_mb == 0 { "Unavailable".to_string() } else { format!("{} of {} MB used", s.mem_used_mb, s.mem_total_mb) };
        let mut cy = row(&mut ui, x, y, w, Some(MiniIcon::Layers), "Memory", &memory, Tail::None, None);
        cy = row(&mut ui, x, cy, w, Some(MiniIcon::Layers), "Compressed swap (zram)", &format!("{} MB", s.zram_total_mb), Tail::None, None);
        cy = row(&mut ui, x, cy, w, Some(MiniIcon::Cpu), "UI memory", &format!("{} MB", s.ui_rss_kb / 1024), Tail::None, None);
        cy = row(&mut ui, x, cy, w, Some(MiniIcon::Clock), "Uptime", &format!("{} h {} min", s.uptime_secs / 3600, (s.uptime_secs / 60) % 60), Tail::None, None);
        cy += 8;
        for line in report.lines() {
            ui.text_fit(x + 4, cy, w - 8, line, 20, t.fg_sec);
            cy += 30;
        }
        cy - y
    }

    fn render_android_surface(&mut self, bb: &mut Backbuffer) {
        let (w, h) = (self.width, self.height);
        let view_h = h - STATUS_H - NAV_H;
        // Satu layar loading terpadu (tanpa fallback teks polos "Waiting for Android...").
        // Bila snapshot terakhir ada, tampilkan snapshot yang sudah di-blur sekali + overlay kaca + progres %.
        let loading = self.android.launching_name.is_some() || !self.android_fb_valid;
        if loading {
            if self.resume_frame.as_ref().is_some_and(|f| f.len() == self.android_fb.pixels.len()) {
                if let Some(frame) = &self.resume_frame {
                    // `plane = false` agar snapshot ter-blur benar-benar dikirim ke GPU, bukan diganti `list.hole`.
                    blit_rows(bb, frame, self.android_fb.width, view_h, false);
                    bb.fill_rect_alpha(0, STATUS_H, w, view_h, 0x090D16, 150);
                }
            } else {
                bb.fill_rect_alpha(0, STATUS_H, w, view_h, 0x0B0E18, 255);
            }
            self.gambar_layar("membuka", bb);
        } else {
            blit_rows(bb, &self.android_fb.pixels, self.android_fb.width, view_h, self.app_plane);
            // Animasi unblur/fade-out halus (GPU alpha quad) di atas app live saat baru siap.
            if self.android.unblur_fade > 0.0 {
                if self.resume_frame.as_ref().is_some_and(|f| f.len() == self.android_fb.pixels.len()) {
                    if let Some(frame) = &self.resume_frame {
                        let t = self.android.unblur_fade.clamp(0.0, 1.0);
                        let eased = t * t; // ease-out halus menuju bening
                        let alpha = (eased * 255.0).round() as u8;
                        let veil = (eased * 150.0).round() as u8;
                        if alpha > 0 {
                            blit_rows_alpha(bb, frame, self.android_fb.width, view_h, false, alpha);
                            bb.fill_rect_alpha(0, STATUS_H, w, view_h, 0x090D16, veil);
                        }
                    }
                }
            }
        }
    }

    fn render_android_list(&mut self, bb: &mut Backbuffer, x: i32, y: i32, w: i32) -> i32 {
        let t = self.tokens();
        let mut ui = Ui { bb, fonts: &mut self.fonts, icons: &mut self.icons, t, hits: &mut self.hits };
        let mut cy = y;
        if self.android.apps.is_empty() {
            cy = row(&mut ui, x, cy, w, Some(MiniIcon::Android), "No Android apps found", "Container data is not available", Tail::None, None);
        }
        for (i, app) in self.android.apps.iter().enumerate() {
            let top = cy;
            let icon = app.icon.as_ref().filter(|p| p.len() == 64 * 64);
            let fallback = if icon.is_none() { Some(MiniIcon::Android) } else { Some(MiniIcon::Check) };
            if icon.is_none() {
                cy = row(&mut ui, x, cy, w, fallback, &app.name, &app.package, Tail::Chevron, Some(MiniAction::AndroidLaunch(i)));
            } else {
                cy = row(&mut ui, x, cy, w, None, &format!("          {}", app.name), &format!("              {}", app.package), Tail::Chevron, Some(MiniAction::AndroidLaunch(i)));
            }
            if let Some(px) = icon {
                for iy in 0..64 {
                    for ix in 0..64 {
                        let p = px[(iy * 64 + ix) as usize];
                        ui.bb.fill_rect_alpha(x + 16 + ix, top + 17 + iy, 1, 1, p & 0xFF_FFFF, (p >> 24) as u8);
                    }
                }
            }
        }
        cy += 8;
        cy = segmented(&mut ui, x, cy, w, &[("Android settings", false, MiniAction::Settings(SettingsPage::Android))]);
        cy - y
    }

    /// Keadaan kosong: kartu dengan ikon, judul, dan alasannya.
    fn render_body(&mut self, bb: &mut Backbuffer, app: MiniAppId, x: i32, y: i32, w: i32) -> i32 {
        let t = self.tokens();
        let mut ui = Ui { bb, fonts: &mut self.fonts, icons: &mut self.icons, t, hits: &mut self.hits };
        match app {
            _ => {
                ui.card(x, y, w, 260);
                ui.icon(app.icon(), x + w / 2, y + 90, 72, t.fg_ter);
                ui.text_center(x + w / 2, y + 160, "Not built yet", 32, t.fg);
                ui.text_center(x + w / 2, y + 208, app.subtitle(), 22, t.fg_sec);
                260
            }
        }
    }
}
