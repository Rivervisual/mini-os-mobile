//! Parser stylesheet CSS termasuk blok bersarang `@keyframes` dan pencocokan selector.
use std::collections::HashMap;

pub(crate) type KeyframeMap = HashMap<String, Vec<(f32, Vec<(String, String)>)>>;

#[derive(Clone)]
pub(crate) struct Aturan {
    pub pemilih: Vec<String>,
    pub daftar: Vec<(String, String)>,
    pub asal: String,
}

impl Aturan {
    pub(crate) fn bobot(&self) -> (usize, usize) {
        let kelas = self.pemilih.iter().map(|p| p.matches('.').count()).sum();
        (kelas, self.pemilih.len())
    }
}

/// Komentar diganti spasi supaya nomor baris tetap.
fn tanpa_komentar(css: &str) -> String {
    let mut s = css.to_string();
    while let Some(a) = s.find("/*") {
        let z = s[a..].find("*/").map_or(s.len(), |z| a + z + 2);
        let ganti: String = s[a..z].chars().map(|c| if c == '\n' { '\n' } else { ' ' }).collect();
        s.replace_range(a..z, &ganti);
    }
    s
}

fn ambil_blok_kurung(s: &str, buka: usize) -> Option<usize> {
    let mut dalam = 0usize;
    for (i, ch) in s[buka..].char_indices() {
        match ch {
            '{' => dalam += 1,
            '}' => {
                dalam -= 1;
                if dalam == 0 {
                    return Some(buka + i);
                }
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn baca_css(
    css: &str,
    berkas: &str,
    baris_awal: usize,
    hasil: &mut Vec<Aturan>,
    keyframes: &mut KeyframeMap,
) -> Result<(), String> {
    let css = tanpa_komentar(css);
    let mut pos = 0usize;
    let mut baris = baris_awal;
    while pos < css.len() {
        let sisa = &css[pos..];
        let trim = sisa.len() - sisa.trim_start().len();
        baris += sisa[..trim].matches('\n').count();
        pos += trim;
        if pos >= css.len() {
            break;
        }
        let asal = format!("{berkas}:{baris}");
        let rel_buka = css[pos..].find('{').ok_or_else(|| format!("{asal}: aturan CSS rusak atau tidak didukung"))?;
        let buka = pos + rel_buka;
        let tutup = ambil_blok_kurung(&css, buka).ok_or_else(|| format!("{asal}: kurung kurawal CSS tidak tertutup"))?;
        let pemilih = css[pos..buka].trim();
        let isi = &css[buka + 1..tutup];
        baris += css[pos..=tutup].matches('\n').count();
        pos = tutup + 1;

        if let Some(nama) = pemilih.strip_prefix("@keyframes") {
            baca_keyframes(nama.trim(), isi, &asal, keyframes)?;
            continue;
        }
        // `@media` / `@font-face` diabaikan aman di OS (font tertanam, animasi diatur di runtime).
        if pemilih.starts_with('@') {
            continue;
        }
        if isi.contains('{') {
            return Err(format!("{asal}: aturan CSS rusak atau tidak didukung"));
        }
        let mut daftar = Vec::new();
        for d in isi.split(';').filter(|d| !d.trim().is_empty()) {
            let (k, v) = d.split_once(':').ok_or_else(|| format!("{asal}: deklarasi rusak: {d}"))?;
            daftar.push((k.trim().to_string(), v.trim().to_string()));
        }
        for satu in pemilih.split(',') {
            let bagian: Vec<String> = satu.split_whitespace().map(str::to_string).collect();
            let sah = |p: &String| {
                let p = p.strip_suffix(":active").unwrap_or(p);
                p == ":root" || (!p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.'))
            };
            if bagian.is_empty() || !bagian.iter().all(sah) || bagian[..bagian.len() - 1].iter().any(|p| p.ends_with(":active")) {
                return Err(format!("{asal}: pemilih belum didukung: {}", satu.trim()));
            }
            hasil.push(Aturan { pemilih: bagian, daftar: daftar.clone(), asal: asal.clone() });
        }
    }
    Ok(())
}

fn baca_keyframes(nama: &str, isi: &str, asal: &str, keyframes: &mut KeyframeMap) -> Result<(), String> {
    if nama.is_empty() {
        return Err(format!("{asal}: nama @keyframes kosong"));
    }
    let mut frames = Vec::new();
    let mut kpos = 0usize;
    while kpos < isi.len() {
        let Some(kb) = isi[kpos..].find('{').map(|x| kpos + x) else { break };
        let kt = ambil_blok_kurung(isi, kb).ok_or_else(|| format!("{asal}: frame @keyframes rusak"))?;
        let sel = isi[kpos..kb].trim();
        let body = isi[kb + 1..kt].trim();
        let mut decls = Vec::new();
        for d in body.split(';').filter(|d| !d.trim().is_empty()) {
            let (k, v) = d.split_once(':').ok_or_else(|| format!("{asal}: deklarasi @keyframes rusak: {d}"))?;
            decls.push((k.trim().to_string(), v.trim().to_string()));
        }
        for tok in sel.split(',') {
            let p = match tok.trim() {
                "from" => 0.0,
                "to" => 1.0,
                x => x.strip_suffix('%').and_then(|n| n.trim().parse::<f32>().ok()).map(|n| n / 100.0)
                    .ok_or_else(|| format!("{asal}: posisi @keyframes tidak valid: {x}"))?,
            };
            frames.push((p, decls.clone()));
        }
        kpos = kt + 1;
    }
    frames.sort_by(|a, b| a.0.total_cmp(&b.0));
    keyframes.insert(nama.to_string(), frames);
    Ok(())
}

/// `.a.b` atau `tag.a` cocok dengan elemen (tag, kelas).
pub(crate) fn cocok(pemilih: &str, tag: &str, kelas: &[String]) -> bool {
    let mut bagian = pemilih.split('.');
    let t = bagian.next().unwrap_or("");
    (t.is_empty() || t == tag) && bagian.all(|k| kelas.iter().any(|x| x == k))
}
