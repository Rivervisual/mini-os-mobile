//! Penerjemah pohon HTML (`roxmltree`) + aturan CSS menjadi ekspresi Rust `Simpul`.
use roxmltree::{Document, Node};
use std::{collections::HashMap, fmt::Write};

use super::css::{cocok, Aturan, KeyframeMap};
use super::nilai::{empat_sisi, panjang, px};

#[derive(Clone)]
pub(crate) struct Warisan {
    pub warna: String,
    pub huruf: f32,
    /// (nilai, true = kelipatan ukuran huruf)
    pub baris: (f32, bool),
    pub jarak: f32,
    pub tabular: bool,
    pub tengah: bool,
}

pub(crate) struct Penerjemah<'a> {
    pub berkas: &'a str,
    pub aturan: Vec<Aturan>,
    pub keyframes: KeyframeMap,
    pub var: HashMap<String, String>,
    pub leluhur: Vec<(String, Vec<String>)>,
    pub teks: Vec<String>,
    pub angka: Vec<String>,
    pub kurva: Vec<String>,
    pub ikon: Vec<String>,
    pub aksi: Vec<(String, bool)>,
    pub syarat: Vec<String>,
    /// (nama daftar, medan tiap butir dengan tipenya)
    pub daftar: Vec<(String, Vec<(String, &'static str)>)>,
    pub dalam_daftar: bool,
    pub nama_aksi: String,
}

impl Penerjemah<'_> {
    fn deklarasi_filter(&self, tag: &str, kelas: &[String], aktif: bool) -> Vec<(String, String, String)> {
        let mut kena: Vec<&Aturan> = self
            .aturan
            .iter()
            .filter(|a| {
                let (akhir, atas) = a.pemilih.split_last().unwrap();
                if akhir.ends_with(":active") != aktif {
                    return false;
                }
                let akhir_bersih = akhir.strip_suffix(":active").unwrap_or(akhir);
                if !cocok(akhir_bersih, tag, kelas) {
                    return false;
                }
                let mut sisa = self.leluhur.iter().rev();
                atas.iter().rev().all(|p| sisa.any(|(t, k)| cocok(p, t, k)))
            })
            .collect();
        kena.sort_by_key(|a| a.bobot());
        kena.iter().flat_map(|a| a.daftar.iter().map(|d| (d.0.clone(), d.1.clone(), a.asal.clone()))).collect()
    }

    fn deklarasi(&self, tag: &str, kelas: &[String]) -> Vec<(String, String, String)> {
        self.deklarasi_filter(tag, kelas, false)
    }

    /// `data-kelas="syarat:kelas"`: kelas itu hanya berlaku bila syaratnya benar.
    pub(crate) fn simpul(&mut self, el: Node, induk: &Warisan, tambah: &[&str], potong: Option<&str>) -> Result<String, String> {
        let Some(syarat) = el.attribute("data-kelas") else { return self.satu(el, induk, tambah, potong) };
        let di_sini = format!("{}:{}", self.berkas, el.document().text_pos_at(el.range().start).row);
        let (n, kelas) = syarat.split_once(':').ok_or_else(|| format!("{di_sini}: data-kelas harus \"syarat:kelas\", dapat {syarat}"))?;
        let n = self.medan(n, "bool", &di_sini)?;
        let ya = self.satu(el, induk, &[tambah, &[kelas]].concat(), potong)?;
        let tidak = self.satu(el, induk, tambah, potong)?;
        Ok(format!("if {n} {{ {ya} }} else {{ {tidak} }}"))
    }

    fn satu(&mut self, el: Node, induk: &Warisan, tambah: &[&str], potong: Option<&str>) -> Result<String, String> {
        let tag = el.tag_name().name().to_string();
        let di_sini = format!("{}:{}", self.berkas, el.document().text_pos_at(el.range().start).row);
        for a in el.attributes() {
            if !["class", "data-text", "data-tap", "data-value", "data-name", "data-anim", "data-delay", "data-if", "data-for", "data-h", "data-w", "data-alpha", "data-x", "data-y", "data-tint", "data-scroll", "data-terbalik", "data-kelas", "data-potong", "data-potong-x", "data-kurva"].contains(&a.name()) {
                return Err(format!("{di_sini}: atribut belum didukung: {}", a.name()));
            }
        }
        let kelas: Vec<String> =
            el.attribute("class").unwrap_or("").split_whitespace().chain(tambah.iter().copied()).map(str::to_string).collect();
        let mut w = induk.clone();
        let mut gaya: HashMap<&str, String> = HashMap::new();
        let mut sisi = ["auto()", "auto()", "auto()", "auto()"].map(str::to_string);
        let (mut lebar, mut tinggi, mut min_l, mut min_t) =
            ("auto()".to_string(), "auto()".to_string(), "auto()".to_string(), "auto()".to_string());
        let mut maks_l = "auto()".to_string();
        let (mut latar, mut gradien, mut tepi_luar) = (None, None, None);
        let mut tepi_luar_off = 0.0f32;
        let (mut bayangan, mut animasi, mut geser_statis) = (None, None, None);
        let (mut cerah, mut asal_skala) = (1.0f32, (0.5f32, 0.5f32));
        let (mut radius, mut alfa, mut sudut) = (0.0, 1.0f32, None);
        let mut corner_k = 1.0f32;
        let (mut garis, mut garis_atas, mut z) = (None, None, 0i32);
        let (mut pangkas, mut coret, mut bungkus, mut klip) = (false, false, false, false);
        let (mut tepi, mut bantalan) = ([0.0f32; 4], [0.0f32; 4]);
        for (k, v, asal) in self.deklarasi(&tag, &kelas) {
            let v = self.nilai(&v).to_string();
            let v = if (k == "color" || k == "background" || k == "border-color") && !v.starts_with("linear-gradient(") {
                self.var_mentah(&v, &asal)?
            } else {
                v
            };
            match (k.as_str(), v.as_str()) {
                ("display", "flex") => drop(gaya.insert("display", "Display::Flex".into())),
                ("display", "grid") => drop(gaya.insert("display", "Display::Grid".into())),
                ("grid-template-columns", _) => {
                    let isi = v.strip_prefix("repeat(").and_then(|s| s.strip_suffix(")")).ok_or_else(|| format!("{asal}: grid-template-columns belum didukung: {v}"))?;
                    let (n, unit) = isi.split_once(',').ok_or_else(|| format!("{asal}: grid-template-columns belum didukung: {v}"))?;
                    let n: usize = n.trim().parse().map_err(|_| format!("{asal}: jumlah kolom tidak valid: {n}"))?;
                    if unit.trim() != "1fr" {
                        return Err(format!("{asal}: hanya repeat(N, 1fr) yang didukung: {v}"));
                    }
                    gaya.insert("grid_template_columns", format!("vec![fr(1.0_f32); {n}]"));
                }
                ("position", "relative") => drop(gaya.insert("position", "Position::Relative".into())),
                ("position", "absolute") => drop(gaya.insert("position", "Position::Absolute".into())),
                ("flex-direction", "column") => drop(gaya.insert("flex_direction", "FlexDirection::Column".into())),
                ("flex-direction", "row") => drop(gaya.insert("flex_direction", "FlexDirection::Row".into())),
                ("flex-shrink", _) => {
                    let n: f32 = v.parse().map_err(|_| format!("{asal}: flex-shrink harus angka: {v}"))?;
                    gaya.insert("flex_shrink", format!("{n:?}"));
                }
                ("flex", "0") => {
                    gaya.insert("flex_grow", "0.0".into());
                    gaya.insert("flex_basis", "auto()".into());
                    gaya.insert("flex_shrink", "0.0".into());
                }
                ("flex", _) => {
                    let n: f32 = v.parse().map_err(|_| format!("{asal}: flex harus angka: {v}"))?;
                    gaya.insert("flex_grow", format!("{n:?}"));
                    gaya.insert("flex_basis", "length(0.0_f32)".into());
                }
                ("justify-content", "center") => drop(gaya.insert("justify_content", "Some(JustifyContent::Center)".into())),
                ("justify-content", "flex-start" | "start") => drop(gaya.insert("justify_content", "Some(JustifyContent::FlexStart)".into())),
                ("justify-content", "flex-end") => drop(gaya.insert("justify_content", "Some(JustifyContent::FlexEnd)".into())),
                ("justify-content", "space-between") => drop(gaya.insert("justify_content", "Some(JustifyContent::SpaceBetween)".into())),
                ("align-items", "flex-end") => drop(gaya.insert("align_items", "Some(AlignItems::FlexEnd)".into())),
                ("align-items", "center") => drop(gaya.insert("align_items", "Some(AlignItems::Center)".into())),
                ("align-items", "start" | "flex-start") => drop(gaya.insert("align_items", "Some(AlignItems::FlexStart)".into())),
                ("align-self", "center") => drop(gaya.insert("align_self", "Some(AlignSelf::Center)".into())),
                ("justify-items", "center") => drop(gaya.insert("justify_items", "Some(AlignItems::Center)".into())),
                ("justify-items", "start" | "flex-start") => drop(gaya.insert("justify_items", "Some(AlignItems::FlexStart)".into())),
                ("justify-items", "end" | "flex-end") => drop(gaya.insert("justify_items", "Some(AlignItems::FlexEnd)".into())),
                ("place-items", "center") => {
                    gaya.insert("align_items", "Some(AlignItems::Center)".into());
                    gaya.insert("justify_content", "Some(JustifyContent::Center)".into());
                }
                ("flex-wrap", "wrap") => drop(gaya.insert("flex_wrap", "FlexWrap::Wrap".into())),
                ("grid-column", _) => drop(gaya.insert("grid_column", self.parse_span(&v, &asal)?)),
                ("grid-row", _) => drop(gaya.insert("grid_row", self.parse_span(&v, &asal)?)),
                ("grid-auto-rows", _) => drop(gaya.insert("grid_auto_rows", format!("vec![length({:?}_f32)]", px(&v, &asal)?))),
                ("gap", _) => drop(gaya.insert("gap", format!("Size {{ width: length({0:?}_f32), height: length({0:?}_f32) }}", px(&v, &asal)?))),
                ("left", _) => sisi[0] = panjang(&v, &asal)?,
                ("right", _) => sisi[1] = panjang(&v, &asal)?,
                ("top", _) => sisi[2] = panjang(&v, &asal)?,
                ("bottom", _) => sisi[3] = panjang(&v, &asal)?,
                ("inset", _) => {
                    let [t, r, b, l] = self.empat_panjang(&v, &asal)?;
                    sisi = [l, r, t, b];
                }
                ("width", _) => lebar = panjang(&v, &asal)?,
                ("height", _) => tinggi = panjang(&v, &asal)?,
                ("min-width", _) => min_l = panjang(&v, &asal)?,
                ("min-height", _) => min_t = panjang(&v, &asal)?,
                ("max-width", _) => maks_l = panjang(&v, &asal)?,
                ("margin", _) => tepi = empat_sisi(&v, &asal)?,
                ("margin-top", _) => tepi[0] = px(&v, &asal)?,
                ("margin-right", _) => tepi[1] = px(&v, &asal)?,
                ("margin-bottom", _) => tepi[2] = px(&v, &asal)?,
                ("margin-left", _) => tepi[3] = px(&v, &asal)?,
                ("padding", _) => bantalan = empat_sisi(&v, &asal)?,
                ("padding-top", _) => bantalan[0] = px(&v, &asal)?,
                ("padding-right", _) => bantalan[1] = px(&v, &asal)?,
                ("padding-bottom", _) => bantalan[2] = px(&v, &asal)?,
                ("padding-left", _) => bantalan[3] = px(&v, &asal)?,
                ("z-index", _) => z = v.parse().map_err(|_| format!("{asal}: z-index harus bilangan bulat: {v}"))?,
                ("border", _) => garis = self.parse_border(&v, &w.warna, &asal)?,
                ("border-top", _) => garis_atas = self.parse_border(&v, &w.warna, &asal)?,
                ("border-color", _) => {
                    let c = self.warna(&v, &w.warna, &asal)?;
                    if let Some((_, lama)) = &mut garis { *lama = c.clone(); }
                    if let Some((_, lama)) = &mut garis_atas { *lama = c; }
                }
                ("outline", _) => tepi_luar = self.parse_border(&v, &w.warna, &asal)?,
                ("outline-offset", _) => tepi_luar_off = px(&v, &asal)?,
                ("box-shadow", _) => bayangan = self.parse_box_shadow(&v, &w.warna, &asal)?,
                ("filter", _) => cerah = self.parse_filter_brightness(&v, &asal)?,
                ("animation", _) => animasi = self.parse_animation(&v, &asal)?,
                ("translate", _) => geser_statis = Some(self.parse_translate(&v, &asal)?),
                ("transform-origin", _) => {
                    let pts: Vec<&str> = v.split_whitespace().collect();
                    let val = |s: &str, d: f32| match s {
                        "left" | "top" => 0.0,
                        "center" => 0.5,
                        "right" | "bottom" => 1.0,
                        x => x.strip_suffix('%').and_then(|n| n.parse::<f32>().ok()).map_or(d, |n| n / 100.0),
                    };
                    asal_skala = (pts.first().map_or(0.5, |s| val(s, 0.5)), pts.get(1).map_or(0.5, |s| val(s, 0.5)));
                }
                ("background", _) if v.starts_with("linear-gradient(") => gradien = Some(self.parse_gradient(&v, &w.warna, &asal)?),
                ("background", _) => { gradien = None; latar = Some(self.warna(&v, &w.warna, &asal)?); }
                ("border-radius", _) => {
                    let r = self.empat_radius(&v, &asal)?;
                    if (r[0] - r[1]).abs() < 0.001 && (r[1] - r[2]).abs() < 0.001 && (r[2] - r[3]).abs() < 0.001 {
                        (radius, sudut) = (r[0], None);
                    } else {
                        (radius, sudut) = (0.0, Some(r));
                    }
                }
                ("corner-shape", "round") => corner_k = 1.0,
                ("corner-shape", "squircle") => corner_k = 2.0,
                ("corner-shape", _) => {
                    if let Some(inner) = v.strip_prefix("superellipse(").and_then(|s| s.strip_suffix(')')) {
                        let raw = self.nilai(inner.trim());
                        corner_k = raw.parse::<f32>().map_err(|_| format!("{asal}: corner-shape tidak valid: {v}"))?;
                    } else {
                        return Err(format!("{asal}: corner-shape belum didukung: {v}"));
                    }
                }
                ("color", "inherit") => w.warna = induk.warna.clone(),
                ("color", _) => w.warna = self.warna(&v, &w.warna, &asal)?,
                ("opacity", _) => alfa = v.parse().map_err(|_| format!("{asal}: opacity harus angka: {v}"))?,
                ("font-size", _) => w.huruf = px(&v, &asal)?,
                ("font-weight", "400" | "normal" | "500" | "600" | "700" | "bold") => {}
                ("font-style", "normal" | "italic") | ("font-family", _) | ("font", "inherit") => {}
                ("font", _) => {
                    if let Some(tok) = v.split_whitespace().next() {
                        let (sz, lh) = tok.split_once('/').map_or((tok, None), |(a, b)| (a, Some(b)));
                        w.huruf = px(sz, &asal)?;
                        if let Some(lh) = lh {
                            w.baris = match lh.parse::<f32>() { Ok(kali) => (kali, true), Err(_) => (px(lh, &asal)?, false) };
                        }
                    }
                }
                ("line-height", _) => w.baris = match v.parse::<f32>() { Ok(kali) => (kali, true), Err(_) => (px(&v, &asal)?, false) },
                ("letter-spacing", _) => w.jarak = px(&v, &asal)?,
                ("font-variant-numeric", "tabular-nums") => w.tabular = true,
                ("text-align", "center") => w.tengah = true,
                ("text-overflow", "ellipsis") => pangkas = true,
                ("overflow", "hidden") => klip = true,
                ("text-decoration", "line-through") => coret = true,
                ("white-space", "normal" | "pre-wrap") => bungkus = true,
                ("overflow-wrap", "break-word" | "anywhere" | "normal") => {}
                ("transition", _) | ("perspective", _) | ("cursor", _) | ("pointer-events", _)
                | ("touch-action", _) | ("user-select", _) | ("color-scheme", _) | ("isolation", _)
                | ("box-sizing", _) | ("background-repeat", _) => {}
                _ => return Err(format!("{asal}: CSS belum didukung: {k}: {v}")),
            }
        }

        if corner_k > 1.0 {
            let n = 2.0_f32.powf(corner_k).clamp(2.0, 255.0);
            let scale = (1.0 - 0.5_f32.powf(0.5)) / (1.0 - 0.5_f32.powf(1.0 / n));
            radius *= scale;
            if let Some(s) = &mut sudut {
                for r in s.iter_mut() {
                    *r *= scale;
                }
            }
        }
        if let Some(n) = el.attribute("data-terbalik") {
            w.warna = format!("if {} {{ Warna::On }} else {{ {} }}", self.medan(n, "bool", &di_sini)?, w.warna);
        }
        if gaya.get("justify_content").is_some_and(|v| v.ends_with("Center)")) {
            w.tengah = true;
        }
        let anak: Vec<Node> = el.children().filter(|n| n.is_element()).collect();
        let isi: String = el.children().filter(|n| n.is_text()).filter_map(|n| n.text()).collect();
        let isi = isi.trim().to_string();
        if !anak.is_empty() && !isi.is_empty() {
            return Err(format!("{di_sini}: <{tag}> tidak boleh berisi teks dan elemen sekaligus"));
        }
        let mut teks = "None".to_string();
        if anak.is_empty() && (!isi.is_empty() || el.attribute("data-text").is_some()) {
            teks = match el.attribute("data-text") {
                Some(n) if n.starts_with("item.") => {
                    if !self.dalam_daftar {
                        return Err(format!("{di_sini}: item.* hanya di dalam data-for"));
                    }
                    format!("Some({}.clone())", self.medan(n, "String", &di_sini)?)
                }
                Some(n) => { catat(&mut self.teks, n); format!("Some(data.{n}.clone())") }
                None => format!("Some({isi:?}.to_string())"),
            };
            if tinggi == "auto()" && !bungkus {
                let t = if w.baris.1 { w.baris.0 * w.huruf } else { w.baris.0 } + bantalan[0] + bantalan[2];
                if gaya.contains_key("align_items") { min_t = format!("length({t:?}_f32)"); } else { tinggi = format!("length({t:?}_f32)"); }
            }
        }
        if let Some(n) = el.attribute("data-h") { tinggi = format!("length({})", self.medan(n, "f32", &di_sini)?); }
        if let Some(n) = el.attribute("data-w") { lebar = format!("percent({})", self.medan(n, "f32", &di_sini)?); }
        for (atribut, i) in [("data-x", 0), ("data-y", 2)] {
            if let Some(n) = el.attribute(atribut) { sisi[i] = format!("percent({})", self.medan(n, "f32", &di_sini)?); }
        }
        if let Some(n) = el.attribute("data-tint") { latar = Some(format!("Warna::Campur({} as u8)", self.medan(n, "f32", &di_sini)?)); }
        let gulir = el.attribute("data-scroll").is_some();
        let alfa = match el.attribute("data-alpha") {
            Some(n) => self.medan(n, "f32", &di_sini)?,
            None => format!("{alfa:?}"),
        };
        let teks_ada = teks != "None";
        let mut ikon = "None".to_string();
        if tag == "kadar-icon" {
            let n = el.attribute("data-name").ok_or_else(|| format!("{di_sini}: <kadar-icon> wajib data-name"))?;
            let nama = match n.strip_prefix('{').and_then(|n| n.strip_suffix('}')) {
                Some(d) if d.starts_with("item.") => self.medan(d, "MiniIcon", &di_sini)?,
                Some(d) => { catat(&mut self.ikon, d); format!("data.{d}") }
                None => format!("MiniIcon::{n}"),
            };
            ikon = format!("Some({nama})");
            if lebar == "auto()" { lebar = "length(24.0_f32)".into(); }
            if tinggi == "auto()" { tinggi = "length(24.0_f32)".into(); }
        }
        let aksi = match el.attribute("data-tap") {
            None => "None".to_string(),
            Some(n) => {
                let (n, angka) = n.split_once(':').map_or((n, None), |(n, a)| (n, Some(a)));
                let n = format!("{}{}", n[..1].to_uppercase(), &n[1..]);
                if !self.aksi.iter().any(|a| a.0 == n) { self.aksi.push((n.clone(), angka.is_some())); }
                let angka = match angka {
                    Some(a) if a.starts_with("item.") => format!("({} as u32)", self.medan(a, "f32", &di_sini)?),
                    Some(a) => format!("({})", a.parse::<u32>().map_err(|_| format!("{di_sini}: angka aksi rusak: {a}"))?),
                    None => String::new(),
                };
                format!("Some({}::{n}{angka})", self.nama_aksi)
            }
        };

        let mut dipotong = potong.map_or("None".to_string(), |p| format!("Some({p})"));
        for a in ["data-potong", "data-potong-x"] {
            if let Some(n) = el.attribute(a) { dipotong = format!("Some({})", self.medan(n, "f32", &di_sini)?); }
        }
        let mendatar = el.attribute("data-potong-x").is_some();
        let gerak = el.attribute("data-anim").is_some();
        let kurva = match el.attribute("data-kurva") {
            Some(n) => format!("{}.clone()", self.medan(n, "Vec<f32>", &di_sini)?),
            None => "Vec::new()".to_string(),
        };
        let anak_kode = self.terjemahkan_anak(&tag, &kelas, el, &w, anak, &di_sini)?;

        let mut medan_gaya: Vec<String> = Vec::new();
        if lebar != "auto()" || tinggi != "auto()" { medan_gaya.push(format!("size: Size {{ width: {lebar}, height: {tinggi} }}")); }
        if min_l != "auto()" || min_t != "auto()" { medan_gaya.push(format!("min_size: Size {{ width: {min_l}, height: {min_t} }}")); }
        if maks_l != "auto()" { medan_gaya.push(format!("max_size: Size {{ width: {maks_l}, height: auto() }}")); }
        if sisi.iter().any(|x| x != "auto()") {
            medan_gaya.push(format!("inset: Rect {{ left: {}, right: {}, top: {}, bottom: {} }}", sisi[0], sisi[1], sisi[2], sisi[3]));
        }
        for (nama, [atas, kanan, bawah, kiri]) in [("margin", tepi), ("padding", bantalan)] {
            if [atas, kanan, bawah, kiri] != [0.0; 4] { medan_gaya.push(format!("{nama}: sisi({atas:?}, {kanan:?}, {bawah:?}, {kiri:?})")); }
        }
        gaya.entry("display").or_insert("Display::Block".into());
        let mut kunci: Vec<_> = gaya.into_iter().collect();
        kunci.sort();
        medan_gaya.extend(kunci.into_iter().map(|(k, v)| format!("{k}: {v}")));

        let aktif_kode = self.kode_aktif(&tag, &kelas, &w)?;
        let mut isi_simpul = vec![format!("gaya: Style {{ {}, ..gaya() }}", medan_gaya.join(", "))];
        let mut tulis = |nama: &str, nilai: String, bawaan: &str| {
            if nilai != bawaan { isi_simpul.push(format!("{nama}: {nilai}")); }
        };
        tulis("tag", format!("{tag:?}"), "\"\"");
        let kelas_str = kelas.join(" ");
        tulis("kelas", format!("{kelas_str:?}"), "\"\"");
        tulis("latar", latar.map_or("None".to_string(), |l| format!("Some({l})")), "None");
        tulis("radius", format!("{radius:?}"), "0.0");
        tulis("sudut", sudut.map_or("None".to_string(), |r| format!("Some([{:?}, {:?}, {:?}, {:?}])", r[0], r[1], r[2], r[3])), "None");
        tulis("gradien", gradien.map_or("None".to_string(), |(m, a, b)| format!("Some(({m}, {a}, {b}))")), "None");
        tulis("tepi_luar", tepi_luar.map_or("None".to_string(), |(t, c)| format!("Some(({t:?}, {c}, {tepi_luar_off:?}))")), "None");
        tulis("garis", garis.map_or("None".to_string(), |(t, c)| format!("Some(({t:?}, {c}))")), "None");
        tulis("garis_atas", garis_atas.map_or("None".to_string(), |(t, c)| format!("Some(({t:?}, {c}))")), "None");
        tulis("z", z.to_string(), "0");
        tulis("aktif", aktif_kode, "None");
        tulis("bayangan", bayangan.map_or("None".into(), |b| format!("Some({b})")), "None");
        tulis("cerah", format!("{cerah:?}"), "1.0");
        tulis("geser_statis", geser_statis.map_or("None".into(), |((xv, xp), (yv, yp))| format!("Some((({xv:?}, {xp}), ({yv:?}, {yp})))")), "None");
        tulis("asal_skala", format!("({:?}, {:?})", asal_skala.0, asal_skala.1), "(0.5, 0.5)");
        let animasi = match (animasi, el.attribute("data-delay")) {
            (Some(a), Some(d)) => {
                let expr = self.medan(d, "f32", &di_sini)?;
                Some(a.replacen("tunda: 0.0,", &format!("tunda: {expr},"), 1))
            }
            (None, Some(_)) => return Err(format!("{di_sini}: data-delay memerlukan CSS animation")),
            (a, None) => a,
        };
        tulis("animasi", animasi.map_or("None".into(), |a| format!("Some({a})")), "None");
        tulis("alfa", alfa, "1.0");
        tulis("warna", w.warna, "Warna::Fg");
        tulis("huruf", format!("{:?}", w.huruf), "14.0");
        tulis("jarak", format!("{:?}", w.jarak), "0.0");
        tulis("tabular", w.tabular.to_string(), "false");
        tulis("tengah", w.tengah.to_string(), "false");
        tulis("teks", teks, "None");
        tulis("pangkas", pangkas.to_string(), "false");
        tulis("coret", coret.to_string(), "false");
        if bungkus && teks_ada {
            tulis("bungkus", format!("Some({:?})", if w.baris.1 { w.baris.0 * w.huruf } else { w.baris.0 }), "None");
        }
        tulis("ikon", ikon, "None");
        tulis("aksi", aksi, "None");
        tulis("potong", dipotong, "None");
        tulis("mendatar", mendatar.to_string(), "false");
        tulis("gulir", gulir.to_string(), "false");
        tulis("klip", klip.to_string(), "false");
        tulis("gerak", gerak.to_string(), "false");
        tulis("kurva", kurva, "Vec::new()");
        if !anak_kode.is_empty() {
            isi_simpul.push(format!("anak: {{ let mut v = Vec::new(); {anak_kode} v }}"));
        }
        Ok(format!("Simpul {{ {}, ..Simpul::baru() }}", isi_simpul.join(", ")))
    }

    fn kode_aktif(&self, tag: &str, kelas: &[String], w: &Warisan) -> Result<String, String> {
        let (mut ak_latar, mut ak_warna, mut ak_alfa, mut ak_z, mut ak_cerah) = (None, None, None, None, None);
        for (k, v, asal) in self.deklarasi_filter(tag, kelas, true) {
            let v = self.nilai(&v).to_string();
            let v = if k == "color" || k == "background" { self.var_mentah(&v, &asal)? } else { v };
            match k.as_str() {
                "background" => ak_latar = Some(self.warna(&v, &w.warna, &asal)?),
                "color" => ak_warna = Some(self.warna(&v, &w.warna, &asal)?),
                "opacity" => ak_alfa = Some(v.parse::<f32>().map_err(|_| format!("{asal}: opacity harus angka: {v}"))?),
                "z-index" => ak_z = Some(v.parse::<i32>().map_err(|_| format!("{asal}: z-index harus bilangan bulat: {v}"))?),
                "filter" => ak_cerah = Some(self.parse_filter_brightness(&v, &asal)?),
                _ => return Err(format!("{asal}: CSS :active belum didukung: {k}: {v}")),
            }
        }
        let mut m = Vec::new();
        if let Some(x) = ak_latar { m.push(format!("latar: Some({x})")); }
        if let Some(x) = ak_warna { m.push(format!("warna: Some({x})")); }
        if let Some(x) = ak_alfa { m.push(format!("alfa: Some({x:?})")); }
        if let Some(x) = ak_z { m.push(format!("z: Some({x})")); }
        if let Some(x) = ak_cerah { m.push(format!("cerah: Some({x:?})")); }
        Ok(if m.is_empty() { "None".to_string() } else { format!("Some(Aktif {{ {}, ..Aktif::default() }})", m.join(", ")) })
    }

    fn terjemahkan_anak(&mut self, tag: &str, kelas: &[String], el: Node, w: &Warisan, anak: Vec<Node>, di_sini: &str) -> Result<String, String> {
        if tag == "kadar-level" || tag == "kadar-track" {
            let n = el.attribute("data-value").ok_or_else(|| format!("{di_sini}: <kadar-level> wajib data-value"))?;
            let n = self.medan(n, "f32", di_sini)?;
            let a = self.lapisan(el, w, &["lay"], None)?;
            let mut b = self.lapisan(el, w, &["lay", "acc"], Some(&n))?;
            if tag == "kadar-track" {
                b = b.replacen("Simpul {", "Simpul { mendatar: true,", 1);
            }
            return Ok(format!("v.push({a});v.push({b});"));
        }
        self.leluhur.push((tag.to_string(), kelas.to_vec()));
        let mut s = String::new();
        for a in anak {
            if let Some(d) = a.attribute("data-for") {
                if self.dalam_daftar {
                    return Err(format!("{di_sini}: data-for bertingkat belum didukung"));
                }
                self.daftar.push((d.to_string(), vec![]));
                self.dalam_daftar = true;
                let isi = self.simpul(a, w, &[], None)?;
                self.dalam_daftar = false;
                let (nama, medan) = self.daftar.pop().unwrap();
                match self.daftar.iter_mut().find(|l| l.0 == nama) {
                    Some(lama) => {
                        for m in medan {
                            if !lama.1.contains(&m) { lama.1.push(m); }
                        }
                    }
                    None => self.daftar.push((nama, medan)),
                }
                write!(s, "for item in &data.{d} {{ v.push({isi}); }}").unwrap();
            } else if let Some(c) = a.attribute("data-if") {
                let c = if c.starts_with("item.") {
                    self.medan(c, "bool", di_sini)?
                } else {
                    catat(&mut self.syarat, c);
                    format!("data.{c}")
                };
                let isi = self.simpul(a, w, &[], None)?;
                write!(s, "if {c} {{ v.push({isi}); }}").unwrap();
            } else {
                let isi = self.simpul(a, w, &[], None)?;
                write!(s, "v.push({isi});").unwrap();
            }
        }
        self.leluhur.pop();
        Ok(s)
    }

    /// Ekspresi Rust untuk nilai dari data; `item.x` hanya di dalam data-for.
    fn medan(&mut self, n: &str, tipe: &'static str, asal: &str) -> Result<String, String> {
        if let Some(m) = n.strip_prefix("item.") {
            if !self.dalam_daftar {
                return Err(format!("{asal}: item.* hanya di dalam data-for"));
            }
            let medan = &mut self.daftar.last_mut().unwrap().1;
            if !medan.iter().any(|x| x.0 == m) { medan.push((m.to_string(), tipe)); }
            return Ok(format!("item.{m}"));
        }
        match tipe {
            "f32" => catat(&mut self.angka, n),
            "bool" => catat(&mut self.syarat, n),
            "Vec<f32>" => catat(&mut self.kurva, n),
            _ => catat(&mut self.teks, n),
        }
        Ok(format!("data.{n}"))
    }

    /// Satu lapisan <kadar-level>: <div> berisi anak-anak tag itu.
    fn lapisan(&mut self, el: Node, induk: &Warisan, kelas: &[&str], potong: Option<&str>) -> Result<String, String> {
        let xml = &el.document().input_text()[el.range()];
        let isi = &xml[xml.find('>').unwrap() + 1..xml.rfind('<').unwrap()];
        let awal = el.document().text_pos_at(el.range().start).row as usize;
        let bungkus = format!("<akar>{}<div>{isi}</div></akar>", "\n".repeat(awal - 1));
        let dok = Document::parse(&bungkus).map_err(|e| format!("{}: {e}", self.berkas))?;
        let div = dok.root_element().children().find(|n| n.is_element()).unwrap();
        self.simpul(div, induk, kelas, potong)
    }
}

fn catat(daftar: &mut Vec<String>, n: &str) {
    if !daftar.iter().any(|x| x == n) {
        daftar.push(n.to_string());
    }
}
