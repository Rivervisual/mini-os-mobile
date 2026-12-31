//! Extractor icon PNG asli dari `base.apk` Android (100% pure Rust, dengan cache disk 64x64 ARGB).

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

pub const ICON_SIZE: usize = 64;
const CACHE_DIR: &str = "/var/cache/dockdroid/icons";

pub fn load_or_extract(pkg: &str, apk_path: &Path) -> Option<Arc<Vec<u32>>> {
    let cache_file = format!("{}/{}.argb", CACHE_DIR, pkg);
    if let Some(cached) = read_cache(&cache_file) {
        return Some(cached);
    }
    let icon = extract_from_apk(apk_path)?;
    write_cache(&cache_file, &icon);
    Some(icon)
}

fn read_cache(path: &str) -> Option<Arc<Vec<u32>>> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() != ICON_SIZE * ICON_SIZE * 4 {
        return None;
    }
    let mut px = Vec::with_capacity(ICON_SIZE * ICON_SIZE);
    for chunk in bytes.chunks_exact(4) {
        px.push(u32::from_ne_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    Some(Arc::new(px))
}

fn write_cache(path: &str, pixels: &[u32]) {
    let _ = fs::create_dir_all(CACHE_DIR);
    let mut out = Vec::with_capacity(pixels.len() * 4);
    for &p in pixels {
        out.extend_from_slice(&p.to_ne_bytes());
    }
    let _ = fs::write(path, out);
}

fn score_entry(name: &str) -> i32 {
    if !name.ends_with(".png") || !name.starts_with("res/") {
        return -1;
    }
    let low = name.to_ascii_lowercase();
    let is_launcher = low.contains("ic_launcher")
        || low.contains("app_icon")
        || low.contains("appicon")
        || low.contains("logo")
        || low.contains("/icon.");
    if !is_launcher {
        return -1;
    }
    // Hindari layer terpisah (background/monochrome/foreground/notification) bila ada ikon utuh.
    if low.contains("background") || low.contains("monochrome") || low.contains("notif") {
        return -1;
    }
    let mut score = 0;
    if low.contains("ic_launcher.png") || low.contains("ic_launcher_round.png") {
        score += 50;
    } else if low.contains("ic_launcher") {
        score += 30;
    } else {
        score += 15;
    }
    if low.contains("foreground") {
        score -= 25;
    }
    if low.contains("xxxhdpi") {
        score += 40;
    } else if low.contains("xxhdpi") {
        score += 32;
    } else if low.contains("xhdpi") {
        score += 24;
    } else if low.contains("hdpi") {
        score += 16;
    } else if low.contains("mdpi") {
        score += 8;
    }
    if low.contains("mipmap") {
        score += 10;
    }
    score
}

fn extract_from_apk(apk_path: &Path) -> Option<Arc<Vec<u32>>> {
    let file = File::open(apk_path).ok()?;
    let mut zip = zip::ZipArchive::new(file).ok()?;

    let mut best_name: Option<String> = None;
    let mut best_score = 0;
    for i in 0..zip.len() {
        let Ok(entry) = zip.by_index(i) else { continue };
        let s = score_entry(entry.name());
        if s > best_score {
            best_score = s;
            best_name = Some(entry.name().to_string());
        }
    }

    let name = best_name?;
    let mut entry = zip.by_name(&name).ok()?;
    let mut data = Vec::with_capacity(entry.size() as usize);
    entry.read_to_end(&mut data).ok()?;

    decode_and_resize_png(&data)
}

fn decode_and_resize_png(png_bytes: &[u8]) -> Option<Arc<Vec<u32>>> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let bytes = &buf[..info.buffer_size()];
    let (sw, sh) = (info.width as usize, info.height as usize);
    if sw == 0 || sh == 0 {
        return None;
    }

    let get_px = |x: usize, y: usize| -> u32 {
        match info.color_type {
            png::ColorType::Rgba => {
                let i = (y * sw + x) * 4;
                let (r, g, b, a) = (bytes[i] as u32, bytes[i + 1] as u32, bytes[i + 2] as u32, bytes[i + 3] as u32);
                (a << 24) | (r << 16) | (g << 8) | b
            }
            png::ColorType::Rgb => {
                let i = (y * sw + x) * 3;
                let (r, g, b) = (bytes[i] as u32, bytes[i + 1] as u32, bytes[i + 2] as u32);
                0xFF00_0000 | (r << 16) | (g << 8) | b
            }
            png::ColorType::GrayscaleAlpha => {
                let i = (y * sw + x) * 2;
                let (v, a) = (bytes[i] as u32, bytes[i + 1] as u32);
                (a << 24) | (v << 16) | (v << 8) | v
            }
            png::ColorType::Grayscale => {
                let v = bytes[y * sw + x] as u32;
                0xFF00_0000 | (v << 16) | (v << 8) | v
            }
            _ => 0,
        }
    };

    let mut out = vec![0u32; ICON_SIZE * ICON_SIZE];
    for dy in 0..ICON_SIZE {
        let sy = (dy * sh) / ICON_SIZE;
        for dx in 0..ICON_SIZE {
            let sx = (dx * sw) / ICON_SIZE;
            out[dy * ICON_SIZE + dx] = get_px(sx, sy);
        }
    }
    Some(Arc::new(out))
}
