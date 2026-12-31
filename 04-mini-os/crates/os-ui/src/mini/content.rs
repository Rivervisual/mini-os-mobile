//! Konten interaktif: baris Tasks (geser & urutkan), galeri dan penampil gambar, media,
//! tarik-untuk-muat-ulang, riwayat baterai, dan bagian yang bisa dilipat.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use mini_ui_kit::components::{
    draw_media_controls, draw_pull_indicator, Area, HitRect,
    Viewport, SWIPE_ACTION_PX,
};
use mini_ui_kit::MiniIcon;
#[cfg(test)]
use mini_ui_kit::WallpaperStyle;
use os_hal::service::HwCommand;

use crate::canvas::Backbuffer;

use super::anim::{blit_pixels, Rect};
#[cfg(test)]
use super::chrome::render_wallpaper;
use super::modal::{pilihan, ModalKind, Snack, Undo};
use super::painter_adapter::BackbufferFont;
use super::state::{MiniAction, MiniAppId, SettingsPage, TaskEntry};
use super::{MiniOs, Owner, SliderKind};

const ROW_STEP: i32 = 104;
const HOLD_DRAG: Duration = Duration::from_millis(450);
const DOUBLE_TAP: Duration = Duration::from_millis(350);
pub(super) const PULL_PX: i32 = 140;
const REFRESH_SHOWN: Duration = Duration::from_millis(900);
#[allow(dead_code)] // dipakai lagi setelah audio jalan (tahap C)
const TRACK_SECS: u32 = 215;
const HISTORY: usize = 120;

pub(super) struct Picture {
    pub name: String,
    w: i32,
    h: i32,
    pixels: Vec<u32>,
}

#[derive(Default)]
pub(super) struct Content {
    /// (indeks tugas, area) baris yang sedang tergambar.
    pub rows: Vec<(usize, Area)>,
    pub row_press: Option<(usize, i32, i32)>,
    pub swipe: Option<(usize, i32)>,
    /// (indeks sekarang, y jari) baris yang sedang diseret.
    pub reorder: Option<(usize, i32)>,
    pub pictures: Vec<Picture>,
    pub viewer: Option<(usize, Viewport)>,
    last_tap: Option<(Instant, i32, i32)>,
    pub pull: i32,
    refreshing: Option<Instant>,
    pub battery_history: Vec<u8>,
    /// Bit ke-i menyala = bagian ke-i tertutup.
    pub collapsed: u8,
    pub chart_tip: Option<usize>,
    pub scan_at: Option<Instant>,
}

fn load_png(path: &Path) -> Option<Picture> {
    let mut decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    // Gambar raksasa bisa menghabiskan RAM HP.
    let (w, h) = (reader.info().width, reader.info().height);
    if w == 0 || h == 0 || w > 4096 || h > 4096 {
        return None;
    }
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let step = info.color_type.samples();
    let pixels = buf[..info.buffer_size()]
        .chunks_exact(step)
        .map(|c| {
            let (r, g, b) = if step < 3 { (c[0], c[0], c[0]) } else { (c[0], c[1], c[2]) };
            u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
        })
        .collect();
    let name = path.file_name()?.to_string_lossy().into_owned();
    Some(Picture { name, w: w as i32, h: h as i32, pixels })
}

impl MiniOs {
    pub(super) fn photo_dir(&self) -> PathBuf {
        self.conf_path.parent().unwrap_or(Path::new(".")).join("photos")
    }

    /// PNG di folder foto, lalu wallpaper bawaan. Hanya untuk menguji penampil.
    #[cfg(test)]
    pub(super) fn load_pictures(&mut self) {
        let mut files: Vec<PathBuf> = std::fs::read_dir(self.photo_dir())
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
            .collect();
        files.sort();
        let mut pictures: Vec<Picture> = files.iter().take(12).filter_map(|p| load_png(p)).collect();
        let t = self.tokens();
        for style in WallpaperStyle::ALL {
            let mut bb = Backbuffer::new(360, 640);
            render_wallpaper(&mut bb, style, self.prefs.ui.theme, t.accent);
            pictures.push(Picture { name: format!("{} wallpaper", style.label()), w: 360, h: 640, pixels: bb.pixels });
        }
        self.content.pictures = pictures;
    }

    pub(super) fn view_picture(&mut self, idx: usize) {
        if idx < self.content.pictures.len() {
            self.close_keyboard();
            self.content.viewer = Some((idx, Viewport::default()));
        }
    }

    /// File PNG dibuka di penampil, bukan sebagai teks.
    pub(super) fn view_file(&mut self, path: &Path) -> bool {
        if !path.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")) {
            return false;
        }
        let Some(picture) = load_png(path) else { return false };
        self.content.pictures = vec![picture];
        self.view_picture(0);
        true
    }

    pub(super) fn render_viewer(&mut self, bb: &mut Backbuffer) {
        let Some((idx, view)) = self.content.viewer else { return };
        let Some(pic) = self.content.pictures.get(idx) else { return };
        let (w, h) = (self.width, self.height);
        bb.fill_rect(0, 0, w, h, 0);
        let r = view.rect((0, 0, w, h), (pic.w, pic.h));
        blit_pixels(bb, &pic.pixels, pic.w, pic.h, Rect::new(r.0, r.1, r.2, r.3), 0, 255);
        self.hits.clear();
        self.sliders.clear();
        if view.zoom <= 1.0 {
            bb.fill_rect_alpha(0, 0, w, 96, 0, 140);
            let mut font = BackbufferFont(&mut self.fonts);
            use mini_ui_kit::UiPainter;
            bb.draw_text(&mut font, 32, 36, &pic.name, 28, 0xFFFFFF);
            self.icons.draw(bb, MiniIcon::Close, w - 52, 48, 36, 0xFFFFFF);
            self.hits.push(HitRect::new(w - 104, 0, 104, 96, MiniAction::CloseViewer));
        }
    }

    /// Sentuhan selagi penampil terbuka: ketuk ganda zoom, seret geser, geser samping ganti.
    pub(super) fn viewer_release(&mut self, sx: i32, sy: i32, x: i32, y: i32) {
        let frame = (0, 0, self.width, self.height);
        let count = self.content.pictures.len();
        let Some((idx, view)) = self.content.viewer.as_mut() else { return };
        let (dx, dy) = (x - sx, y - sy);
        if dx.abs() < 16 && dy.abs() < 16 {
            if view.zoom <= 1.0 && y < 96 && x > self.width - 104 {
                self.content.viewer = None;
                return;
            }
            let double = self.content.last_tap.is_some_and(|(at, px, py)| {
                at.elapsed() < DOUBLE_TAP && (px - x).abs() < 60 && (py - y).abs() < 60
            });
            self.content.last_tap = (!double).then(|| (Instant::now(), x, y));
            if double {
                let pic = &self.content.pictures[*idx];
                view.double_tap(frame, (pic.w, pic.h), x, y);
            }
        } else if view.zoom <= 1.0 {
            if dy > 200 && dy > dx.abs() {
                self.content.viewer = None;
            } else if dx < -120 && *idx + 1 < count {
                *idx += 1;
            } else if dx > 120 && *idx > 0 {
                *idx -= 1;
            }
        }
    }

    pub(super) fn viewer_drag(&mut self, dx: i32, dy: i32) {
        let frame = (0, 0, self.width, self.height);
        let Some((idx, view)) = self.content.viewer.as_mut() else { return };
        if let Some(pic) = self.content.pictures.get(*idx).filter(|_| view.zoom > 1.0) {
            view.drag(frame, (pic.w, pic.h), dx, dy);
        }
    }

    // ---- Tasks ----------------------------------------------------------------------

    pub(super) fn add_task(&mut self) {
        let text = self.new_task.trim().to_string();
        if !text.is_empty() {
            self.tasks.push(TaskEntry { text, done: false });
            self.new_task.clear();
        }
    }

    pub(super) fn remove_task(&mut self, idx: usize) {
        if idx < self.tasks.len() {
            let task = self.tasks.remove(idx);
            self.toast = None;
            self.snack = Some(Snack::new("Task deleted".into(), Undo::Task(idx, task)));
        }
    }

    /// Jari bergerak sesudah menekan baris: mendatar = geser aksi.
    pub(super) fn row_move(&mut self, x: i32, y: i32) -> bool {
        let Some((idx, sx, sy)) = self.content.row_press else { return false };
        let (dx, dy) = (x - sx, y - sy);
        if dx.abs() > 24 && dx.abs() > dy.abs() * 2 {
            self.content.row_press = None;
            self.press = None;
            self.gestures = Default::default();
            self.content.swipe = Some((idx, dx));
            self.owner = Owner::RowSwipe { x: sx };
            return true;
        }
        if dy.abs() > 24 {
            self.content.row_press = None;
        }
        false
    }

    pub(super) fn row_hold(&mut self) -> bool {
        let Some((idx, _, y)) = self.content.row_press else { return false };
        // Urutan hanya bisa diubah saat semua tugas terlihat.
        if self.pressed_at.elapsed() < HOLD_DRAG || self.app_pivot != 0 || self.gestures.moved {
            return false;
        }
        self.content.row_press = None;
        self.press = None;
        self.gestures = Default::default();
        self.content.reorder = Some((idx, y));
        self.owner = Owner::RowDrag;
        true
    }

    pub(super) fn reorder_to(&mut self, y: i32) {
        let Some((idx, _)) = self.content.reorder else { return };
        let Some(&(_, top)) = self.content.rows.first() else { return };
        let target = ((y - top.1) / ROW_STEP).clamp(0, self.tasks.len() as i32 - 1) as usize;
        if target != idx {
            let task = self.tasks.remove(idx);
            self.tasks.insert(target, task);
        }
        self.content.reorder = Some((target, y));
    }

    pub(super) fn swipe_release(&mut self) {
        let Some((idx, dx)) = self.content.swipe.take() else { return };
        if dx <= -SWIPE_ACTION_PX {
            self.remove_task(idx);
        } else if dx >= SWIPE_ACTION_PX {
            self.dispatch(MiniAction::TaskToggle(idx));
        }
    }

    // ---- Media ----------------------------------------------------------------------

    #[allow(dead_code)] // dipakai lagi setelah audio jalan (tahap C)
    pub(super) fn render_media_controls(&mut self, bb: &mut Backbuffer, x: i32, y: i32, w: i32) {
        let t = self.tokens();
        let pct = self.media_prog as i32;
        let clock = |s: u32| format!("{}:{:02}", s / 60, s % 60);
        let elapsed = clock(TRACK_SECS * pct.clamp(0, 100) as u32 / 100);
        let font = &mut BackbufferFont(&mut self.fonts);
        let hits = draw_media_controls(bb, font, &t, (x, y, w, 210), self.media_playing, pct, &elapsed, &clock(TRACK_SECS));
        for (a, action) in [(hits.prev, MiniAction::MediaPrev), (hits.play, MiniAction::MediaToggle), (hits.next, MiniAction::MediaNext)] {
            self.hits.push(HitRect::new(a.0, a.1, a.2, a.3, action));
        }
        self.sliders.push((SliderKind::Media, hits.seek.0, hits.seek.1, hits.seek.2));
    }

    // ---- Tarik untuk muat ulang -----------------------------------------------------

    pub(super) fn can_pull(&self) -> bool {
        match self.active_app {
            Some(MiniAppId::Settings) => self.settings_page == SettingsPage::Wifi,
            Some(MiniAppId::Files) => self.berkas_dibuka().is_none(),
            _ => false,
        }
    }

    pub(super) fn refresh_content(&mut self) {
        match self.active_app {
            Some(MiniAppId::Settings) => self.send_hw(HwCommand::ScanWifi),
            Some(MiniAppId::Files) => self.files.refresh(),
            _ => return,
        }
        self.content.refreshing = Some(Instant::now());
    }

    pub(super) fn step_refresh(&mut self) -> bool {
        let scanning = self.content.scan_at.is_some_and(|at| at.elapsed() < Duration::from_secs(5)) && self.hw.wifi_networks.is_empty();
        let Some(at) = self.content.refreshing else { return scanning };
        if at.elapsed() >= REFRESH_SHOWN {
            self.content.refreshing = None;
        }
        true
    }

    pub(super) fn render_pull(&mut self, bb: &mut Backbuffer, top: i32) {
        let t = self.tokens();
        let pull = self.content.pull;
        if let Some(at) = self.content.refreshing {
            let turn = at.elapsed().as_secs_f32().fract();
            draw_pull_indicator(bb, &t, self.width / 2, top + 56, 1.0, Some(turn));
        } else if pull > 16 {
            let cy = top + (pull / 2).min(70);
            draw_pull_indicator(bb, &t, self.width / 2, cy, pull as f32 / PULL_PX as f32, None);
        }
    }

    // ---- Tempat di Files --------------------------------------------------------------

    fn places(&self) -> Vec<(MiniIcon, &'static str, PathBuf)> {
        let home = self.conf_path.parent().unwrap_or(Path::new(".")).to_path_buf();
        vec![
            (MiniIcon::Phone, "Device", PathBuf::from("/")),
            (MiniIcon::Settings, "System settings", home),
            (MiniIcon::Photos, "Photos", self.photo_dir()),
            (MiniIcon::Files, "Temporary", std::env::temp_dir()),
        ]
    }

    pub(super) fn open_places(&mut self) {
        let items = self.places().iter().enumerate().map(|(i, p)| pilihan(p.0, p.1, MiniAction::GoFolder(i as u8))).collect();
        self.open_modal(ModalKind::Drawer { title: "Places", items });
    }

    pub(super) fn go_place(&mut self, idx: u8) {
        let Some((_, name, dir)) = self.places().into_iter().nth(usize::from(idx)) else { return };
        if !dir.is_dir() {
            self.show_toast(format!("{name} folder not found"));
            return;
        }
        self.files.pergi(dir);
        self.app_scroll = 0;
    }

    // ---- Riwayat baterai ------------------------------------------------------------

    pub(super) fn sample_battery(&mut self) {
        let Some(pct) = self.hw.battery.as_ref().map(|b| b.capacity_pct) else { return };
        let history = &mut self.content.battery_history;
        history.push(pct);
        if history.len() > HISTORY {
            history.remove(0);
        }
    }
}
