//! Komponen Vector Icon Sheet Inspector (keyline 24x24 untuk seluruh ikon).

use crate::components::surface::draw_card;
use crate::icons::{MiniIcon, MiniIconCache};
use crate::painter::UiPainter;
use crate::tokens::UiTokens;
use crate::typography::{MiniFont, TypeScale};

#[allow(clippy::too_many_arguments)]
pub fn draw_icon_sheet(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    scroll_y: i32,
) -> i32 {
    let cols = 4;
    let gap = 10;
    let cw = (w - gap * (cols - 1)) / cols;
    let ch = 92;
    let total_rows = ((MiniIcon::ALL.len() as i32) + cols - 1) / cols;
    for (i, &ic) in MiniIcon::ALL.iter().enumerate() {
        let col = (i as i32) % cols;
        let row = (i as i32) / cols;
        let cx = x + col * (cw + gap);
        let cy = y + row * (ch + gap) - scroll_y;
        if cy + ch < y - 20 || cy > p.height() {
            continue;
        }
        draw_card(p, t, cx, cy, cw, ch);
        let kx = cx + (cw - 44) / 2;
        let ky = cy + 12;
        p.stroke_round_alpha(kx, ky, 44, 44, 8, t.divider, 70);
        icons.draw(p, ic, cx + cw / 2, ky + 22, 28, t.fg);
        let name = ic.name();
        let nw = p.text_width(font, name, TypeScale::MICRO);
        p.draw_text(font, cx + (cw - nw) / 2, cy + ch - 26, name, TypeScale::MICRO, t.fg_sec);
    }
    total_rows * (ch + gap)
}
