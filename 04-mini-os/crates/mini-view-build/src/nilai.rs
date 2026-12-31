//! Parser nilai CSS: warna token, ukuran, border, bayangan, gradien, dan animasi `@keyframes`.
use super::penerjemah::Penerjemah;

pub(crate) const WARNA: [(&str, &str); 23] = [
    ("--hitam", "Tetap(0)"), ("--putih", "Tetap(0xffffff)"), ("--abu", "Tetap(0x8a8f99)"),
    ("--acc34", "Campur(34)"), ("--acc20", "Campur(20)"), ("--acc82", "Campur(82)"),
    ("--s0", "Tetap(0x0078d4)"), ("--s1", "Tetap(0x038387)"), ("--s2", "Tetap(0x8764b8)"),
    ("--s3", "Tetap(0xca5010)"), ("--s4", "Tetap(0x107c10)"),
    ("--acc14", "Acc14"), ("--bad", "Bad"), ("--acc26", "Acc26"), ("--line", "Line"), ("--out", "Out"),
    ("--base", "Base"), ("--card", "Card"), ("--fg", "Fg"), ("--sec", "Sec"), ("--ter", "Ter"),
    ("--acc", "Acc"), ("--on", "On"),
];

pub(crate) fn empat_sisi(v: &str, asal: &str) -> Result<[f32; 4], String> {
    let p: Vec<f32> = v.split_whitespace().map(|s| px(s, asal)).collect::<Result<_, _>>()?;
    match p.as_slice() {
        [a] => Ok([*a, *a, *a, *a]),
        [t, r] => Ok([*t, *r, *t, *r]),
        [t, r, b] => Ok([*t, *r, *b, *r]),
        [t, r, b, l] => Ok([*t, *r, *b, *l]),
        _ => Err(format!("{asal}: nilai sisi tidak valid: {v}")),
    }
}

pub(crate) fn px(v: &str, asal: &str) -> Result<f32, String> {
    v.strip_suffix("px")
        .or((v == "0").then_some(v))
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| format!("{asal}: hanya satuan px yang didukung di sini, dapat '{v}'"))
}

/// px atau persen, sebagai ekspresi taffy.
pub(crate) fn panjang(v: &str, asal: &str) -> Result<String, String> {
    if v == "auto" {
        return Ok("auto()".to_string());
    }
    match v.strip_suffix('%') {
        Some(n) => {
            let n: f32 = n.parse().map_err(|_| format!("{asal}: persen rusak: {v}"))?;
            Ok(format!("percent({:?}_f32)", n / 100.0))
        }
        None => Ok(format!("length({:?}_f32)", px(v, asal)?)),
    }
}

fn parse_durasi(v: &str) -> Option<f32> {
    if let Some(ms) = v.strip_suffix("ms") {
        return ms.parse::<f32>().ok().map(|n| n / 1000.0);
    }
    v.strip_suffix('s')?.parse::<f32>().ok()
}

impl Penerjemah<'_> {
    pub(crate) fn nilai<'v>(&'v self, v: &'v str) -> &'v str {
        v.strip_prefix("var(")
            .and_then(|r| r.strip_suffix(')'))
            .and_then(|n| self.var.get(n))
            .map_or(v, String::as_str)
    }

    pub(crate) fn warna(&self, v: &str, sekarang: &str, asal: &str) -> Result<String, String> {
        if v == "currentColor" {
            return Ok(sekarang.to_string());
        }
        v.strip_prefix("var(")
            .and_then(|r| r.strip_suffix(')'))
            .and_then(|n| WARNA.iter().find(|w| w.0 == n))
            .map(|w| format!("Warna::{}", w.1))
            .ok_or_else(|| format!("{asal}: warna harus salah satu var() dari token.css, dapat '{v}'"))
    }

    /// var(--x) untuk warna dibiarkan apa adanya (dipetakan ke tema saat berjalan).
    pub(crate) fn var_mentah(&self, v: &str, asal: &str) -> Result<String, String> {
        if v == "inherit" || v == "currentColor" || v.starts_with("var(") {
            return Ok(v.to_string());
        }
        WARNA
            .iter()
            .find(|w| self.var.get(w.0).is_some_and(|x| x == v))
            .map(|w| format!("var({})", w.0))
            .ok_or_else(|| format!("{asal}: warna harus dari token.css, dapat '{v}'"))
    }

    pub(crate) fn parse_offset(&self, v: &str, asal: &str) -> Result<(f32, bool), String> {
        let v = self.nilai(v);
        if let Some(n) = v.strip_suffix('%') {
            return Ok((n.parse::<f32>().map_err(|_| format!("{asal}: persen rusak: {v}"))? / 100.0, true));
        }
        Ok((px(v, asal)?, false))
    }

    pub(crate) fn parse_translate(&self, v: &str, asal: &str) -> Result<((f32, bool), (f32, bool)), String> {
        let p: Vec<&str> = v.split_whitespace().collect();
        match p.as_slice() {
            [x] => Ok((self.parse_offset(x, asal)?, (0.0, false))),
            [x, y] => Ok((self.parse_offset(x, asal)?, self.parse_offset(y, asal)?)),
            _ => Err(format!("{asal}: nilai translate tidak valid: {v}")),
        }
    }

    pub(crate) fn parse_filter_brightness(&self, v: &str, asal: &str) -> Result<f32, String> {
        if v == "none" {
            return Ok(1.0);
        }
        v.strip_prefix("brightness(")
            .and_then(|s| s.strip_suffix(')'))
            .and_then(|n| n.trim().parse::<f32>().ok())
            .ok_or_else(|| format!("{asal}: filter belum didukung: {v}"))
    }

    pub(crate) fn parse_box_shadow(&self, v: &str, sekarang: &str, asal: &str) -> Result<Option<String>, String> {
        if v == "none" {
            return Ok(None);
        }
        let parts: Vec<&str> = v.split_whitespace().collect();
        if let Some(rest) = parts.strip_prefix(&["inset"]) {
            if rest.len() == 5 {
                let tebal = px(rest[3], asal)?;
                let c = self.warna(&self.var_mentah(rest[4], asal)?, sekarang, asal)?;
                return Ok(Some(format!("Bayangan::Inset {{ tebal: {tebal:?}, warna: {c} }}")));
            }
        }
        if parts.len() >= 4 {
            let dx = px(parts[0], asal)?;
            let dy = px(parts[1], asal)?;
            let kabur = px(parts[2], asal)?;
            let warna_str = parts[3..].join("");
            let alfa = warna_str
                .strip_prefix("rgba(")
                .and_then(|s| s.strip_suffix(')'))
                .and_then(|s| s.split(',').nth(3))
                .and_then(|a| a.trim().parse::<f32>().ok())
                .unwrap_or(0.35);
            return Ok(Some(format!("Bayangan::Jatuh {{ dx: {dx:?}, dy: {dy:?}, kabur: {kabur:?}, alfa: {alfa:?} }}")));
        }
        Err(format!("{asal}: box-shadow belum didukung: {v}"))
    }

    pub(crate) fn parse_animation(&self, v: &str, asal: &str) -> Result<Option<String>, String> {
        if v == "none" {
            return Ok(None);
        }
        let (mut nama, mut durasi, mut tunda) = ("", None, 0.0f32);
        let (mut ulang, mut balik, mut tahan) = (false, false, false);
        let mut kurva = "Kurva::Ease".to_string();
        for t in v.split_whitespace() {
            if let Some(d) = parse_durasi(t) {
                if durasi.is_none() { durasi = Some(d); } else { tunda = d; }
            } else if t == "infinite" { ulang = true; }
            else if t == "alternate" { balik = true; }
            else if t == "forwards" { tahan = true; }
            else if t == "linear" { kurva = "Kurva::Linear".into(); }
            else if t == "ease" { kurva = "Kurva::Ease".into(); }
            else if t == "ease-out" { kurva = "Kurva::EaseOut".into(); }
            else if t == "ease-in-out" { kurva = "Kurva::EaseInOut".into(); }
            else if let Some(b) = t.strip_prefix("cubic-bezier(").and_then(|s| s.strip_suffix(')')) {
                let n: Vec<f32> = b.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if n.len() == 4 {
                    kurva = format!("Kurva::CubicBezier({:?}, {:?}, {:?}, {:?})", n[0], n[1], n[2], n[3]);
                }
            } else if matches!(t, "both" | "backwards" | "normal" | "reverse") {
                // kata kunci opsional diterima
            } else if nama.is_empty() {
                nama = t;
            }
        }
        let Some(frames) = self.keyframes.get(nama) else {
            return Err(format!("{asal}: @keyframes '{nama}' tidak ditemukan untuk animation: {v}"));
        };
        let durasi = durasi.unwrap_or(0.0);
        let mut kf_kode = Vec::new();
        for (p, decls) in frames {
            let (mut alfa, mut tx, mut ty, mut sx, mut sy, mut rot_x) = (None, None, None, None, None, None);
            for (k, fv) in decls {
                match k.as_str() {
                    "opacity" => alfa = Some(fv.parse::<f32>().map_err(|_| format!("{asal}: opacity rusak: {fv}"))?),
                    "translate" => {
                        let (x, y) = self.parse_translate(fv, asal)?;
                        tx = Some(x);
                        ty = Some(y);
                    }
                    "scale" => {
                        let n: f32 = fv.parse().map_err(|_| format!("{asal}: scale rusak: {fv}"))?;
                        (sx, sy) = (Some(n), Some(n));
                    }
                    "transform" if fv == "none" => (sx, sy, rot_x) = (Some(1.0), Some(1.0), Some(0.0)),
                    "transform" => {
                        for fn_tok in fv.split_whitespace() {
                            if let Some(a) = fn_tok.strip_prefix("scaleY(").and_then(|s| s.strip_suffix(')')) {
                                sy = Some(a.parse().map_err(|_| format!("{asal}: scaleY rusak: {a}"))?);
                            } else if let Some(a) = fn_tok.strip_prefix("scaleX(").and_then(|s| s.strip_suffix(')')) {
                                sx = Some(a.parse().map_err(|_| format!("{asal}: scaleX rusak: {a}"))?);
                            } else if let Some(a) = fn_tok.strip_prefix("scale(").and_then(|s| s.strip_suffix(')')) {
                                let n: f32 = a.parse().map_err(|_| format!("{asal}: scale rusak: {a}"))?;
                                (sx, sy) = (Some(n), Some(n));
                            } else if let Some(a) = fn_tok.strip_prefix("rotateX(").and_then(|s| s.strip_suffix("deg)")) {
                                rot_x = Some(a.parse().map_err(|_| format!("{asal}: rotateX rusak: {a}"))?);
                            } else if let Some(a) = fn_tok.strip_prefix("translateY(").and_then(|s| s.strip_suffix(')')) {
                                ty = Some(self.parse_offset(a, asal)?);
                            } else if let Some(a) = fn_tok.strip_prefix("translateX(").and_then(|s| s.strip_suffix(')')) {
                                tx = Some(self.parse_offset(a, asal)?);
                            }
                        }
                    }
                    _ => {}
                }
            }
            let fmt_f = |o: Option<f32>| o.map_or("None".into(), |v| format!("Some({v:?})"));
            let fmt_o = |o: Option<(f32, bool)>| o.map_or("None".into(), |(v, pct)| format!("Some(({v:?}, {pct}))"));
            kf_kode.push(format!(
                "FrameKunci {{ p: {p:?}, alfa: {}, tx: {}, ty: {}, sx: {}, sy: {}, rot_x: {} }}",
                fmt_f(alfa), fmt_o(tx), fmt_o(ty), fmt_f(sx), fmt_f(sy), fmt_f(rot_x)
            ));
        }
        Ok(Some(format!(
            "Animasi {{ durasi: {durasi:?}, tunda: {tunda:?}, ulang: {ulang}, balik: {balik}, tahan: {tahan}, kurva: {kurva}, frame: vec![{}] }}",
            kf_kode.join(", ")
        )))
    }

    pub(crate) fn parse_gradient(&self, v: &str, sekarang: &str, asal: &str) -> Result<(bool, String, String), String> {
        let isi = v
            .strip_prefix("linear-gradient(")
            .and_then(|s| s.strip_suffix(')'))
            .ok_or_else(|| format!("{asal}: linear-gradient rusak: {v}"))?;
        let parts: Vec<&str> = isi.split(',').map(str::trim).collect();
        let (mendatar, c1, c2) = match parts.as_slice() {
            [a, b] | ["to bottom", a, b] => (false, *a, *b),
            ["to right", a, b] => (true, *a, *b),
            _ => return Err(format!("{asal}: linear-gradient hanya mendukung 2 warna (to bottom | to right), dapat '{v}'")),
        };
        let w1 = self.warna(&self.var_mentah(c1, asal)?, sekarang, asal)?;
        let w2 = self.warna(&self.var_mentah(c2, asal)?, sekarang, asal)?;
        Ok((mendatar, w1, w2))
    }

    pub(crate) fn parse_span(&self, v: &str, asal: &str) -> Result<String, String> {
        let n: u16 = v
            .strip_prefix("span")
            .map(str::trim)
            .and_then(|s| s.parse().ok())
            .filter(|&n: &u16| n > 0)
            .ok_or_else(|| format!("{asal}: hanya 'span N' yang didukung: {v}"))?;
        Ok(format!("Line {{ start: auto(), end: span({n}) }}"))
    }

    pub(crate) fn parse_border(&self, v: &str, sekarang: &str, asal: &str) -> Result<Option<(f32, String)>, String> {
        if v == "0" || v == "none" {
            return Ok(None);
        }
        let parts: Vec<&str> = v.split_whitespace().collect();
        if parts.len() != 3 || parts[1] != "solid" {
            return Err(format!("{asal}: format border belum didukung (pakai '0', 'none', atau '<N>px solid var(--...)'), dapat '{v}'"));
        }
        let tebal = px(parts[0], asal)?;
        let warna = self.warna(&self.var_mentah(parts[2], asal)?, sekarang, asal)?;
        Ok(Some((tebal, warna)))
    }

    pub(crate) fn empat_panjang(&self, v: &str, asal: &str) -> Result<[String; 4], String> {
        let p: Vec<String> = v.split_whitespace().map(|s| panjang(self.nilai(s), asal)).collect::<Result<_, _>>()?;
        match p.as_slice() {
            [a] => Ok([a.clone(), a.clone(), a.clone(), a.clone()]),
            [t, r] => Ok([t.clone(), r.clone(), t.clone(), r.clone()]),
            [t, r, b] => Ok([t.clone(), r.clone(), b.clone(), r.clone()]),
            [t, r, b, l] => Ok([t.clone(), r.clone(), b.clone(), l.clone()]),
            _ => Err(format!("{asal}: nilai inset tidak valid: {v}")),
        }
    }

    pub(crate) fn empat_radius(&self, v: &str, asal: &str) -> Result<[f32; 4], String> {
        let p: Vec<f32> = v.split_whitespace().map(|s| px(self.nilai(s), asal)).collect::<Result<_, _>>()?;
        match p.as_slice() {
            [a] => Ok([*a, *a, *a, *a]),
            [tl, tr] => Ok([*tl, *tr, *tl, *tr]),
            [tl, tr, br] => Ok([*tl, *tr, *br, *tr]),
            [tl, tr, br, bl] => Ok([*tl, *tr, *br, *bl]),
            _ => Err(format!("{asal}: nilai border-radius tidak valid: {v}")),
        }
    }
}
