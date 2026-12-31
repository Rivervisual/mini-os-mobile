//! Notifikasi dari kejadian OS: kartu melayang (heads-up) dan daftar di panel cepat (`kadar/panel.rs`).
//! Notifikasi app Android belum masuk; itu butuh jembatan di container.

use std::time::Instant;

use mini_ui_kit::components::Area;
use mini_ui_kit::MiniIcon;

use crate::canvas::Backbuffer;

use super::state::{MiniAction, MiniAppId};
use super::{system, MiniOs};

const KEEP: usize = 20;
/// Geser mendatar sejauh ini menghapus kartu.
const DISMISS_X: i32 = 180;

pub(super) struct Note {
    pub id: u32,
    pub(super) icon: MiniIcon,
    pub(super) app: MiniAppId,
    pub title: String,
    pub(super) body: String,
    /// Kapan datang, detik epoch.
    pub(super) sejak: u64,
}

#[derive(Default)]
pub(super) struct Notes {
    /// Terbaru di depan.
    pub list: Vec<Note>,
    next_id: u32,
    /// (id, sejak kapan tampil).
    pub heads_up: Option<(u32, Instant)>,
    /// (id, area) kartu yang sedang tergambar, untuk digeser.
    pub rects: Vec<(u32, Area)>,
    /// (id, geseran x, geseran y) kartu yang sedang ditarik jari.
    pub drag: Option<(u32, i32, i32)>,
}

impl MiniOs {
    pub fn push_android_notification(&mut self, pkg: &str, title: &str, body: &str) {
        if self.opsi("notif_android", 0) == 0 {
            return;
        }
        let heading = if title.is_empty() { pkg } else { title };
        self.notify(MiniAppId::Settings, heading, body);
    }

    pub(super) fn notify(&mut self, app: MiniAppId, title: &str, body: &str) {
        let muted = self.focus || self.quiet_now();
        let notes = &mut self.notes;
        notes.next_id += 1;
        let id = notes.next_id;
        // Kejadian yang sama tidak menumpuk.
        notes.list.retain(|n| n.title != title || n.body != body);
        notes.list.insert(0, Note { id, icon: app.icon(), app, title: title.into(), body: body.into(), sejak: system::epoch_secs() });
        notes.list.truncate(KEEP);
        if !muted {
            notes.heads_up = Some((id, Instant::now()));
        }
        self.dirty = true;
    }

    fn quiet_now(&self) -> bool {
        let hour = ((system::epoch_secs() as i64 + i64::from(self.prefs.tz_hours) * 3600).rem_euclid(86_400) / 3600) as u8;
        self.prefs.quiet.is_some_and(|(from, to)| if from <= to { hour >= from && hour < to } else { hour >= from || hour < to })
    }

    pub(super) fn open_note(&mut self, id: u32) {
        let Some(app) = self.notes.list.iter().find(|n| n.id == id).map(|n| n.app) else { return };
        self.remove_note(id);
        self.dispatch(MiniAction::CloseOverlays);
        self.dispatch(MiniAction::OpenApp(app));
    }

    pub(super) fn remove_note(&mut self, id: u32) {
        self.notes.list.retain(|n| n.id != id);
        if self.notes.heads_up.is_some_and(|h| h.0 == id) {
            self.notes.heads_up = None;
        }
    }

    pub(super) fn clear_notes(&mut self) {
        self.notes.list.clear();
        self.notes.heads_up = None;
    }

    /// Jari dilepas sesudah menggeser kartu sejauh `(dx, dy)`.
    pub(super) fn release_note(&mut self, id: u32, dx: i32, dy: i32) {
        self.notes.drag = None;
        let heads_up = self.notes.heads_up.is_some_and(|h| h.0 == id);
        if dx.abs() > DISMISS_X {
            self.remove_note(id);
        } else if heads_up && dy < -40 {
            // Geser ke atas hanya menyingkirkan kartu melayang; tetap ada di daftar.
            self.notes.heads_up = None;
        } else if dx.abs() < 16 && dy.abs() < 16 {
            self.open_note(id);
        }
    }

    pub(super) fn step_heads_up(&mut self) -> bool {
        let Some((_, mulai)) = self.notes.heads_up else { return false };
        if mulai.elapsed().as_secs_f32() >= super::kadar::kartu::UMUR && self.notes.drag.is_none() {
            self.notes.heads_up = None;
        }
        true
    }

    pub(super) fn render_heads_up(&mut self, bb: &mut Backbuffer) {
        if self.locked || self.pin.is_some() || self.modal.is_some() || self.panel_terbuka() {
            return;
        }
        self.gambar_lepas("kartu", bb);
    }
}
