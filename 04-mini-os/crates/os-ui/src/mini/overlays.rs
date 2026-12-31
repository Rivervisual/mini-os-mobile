//! Papan ketik yang naik dari bawah.

use crate::canvas::Backbuffer;

use super::keyboard;
use super::MiniOs;

impl MiniOs {
    /// `MO.kb`: papan naik dari bawah.
    pub(super) fn kb_masuk(&self) -> f32 {
        self.kb_sejak.map_or(1.0, |t| mini_view::kurva((t.elapsed().as_secs_f32() / 0.3).min(1.0)))
    }

    pub(super) fn render_keyboard(&mut self, bb: &mut Backbuffer) {
        let top = keyboard::top(self.height);
        self.hits.retain(|r| r.y + r.h <= top);
        self.gambar_lepas("keyboard", bb);
        self.render_text_tools(bb);
    }
}
