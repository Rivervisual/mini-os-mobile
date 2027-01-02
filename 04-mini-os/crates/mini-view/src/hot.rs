//! Hot reload CSS/layout runtime: membaca `<style>` dari `/mnt/cache/minios/ui/<nama>.html`
//! (dan opsional `token.css`) lalu menimpa properti `Simpul<A>` yang cocok di RAM.
//! Zero disk I/O di jalur render — hanya `HotSheet::parse()` yang dipanggil saat `mtime` berubah.
use std::collections::HashMap;

use taffy::prelude::*;

use crate::{Simpul, Warna};

#[derive(Clone, Debug)]
struct Aturan {
    pemilih: Vec<String>,
    daftar: Vec<(String, String)>,
}

impl Aturan {
    fn bobot(&self) -> (usize, usize) {
        let kelas = self.pemilih.iter().map(|p| p.matches('.').count()).sum();
        (kelas, self.pemilih.len())
    }
}

/// Stylesheet hasil parse untuk satu layar.
#[derive(Clone, Debug, Default)]
pub struct HotSheet {
    aturan: Vec<Aturan>,
    var: HashMap<String, String>,
}

impl HotSheet {
    /// Parse `<style>...</style>` dari isi file HTML + `token.css` opsional.
    pub fn parse_html(html: &str, token_css: &str) -> Result<Self, String> {
        let mut aturan = Vec::new();
        baca_css(token_css, &mut aturan)?;
        let mut sisa = html;
        while let Some(a) = sisa.find("<style") {
            let setelah_tag = sisa[a..].find('>').map(|i| a + i + 1).ok_or("tag <style> tidak ditutup")?;
            let tutup = sisa[setelah_tag..].find("</style>").map(|i| setelah_tag + i).ok_or("</style> tidak ditemukan")?;
            baca_css(&sisa[setelah_tag..tutup], &mut aturan)?;
            sisa = &sisa[tutup + 8..];
        }
        let var: HashMap<String, String> = aturan
            .iter()
            .filter(|a| a.pemilih.len() == 1 && a.pemilih[0] == ":root")
            .flat_map(|a| a.daftar.iter().cloned())
            .collect();
        aturan.retain(|a| !(a.pemilih.len() == 1 && a.pemilih[0] == ":root"));
        Ok(HotSheet { aturan, var })
    }

    fn resolve<'a>(&'a self, v: &'a str) -> &'a str {
        let t = v.trim();
        if let Some(inner) = t.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
            let key = inner.trim();
            if let Some(found) = self.var.get(key) {
                return found.trim();
            }
        }
        t
    }
}

/// Terapkan aturan CSS dari `sheet` langsung ke pohon `Simpul<A>` yang sudah dibuat Rust.
pub fn terapkan_css<A>(akar: &mut Simpul<A>, sheet: &HotSheet) {
    let mut leluhur = Vec::new();
    jalan(akar, sheet, &mut leluhur);
}

fn jalan<A>(n: &mut Simpul<A>, sheet: &HotSheet, leluhur: &mut Vec<(String, Vec<String>)>) {
    let tag = n.tag;
    let kelas: Vec<String> = n.kelas.split_whitespace().map(str::to_string).collect();
    if !tag.is_empty() || !kelas.is_empty() {
        let mut kena: Vec<&Aturan> = sheet
            .aturan
            .iter()
            .filter(|a| {
                let Some((akhir, atas)) = a.pemilih.split_last() else { return false };
                if akhir.ends_with(":active") || !cocok(akhir, tag, &kelas) {
                    return false;
                }
                let mut sisa = leluhur.iter().rev();
                atas.iter().rev().all(|p| sisa.any(|(t, k)| cocok(p, t, k)))
            })
            .collect();
        kena.sort_by_key(|a| a.bobot());
        for a in kena {
            for (k, v) in &a.daftar {
                let val = sheet.resolve(v);
                terapkan_prop(n, k.trim(), val);
            }
        }
    }
    leluhur.push((tag.to_string(), kelas));
    for anak in &mut n.anak {
        jalan(anak, sheet, leluhur);
    }
    leluhur.pop();
}

fn cocok(sel: &str, tag: &str, kelas: &[String]) -> bool {
    if sel == "*" {
        return true;
    }
    let mut parts = sel.split('.');
    let t = parts.next().unwrap_or("");
    if !t.is_empty() && t != tag {
        return false;
    }
    parts.all(|c| kelas.iter().any(|k| k == c))
}

fn parse_dim(v: &str) -> Option<Dimension> {
    let t = v.trim();
    if t == "auto" {
        return Some(Dimension::auto());
    }
    if let Some(p) = t.strip_suffix('%') {
        return p.trim().parse::<f32>().ok().map(|x| Dimension::percent(x / 100.0));
    }
    if let Some(px) = t.strip_suffix("px") {
        return px.trim().parse::<f32>().ok().map(Dimension::length);
    }
    t.parse::<f32>().ok().map(Dimension::length)
}

fn parse_lp_auto(v: &str) -> Option<LengthPercentageAuto> {
    let t = v.trim();
    if t == "auto" {
        return Some(LengthPercentageAuto::auto());
    }
    if let Some(p) = t.strip_suffix('%') {
        return p.trim().parse::<f32>().ok().map(|x| LengthPercentageAuto::percent(x / 100.0));
    }
    if let Some(px) = t.strip_suffix("px") {
        return px.trim().parse::<f32>().ok().map(LengthPercentageAuto::length);
    }
    t.parse::<f32>().ok().map(LengthPercentageAuto::length)
}

fn parse_px(v: &str) -> Option<f32> {
    let t = v.trim();
    t.strip_suffix("px").unwrap_or(t).trim().parse::<f32>().ok()
}

fn parse_empat(v: &str) -> Option<[f32; 4]> {
    let nums: Vec<f32> = v.split_whitespace().filter_map(parse_px).collect();
    match nums.as_slice() {
        [a] => Some([*a, *a, *a, *a]),
        [a, b] => Some([*a, *b, *a, *b]),
        [a, b, c] => Some([*a, *b, *c, *b]),
        [a, b, c, d] => Some([*a, *b, *c, *d]),
        _ => None,
    }
}

fn parse_warna(v: &str) -> Option<Warna> {
    let t = v.trim();
    match t {
        "var(--base)" => return Some(Warna::Base),
        "var(--card)" => return Some(Warna::Card),
        "var(--fg)" => return Some(Warna::Fg),
        "var(--sec)" => return Some(Warna::Sec),
        "var(--ter)" => return Some(Warna::Ter),
        "var(--acc)" => return Some(Warna::Acc),
        "var(--on)" => return Some(Warna::On),
        "var(--bad)" => return Some(Warna::Bad),
        "var(--line)" => return Some(Warna::Line),
        "var(--acc26)" => return Some(Warna::Acc26),
        "var(--acc14)" => return Some(Warna::Acc14),
        _ => {}
    }
    let hex = t.strip_prefix('#')?;
    match hex.len() {
        6 => u32::from_str_radix(hex, 16).ok().map(Warna::Tetap),
        _ => None,
    }
}

fn terapkan_prop<A>(n: &mut Simpul<A>, k: &str, v: &str) {
    match k {
        "width" => if let Some(d) = parse_dim(v) { n.gaya.size.width = d; },
        "height" => if let Some(d) = parse_dim(v) { n.gaya.size.height = d; },
        "min-width" => if let Some(d) = parse_dim(v) { n.gaya.min_size.width = d; },
        "min-height" => if let Some(d) = parse_dim(v) { n.gaya.min_size.height = d; },
        "max-width" => if let Some(d) = parse_dim(v) { n.gaya.max_size.width = d; },
        "top" => if let Some(d) = parse_lp_auto(v) { n.gaya.inset.top = d; },
        "left" => if let Some(d) = parse_lp_auto(v) { n.gaya.inset.left = d; },
        "right" => if let Some(d) = parse_lp_auto(v) { n.gaya.inset.right = d; },
        "bottom" => if let Some(d) = parse_lp_auto(v) { n.gaya.inset.bottom = d; },
        "padding" => if let Some([t, r, b, l]) = parse_empat(v) {
            n.gaya.padding = crate::sisi(t, r, b, l);
        },
        "padding-top" => if let Some(x) = parse_px(v) { n.gaya.padding.top = LengthPercentage::length(x); },
        "padding-right" => if let Some(x) = parse_px(v) { n.gaya.padding.right = LengthPercentage::length(x); },
        "padding-bottom" => if let Some(x) = parse_px(v) { n.gaya.padding.bottom = LengthPercentage::length(x); },
        "padding-left" => if let Some(x) = parse_px(v) { n.gaya.padding.left = LengthPercentage::length(x); },
        "margin" => if let Some([t, r, b, l]) = parse_empat(v) {
            n.gaya.margin = crate::sisi(t, r, b, l);
        },
        "margin-top" => if let Some(x) = parse_px(v) { n.gaya.margin.top = LengthPercentageAuto::length(x); },
        "margin-right" => if let Some(x) = parse_px(v) { n.gaya.margin.right = LengthPercentageAuto::length(x); },
        "margin-bottom" => if let Some(x) = parse_px(v) { n.gaya.margin.bottom = LengthPercentageAuto::length(x); },
        "margin-left" => if let Some(x) = parse_px(v) { n.gaya.margin.left = LengthPercentageAuto::length(x); },
        "gap" => if let Some(x) = parse_px(v) {
            n.gaya.gap = Size { width: LengthPercentage::length(x), height: LengthPercentage::length(x) };
        },
        "display" => n.gaya.display = match v {
            "flex" => Display::Flex,
            "none" => Display::None,
            "grid" => Display::Grid,
            _ => Display::Block,
        },
        "position" => n.gaya.position = if v == "absolute" { Position::Absolute } else { Position::Relative },
        "flex-direction" => n.gaya.flex_direction = match v {
            "column" => FlexDirection::Column,
            "row-reverse" => FlexDirection::RowReverse,
            "column-reverse" => FlexDirection::ColumnReverse,
            _ => FlexDirection::Row,
        },
        "flex" => if let Ok(x) = v.trim().parse::<f32>() { n.gaya.flex_grow = x; },
        "flex-shrink" => if let Ok(x) = v.trim().parse::<f32>() { n.gaya.flex_shrink = x; },
        "align-items" => n.gaya.align_items = match v {
            "center" => Some(AlignItems::Center),
            "start" | "flex-start" => Some(AlignItems::FlexStart),
            "end" | "flex-end" => Some(AlignItems::FlexEnd),
            _ => Some(AlignItems::Stretch),
        },
        "justify-content" => n.gaya.justify_content = match v {
            "center" => Some(JustifyContent::Center),
            "start" | "flex-start" => Some(JustifyContent::FlexStart),
            "end" | "flex-end" => Some(JustifyContent::FlexEnd),
            "space-between" => Some(JustifyContent::SpaceBetween),
            _ => None,
        },
        "background" | "background-color" => if let Some(c) = parse_warna(v) { n.latar = Some(c); },
        "color" => if let Some(c) = parse_warna(v) { n.warna = c; },
        "border-radius" => if let Some(x) = parse_px(v) { n.radius = x; n.sudut = None; },
        "font-size" => if let Some(x) = parse_px(v) { n.huruf = x; },
        "letter-spacing" => if let Some(x) = parse_px(v) { n.jarak = x; },
        "opacity" => if let Ok(x) = v.trim().parse::<f32>() { n.alfa = x.clamp(0.0, 1.0); },
        "z-index" => if let Ok(x) = v.trim().parse::<i32>() { n.z = x; },
        _ => {}
    }
}

fn tanpa_komentar(css: &str) -> String {
    let mut s = css.to_string();
    while let Some(a) = s.find("/*") {
        let z = s[a..].find("*/").map_or(s.len(), |z| a + z + 2);
        s.replace_range(a..z, "");
    }
    s
}

fn baca_css(css: &str, hasil: &mut Vec<Aturan>) -> Result<(), String> {
    let css = tanpa_komentar(css);
    let mut pos = 0usize;
    while pos < css.len() {
        let sisa = css[pos..].trim_start();
        if sisa.is_empty() {
            break;
        }
        let offset = css.len() - sisa.len();
        let Some(buka_rel) = sisa.find('{') else { break };
        let sel_str = sisa[..buka_rel].trim();
        let buka = offset + buka_rel;
        let mut dalam = 0usize;
        let mut tutup = None;
        for (i, ch) in css[buka..].char_indices() {
            match ch {
                '{' => dalam += 1,
                '}' => {
                    dalam -= 1;
                    if dalam == 0 {
                        tutup = Some(buka + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let tutup = tutup.ok_or("kurung kurawal CSS tidak tertutup")?;
        if !sel_str.starts_with('@') {
            let daftar: Vec<(String, String)> = css[buka + 1..tutup]
                .split(';')
                .filter_map(|p| {
                    let (k, v) = p.split_once(':')?;
                    let (k, v) = (k.trim(), v.trim());
                    (!k.is_empty() && !v.is_empty()).then(|| (k.to_string(), v.to_string()))
                })
                .collect();
            for s in sel_str.split(',') {
                let pemilih: Vec<String> = s.split_whitespace().map(str::to_string).collect();
                if !pemilih.is_empty() && !daftar.is_empty() {
                    hasil.push(Aturan { pemilih, daftar: daftar.clone() });
                }
            }
        }
        pos = tutup + 1;
    }
    Ok(())
}
