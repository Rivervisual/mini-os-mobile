//! Mode Offline Charging (`androidboot.mode=charger`) untuk Mini OS.
//! - TIDAK menyalakan DockDroid / GPU compositor agar baterai cepat terisi & tampil instan (<0.2s).
//! - UI selaras token Kadar (`#16171b`, `#212227`, `#60cdff`) dengan grid petak 4x5 ala `boot.html` / GitHub.
//! - Animasi gelombang halus 30 FPS memakai dirty-rect (`present_rows_to_fb`) hanya pada area grid.
//! - Mendukung Multi-Touch Protocol B (`TouchUp`) maupun pointer (`Up`) untuk "TAP TO BOOT OS"
//!   (atau sinyal `boot-os` lewat USB debug `172.16.42.1:2323`).

use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use os_ui::canvas::{Backbuffer, FontEngine};

use crate::fb_device::FbDevice;
use crate::input::{InputManager, PointerEvent};

const FLAG_BOOT_OS: &str = "/run/charger_boot_os";

// Token warna Kadar (`04-mini-os/crates/os-ui/ui/token.css`).
const COL_BASE: u32 = 0x16171B;
const COL_CARD: u32 = 0x212227;
const COL_FG: u32 = 0xFFFFFF;
const COL_SEC: u32 = 0xB8BCC6;
const COL_TER: u32 = 0x7A7F8B;
const COL_ACC_BLUE: u32 = 0x60CDFF;
const COL_ACC_GREEN: u32 = 0x33CC55;
const COL_ACC_WARN: u32 = 0xF09609;
const COL_ACC_BAD: u32 = 0xFF99A4;

const GRID_COLS: i32 = 4;
const GRID_ROWS: i32 = 5;
const GRID_TOTAL: usize = (GRID_COLS * GRID_ROWS) as usize;

/// Benar bila bootloader mengirim `androidboot.mode=charger` di `/proc/cmdline`
/// dan kabel charger/USB sedang terhubung.
pub fn should_enter_charger_mode() -> bool {
    let cmdline = fs::read_to_string("/proc/cmdline").unwrap_or_default();
    if !cmdline.contains("androidboot.mode=charger") {
        return false;
    }
    os_hal::power::is_charger_connected()
}

/// Menurunkan clock CPU ke mode hemat daya agar suhu dingin & pengisian baterai lebih cepat.
fn set_powersave_clocks() {
    os_hal::perf::set_cpu_powersave();
}

#[derive(Clone, PartialEq, Eq)]
struct BatteryInfo {
    capacity: i32,
    voltage_mv: i32,
    current_ma: i32,
    input_ma: i32,
    status: String,
    usb_online: bool,
}

fn read_battery() -> BatteryInfo {
    match os_hal::power::read_battery_detail() {
        Some(d) => BatteryInfo {
            capacity: d.capacity_pct as i32,
            voltage_mv: d.voltage_mv,
            current_ma: d.current_ma,
            input_ma: d.input_ma,
            status: d.status,
            usb_online: d.usb_online,
        },
        None => BatteryInfo {
            capacity: 0,
            voltage_mv: 0,
            current_ma: 0,
            input_ma: 0,
            status: "UNKNOWN".to_string(),
            usb_online: os_hal::power::is_charger_connected(),
        },
    }
}

fn lerp_rgb(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    let r = (((a >> 16) & 0xFF) as f32 * inv + ((b >> 16) & 0xFF) as f32 * t) as u32;
    let g = (((a >> 8) & 0xFF) as f32 * inv + ((b >> 8) & 0xFF) as f32 * t) as u32;
    let bl = ((a & 0xFF) as f32 * inv + (b & 0xFF) as f32 * t) as u32;
    (r << 16) | (g << 8) | bl
}

fn accent_for(info: &BatteryInfo) -> u32 {
    if info.status.eq_ignore_ascii_case("Full") || info.capacity >= 80 {
        COL_ACC_GREEN
    } else if info.capacity >= 20 {
        COL_ACC_BLUE
    } else if info.capacity >= 10 {
        COL_ACC_WARN
    } else {
        COL_ACC_BAD
    }
}

struct GridLayout {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    cell: i32,
    gap: i32,
    radius: i32,
}

impl GridLayout {
    fn compute(screen_w: i32, screen_h: i32) -> Self {
        let cell = (screen_w / 10).clamp(42, 108);
        let gap = (cell / 5).max(8);
        let radius = (cell / 7).max(6);
        let w = GRID_COLS * cell + (GRID_COLS - 1) * gap;
        let h = GRID_ROWS * cell + (GRID_ROWS - 1) * gap;
        let x = (screen_w - w) / 2;
        let y = (screen_h * 18 / 100).max(110);
        Self { x, y, w, h, cell, gap, radius }
    }
}

/// Gambar grid petak 4x5 (ala `boot.html` / GitHub contributions).
/// Terisi dari bawah ke atas (5% per sel) dengan gelombang cahaya halus saat charging.
fn draw_grid(bb: &mut Backbuffer, g: &GridLayout, info: &BatteryInfo, accent: u32, phase: f32) {
    bb.fill_rect(g.x - 4, g.y - 4, g.w + 8, g.h + 8, COL_BASE);

    let pct = info.capacity.clamp(0, 100) as f32;
    let filled_f = (pct / 100.0) * (GRID_TOTAL as f32);
    let filled = filled_f.floor() as usize;
    let frac = filled_f - (filled as f32);
    let charging = info.usb_online || info.status.eq_ignore_ascii_case("Charging");
    let is_full = info.status.eq_ignore_ascii_case("Full") || info.capacity >= 100;

    for row_bottom in 0..GRID_ROWS {
        let py = g.y + (GRID_ROWS - 1 - row_bottom) * (g.cell + g.gap);
        for col in 0..GRID_COLS {
            let idx = (row_bottom * GRID_COLS + col) as usize;
            let px = g.x + col * (g.cell + g.gap);

            // Gelombang halus naik dari bawah ke atas + sedikit kemiringan diagonal (efek hidup).
            let wave_arg = phase * 3.0 - (row_bottom as f32) * 0.72 - (col as f32) * 0.25;
            let wave = 0.5 + 0.5 * wave_arg.sin();

            let color = if is_full {
                let glow = if charging { 0.78 + 0.22 * wave } else { 0.92 };
                lerp_rgb(COL_CARD, accent, glow)
            } else if idx < filled {
                let base_level = 0.52 + 0.42 * ((idx as f32) / (GRID_TOTAL as f32));
                let level = if charging {
                    (base_level * 0.72) + 0.28 * wave
                } else {
                    base_level
                };
                lerp_rgb(COL_CARD, accent, level)
            } else if idx == filled && (frac > 0.02 || charging) {
                let pulse = if charging {
                    0.26 + 0.62 * (0.5 + 0.5 * (phase * 4.2).sin())
                } else {
                    frac.max(0.18)
                };
                lerp_rgb(COL_CARD, accent, pulse)
            } else if charging {
                // Sel kosong ikut mendapat pantulan sangat tipis agar grid tetap terasa hidup.
                let shimmer = 0.04 + 0.08 * wave * ((row_bottom as f32 + 1.0) / (GRID_ROWS as f32));
                lerp_rgb(COL_CARD, accent, shimmer)
            } else {
                COL_CARD
            };

            bb.fill_squircle(px, py, g.cell, g.cell, g.radius, color);
        }
    }
}

fn draw_slider(
    bb: &mut Backbuffer,
    fonts: &mut FontEngine,
    rect: (i32, i32, i32, i32),
    accent: u32,
    progress: f32,
) {
    let (bx, by, bw, bh) = rect;
    let p = progress.clamp(0.0, 1.0);
    let pad = 8;
    let thumb_h = bh - pad * 2;
    let thumb_w = (thumb_h + 16).min(bw / 3);
    let max_travel = (bw - pad * 2 - thumb_w).max(1);
    let thumb_x = bx + pad + ((max_travel as f32) * p) as i32;
    let track_r = 24;
    let thumb_r = 18;

    // Clear area slider sebelum gambar ulang (dirty-rect aman).
    bb.fill_rect(bx - 4, by - 4, bw + 8, bh + 8, COL_BASE);
    bb.fill_squircle_bordered(bx, by, bw, bh, track_r, COL_CARD, lerp_rgb(COL_CARD, accent, 0.35 + 0.55 * p));

    // Jejak warna aksen di belakang thumb.
    if p > 0.01 {
        let trail_w = (thumb_x - bx + thumb_w / 2).clamp(thumb_r * 2, bw - pad);
        let trail_col = lerp_rgb(COL_CARD, accent, 0.24 + 0.22 * p);
        bb.fill_squircle(bx + 2, by + 2, trail_w, bh - 4, track_r - 2, trail_col);
    }

    // Label memudar halus seiring thumb digeser.
    let fade = (1.0 - p * 1.45).clamp(0.0, 1.0);
    if fade > 0.04 {
        let lbl = "SWIPE TO BOOT";
        let sz = 22u16;
        let lw = fonts.measure_width(lbl, sz) as i32;
        let lx = bx + thumb_w + pad + ((bw - thumb_w - pad * 2 - lw) / 2);
        let col = lerp_rgb(COL_CARD, COL_FG, fade);
        bb.draw_text_aa(fonts, lx, by + (bh - sz as i32) / 2, lbl, sz, col);
    }

    // Thumb slider warna aksen dengan tanda `>>`.
    bb.fill_squircle(thumb_x, by + pad, thumb_w, thumb_h, thumb_r, accent);
    let arrow = ">>";
    let asz = 26u16;
    let aw = fonts.measure_width(arrow, asz) as i32;
    bb.draw_text_aa(
        fonts,
        thumb_x + (thumb_w - aw) / 2,
        by + pad + (thumb_h - asz as i32) / 2,
        arrow,
        asz,
        0x071018,
    );
}

fn draw_full_scene(
    bb: &mut Backbuffer,
    fonts: &mut FontEngine,
    w: i32,
    h: i32,
    g: &GridLayout,
    info: &BatteryInfo,
    accent: u32,
    phase: f32,
    btn_rect: (i32, i32, i32, i32),
    slider_progress: f32,
) {
    bb.fill_rect(0, 0, w, h, COL_BASE);

    // Header tipis
    let hdr = if info.usb_online {
        "OFFLINE CHARGING  ·  USB"
    } else {
        "OFFLINE CHARGING"
    };
    let hdr_sz = (w / 32).clamp(18, 28) as u16;
    let hw = fonts.measure_width(hdr, hdr_sz) as i32;
    bb.draw_text_aa(fonts, (w - hw) / 2, (g.y - 68).max(40), hdr, hdr_sz, COL_TER);

    // Grid petak 4x5
    draw_grid(bb, g, info, accent, phase);

    // Angka persen besar gaya .herob Kadar
    let pct_txt = format!("{}%", info.capacity);
    let pct_sz = (w / 6).clamp(80, 148) as u16;
    let pct_y = g.y + g.h + (h / 24).max(32);
    let pw = fonts.measure_width(&pct_txt, pct_sz) as i32;
    bb.draw_text_aa(fonts, (w - pw) / 2, pct_y, &pct_txt, pct_sz, COL_FG);

    // Info tegangan & arus
    let vline = format!(
        "{}.{:02} V   BAT {}{}mA   IN {}mA",
        info.voltage_mv / 1000,
        (info.voltage_mv % 1000) / 10,
        if info.current_ma >= 0 { "+" } else { "" },
        info.current_ma,
        info.input_ma
    );
    let info_sz = (w / 31).clamp(18, 26) as u16;
    let info_y = pct_y + (pct_sz as i32) + 18;
    let vw = fonts.measure_width(&vline, info_sz) as i32;
    bb.draw_text_aa(fonts, (w - vw) / 2, info_y, &vline, info_sz, COL_SEC);

    // Status kecil beraksen
    let st = info.status.to_uppercase();
    let st_sz = (w / 34).clamp(16, 24) as u16;
    let sw = fonts.measure_width(&st, st_sz) as i32;
    bb.draw_text_aa(fonts, (w - sw) / 2, info_y + (info_sz as i32) + 16, &st, st_sz, accent);

    // Slider deck bawah: geser ke kanan >=75% untuk boot OS (anti kepencet!).
    draw_slider(bb, fonts, btn_rect, accent, slider_progress);
}

fn slider_geometry(rect: (i32, i32, i32, i32)) -> (i32, i32, i32) {
    let (bx, _, bw, bh) = rect;
    let pad = 8;
    let thumb_w = (bh - pad * 2 + 16).min(bw / 3);
    let max_travel = (bw - pad * 2 - thumb_w).max(1);
    (bx + pad, thumb_w, max_travel)
}

/// Menjalankan layar charging hemat daya sampai user menggeser slider "SWIPE TO BOOT" >=75%
/// (atau file `/run/charger_boot_os` dibuat lewat USB debug).
pub fn run_charger_loop() {
    println!("[charger] Memasuki mode Offline Charging (Kadar Grid UI + Swipe to Boot).");
    set_powersave_clocks();
    let _ = fs::remove_file(FLAG_BOOT_OS);

    let Ok(mut fb) = FbDevice::open() else {
        println!("[charger] /dev/fb0 tidak tersedia, lanjut boot OS.");
        return;
    };
    let w = fb.width as i32;
    let h = fb.height as i32;
    let mut bb = Backbuffer::new(fb.width, fb.height);
    let mut fonts = FontEngine::new();
    let mut input = InputManager::open_all();
    let mut events = Vec::new();

    let grid = GridLayout::compute(w, h);
    let btn_w = (w - 48).min(560).max(260);
    let btn_h = 92;
    let btn_x = (w - btn_w) / 2;
    let btn_y = h - btn_h - 68;
    let btn_rect = (btn_x, btn_y, btn_w, btn_h);
    let (thumb_home_x, thumb_w, max_travel) = slider_geometry(btn_rect);

    let t0 = Instant::now();
    let mut last_poll = Instant::now() - Duration::from_secs(10);
    let mut last_anim = Instant::now() - Duration::from_secs(1);
    let mut info = read_battery();
    let mut need_full = true;
    let mut slider_dirty = false;
    let mut dragging_id: Option<i32> = None; // Some(-1) = pointer mouse, Some(id) = Touch slot
    let mut drag_grab_offset: i32 = 0;
    let mut progress: f32 = 0.0;

    loop {
        if Path::new(FLAG_BOOT_OS).exists() {
            let _ = fs::remove_file(FLAG_BOOT_OS);
            println!("[charger] Sinyal boot OS diterima via USB debug.");
            break;
        }

        input.poll_events(w, h, &mut events);
        let mut exit_to_os = false;
        for (_, ev) in &events {
            match *ev {
                PointerEvent::TouchDown { id, x, y } if dragging_id.is_none() => {
                    let in_band = y >= btn_y - 24 && y <= btn_y + btn_h + 24;
                    let thumb_x = thumb_home_x + ((max_travel as f32) * progress) as i32;
                    if in_band && x >= thumb_x - 32 && x <= thumb_x + thumb_w + 40 {
                        dragging_id = Some(id);
                        drag_grab_offset = x - thumb_x;
                    }
                }
                PointerEvent::Down { x, y } if dragging_id.is_none() => {
                    let in_band = y >= btn_y - 24 && y <= btn_y + btn_h + 24;
                    let thumb_x = thumb_home_x + ((max_travel as f32) * progress) as i32;
                    if in_band && x >= thumb_x - 32 && x <= thumb_x + thumb_w + 40 {
                        dragging_id = Some(-1);
                        drag_grab_offset = x - thumb_x;
                    }
                }
                PointerEvent::TouchMove { id, x, .. } if dragging_id == Some(id) => {
                    let next_p = ((x - drag_grab_offset - thumb_home_x) as f32 / max_travel as f32).clamp(0.0, 1.0);
                    if (next_p - progress).abs() > 0.002 {
                        progress = next_p;
                        slider_dirty = true;
                    }
                }
                PointerEvent::Move { x, .. } if dragging_id == Some(-1) => {
                    let next_p = ((x - drag_grab_offset - thumb_home_x) as f32 / max_travel as f32).clamp(0.0, 1.0);
                    if (next_p - progress).abs() > 0.002 {
                        progress = next_p;
                        slider_dirty = true;
                    }
                }
                PointerEvent::TouchUp { id, x, .. } if dragging_id == Some(id) => {
                    dragging_id = None;
                    let final_p = ((x - drag_grab_offset - thumb_home_x) as f32 / max_travel as f32).clamp(0.0, 1.0);
                    progress = final_p;
                    slider_dirty = true;
                    if progress >= 0.75 {
                        progress = 1.0;
                        exit_to_os = true;
                        break;
                    }
                }
                PointerEvent::Up { x, .. } if dragging_id == Some(-1) => {
                    dragging_id = None;
                    let final_p = ((x - drag_grab_offset - thumb_home_x) as f32 / max_travel as f32).clamp(0.0, 1.0);
                    progress = final_p;
                    slider_dirty = true;
                    if progress >= 0.75 {
                        progress = 1.0;
                        exit_to_os = true;
                        break;
                    }
                }
                _ => {}
            }
        }
        if exit_to_os {
            let accent = accent_for(&info);
            draw_slider(&mut bb, &mut fonts, btn_rect, accent, 1.0);
            let y0 = (btn_y - 4).max(0) as usize;
            let y1 = (btn_y + btn_h + 4).min(h) as usize;
            let stride = fb.stride;
            let bpp = fb.bpp;
            bb.present_rows_to_fb(fb.pixels_mut(), stride, bpp, y0, y1);
            fb.pan();
            println!("[charger] Swipe to boot selesai -> lanjut boot Rust OS + DockDroid.");
            break;
        }

        // Spring-back halus bila jari dilepas sebelum 75%.
        if dragging_id.is_none() && progress > 0.0 {
            progress = (progress * 0.76 - 0.015).max(0.0);
            slider_dirty = true;
        }

        if last_poll.elapsed() >= Duration::from_secs(1) {
            last_poll = Instant::now();
            let next = read_battery();
            if next != info {
                info = next;
                need_full = true;
            }
        }

        let phase = t0.elapsed().as_secs_f32();
        let accent = accent_for(&info);
        let charging = info.usb_online || info.status.eq_ignore_ascii_case("Charging");

        if need_full {
            need_full = false;
            slider_dirty = false;
            last_anim = Instant::now();
            draw_full_scene(&mut bb, &mut fonts, w, h, &grid, &info, accent, phase, btn_rect, progress);
            let stride = fb.stride;
            let bpp = fb.bpp;
            bb.present_to_fb(fb.pixels_mut(), stride, bpp);
            fb.pan();
        } else {
            let mut panned = false;
            if charging && last_anim.elapsed() >= Duration::from_millis(33) {
                last_anim = Instant::now();
                draw_grid(&mut bb, &grid, &info, accent, phase);
                let y0 = (grid.y - 4).max(0) as usize;
                let y1 = (grid.y + grid.h + 4).min(h) as usize;
                let stride = fb.stride;
                let bpp = fb.bpp;
                bb.present_rows_to_fb(fb.pixels_mut(), stride, bpp, y0, y1);
                panned = true;
            }
            if slider_dirty {
                slider_dirty = false;
                draw_slider(&mut bb, &mut fonts, btn_rect, accent, progress);
                let y0 = (btn_y - 4).max(0) as usize;
                let y1 = (btn_y + btn_h + 4).min(h) as usize;
                let stride = fb.stride;
                let bpp = fb.bpp;
                bb.present_rows_to_fb(fb.pixels_mut(), stride, bpp, y0, y1);
                panned = true;
            }
            if panned {
                fb.pan();
            }
        }

        let active_anim = charging || dragging_id.is_some() || progress > 0.0;
        thread::sleep(Duration::from_millis(if active_anim { 16 } else { 100 }));
    }
}
