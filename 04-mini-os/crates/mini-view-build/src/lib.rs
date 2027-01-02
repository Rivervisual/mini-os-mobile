//! Menerjemahkan `ui/<layar>.html` + `ui/token.css` menjadi kode Rust untuk `mini-view`.
//! Apa pun yang tidak dikenal menghentikan build dengan nama berkas dan baris.
mod css;
mod nilai;
mod penerjemah;

use roxmltree::Document;
use std::{collections::HashMap, env, fmt::Write, fs, path::Path};

use css::baca_css;
use penerjemah::{Penerjemah, Warisan};

/// Dipanggil dari build.rs. Hasil: `$OUT_DIR/layar/<nama>.rs` + `$OUT_DIR/layar.rs`.
/// Semua `ui/*.html`, urut nama: menambah layar cukup menambah berkas.
pub fn semua_layar() -> Vec<String> {
    nama_berkas("ui", "html")
}

/// Nama berkas (tanpa akhiran) di `dir` yang berakhiran `akhiran`.
pub fn nama_berkas(dir: &str, akhiran: &str) -> Vec<String> {
    println!("cargo:rerun-if-changed={dir}");
    let mut v: Vec<String> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{dir}: {e}"))
        .filter_map(|b| {
            let p = b.ok()?.path();
            (p.extension()? == akhiran).then(|| p.file_stem()?.to_str().map(str::to_string))?
        })
        .collect();
    v.sort();
    v
}

fn tulis_bila_berubah(jalur: &Path, isi: &str) {
    if fs::read_to_string(jalur).ok().as_deref() != Some(isi) {
        fs::write(jalur, isi).unwrap();
    }
}

pub fn bangun<S: AsRef<str>>(layar: &[S]) {
    let out_dir = Path::new(&env::var("OUT_DIR").unwrap()).to_path_buf();
    let dir_layar = out_dir.join("layar");
    fs::create_dir_all(&dir_layar).unwrap();

    let mut daftar = String::from("// DIBUAT OLEH mini-view-build. Jangan diedit.\n");
    let token = baca("ui/token.css");
    let mut aktif = Vec::with_capacity(layar.len());
    for nama in layar {
        let nama = nama.as_ref();
        let jalur = format!("ui/{nama}.html");
        let sumber = baca(&jalur);
        let isi = format!(
            "// DIBUAT OLEH mini-view-build dari {jalur}. Jangan diedit.\n#[allow(unused_imports)]\nuse super::*;\n{}",
            terjemahkan(nama, &jalur, &sumber, &token).unwrap_or_else(|e| panic!("\n\n{e}\n\n"))
        );
        let file_rs = dir_layar.join(format!("{nama}.rs"));
        tulis_bila_berubah(&file_rs, &isi);
        let path_rs = file_rs.to_string_lossy().replace('\\', "/");
        writeln!(daftar, "#[path = \"{path_rs}\"]\nmod {nama};\npub use self::{nama}::*;").unwrap();
        aktif.push(format!("{nama}.rs"));
    }

    // Bersihkan berkas layar lama yang sudah dihapus dari `ui/`.
    for entri in fs::read_dir(&dir_layar).unwrap().flatten() {
        let p = entri.path();
        if p.extension().and_then(|e| e.to_str()) == Some("rs") {
            let nama_berkas = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !aktif.iter().any(|a| a == nama_berkas) {
                let _ = fs::remove_file(p);
            }
        }
    }

    tulis_bila_berubah(&out_dir.join("layar.rs"), &daftar);
}

fn baca(jalur: &str) -> String {
    println!("cargo:rerun-if-changed={jalur}");
    fs::read_to_string(jalur).unwrap_or_else(|e| panic!("{jalur}: {e}")).replace("\r\n", "\n")
}

/// Kode Rust untuk satu layar: `<Nama>Data`, `<Nama>Aksi`, dan fungsi `<nama>()`.
pub fn terjemahkan(nama: &str, berkas: &str, sumber: &str, token: &str) -> Result<String, String> {
    let bungkus = format!("<akar>{sumber}</akar>");
    let dok = Document::parse(&bungkus).map_err(|e| format!("{berkas}: HTML tidak rapi: {e}"))?;
    let mut aturan = Vec::new();
    let mut keyframes = HashMap::new();
    baca_css(token, "ui/token.css", 1, &mut aturan, &mut keyframes)?;
    for style in dok.root_element().children().filter(|n| n.tag_name().name() == "style") {
        let baris = dok.text_pos_at(style.range().start).row as usize;
        baca_css(style.text().unwrap_or(""), berkas, baris, &mut aturan, &mut keyframes)?;
    }
    let var: HashMap<String, String> =
        aturan.iter().filter(|a| a.pemilih == [":root"]).flat_map(|a| a.daftar.iter().cloned()).collect();
    aturan.retain(|a| a.pemilih != [":root"]);
    let akar = dok
        .root_element()
        .children()
        .find(|e| e.is_element() && e.tag_name().name() != "style")
        .ok_or_else(|| format!("{berkas}: tidak ada elemen"))?;
    let tipe = format!("{}{}", nama[..1].to_uppercase(), &nama[1..]);
    let mut p = Penerjemah {
        berkas,
        aturan,
        keyframes,
        var,
        leluhur: vec![],
        teks: vec![],
        angka: vec![],
        kurva: vec![],
        ikon: vec![],
        aksi: vec![],
        syarat: vec![],
        daftar: vec![],
        dalam_daftar: false,
        nama_aksi: format!("{tipe}Aksi"),
    };
    let awal = Warisan { warna: "Warna::Fg".into(), huruf: 14.0, baris: (1.25, true), jarak: 0.0, tabular: false, tengah: false };
    let pohon = p.simpul(akar, &awal, &[], None)?;
    let medan: Vec<String> = p
        .teks
        .iter()
        .map(|n| format!("pub {n}: String"))
        .chain(p.angka.iter().map(|n| format!("pub {n}: f32")))
        .chain(p.kurva.iter().map(|n| format!("pub {n}: Vec<f32>")))
        .chain(p.ikon.iter().map(|n| format!("pub {n}: MiniIcon")))
        .chain(p.syarat.iter().map(|n| format!("pub {n}: bool")))
        .chain(p.daftar.iter().map(|(n, _)| format!("pub {n}: Vec<{tipe}{}{}>", n[..1].to_uppercase(), &n[1..])))
        .collect();
    let varian: Vec<String> = p.aksi.iter().map(|(n, angka)| if *angka { format!("{n}(u32)") } else { n.clone() }).collect();
    let mut butir = String::new();
    for (n, medan) in &p.daftar {
        let medan: Vec<String> = medan.iter().map(|(m, t)| format!("pub {m}: {t}")).collect();
        writeln!(butir, "pub struct {tipe}{}{} {{ {} }}", n[..1].to_uppercase(), &n[1..], medan.join(", ")).unwrap();
    }
    Ok(butir + &format!(
        "pub struct {tipe}Data {{ {} }}\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum {tipe}Aksi {{ {} }}\n#[allow(unused_variables)]\npub fn {nama}(data: &{tipe}Data) -> Simpul<{tipe}Aksi> {{ {pohon} }}\n",
        medan.join(", "),
        varian.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::terjemahkan;

    const TOKEN: &str = ":root { --fg: #ffffff; --acc: #60cdff; }";

    fn coba(html: &str) -> Result<String, String> {
        terjemahkan("uji", "ui/uji.html", html, TOKEN)
    }

    #[test]
    fn yang_didukung_lolos() {
        let k = coba("<div class=\"a\"><p data-text=\"n\">0</p><div data-tap=\"pra:5\"></div></div>\n<style>.a p { color: var(--acc); }</style>").unwrap();
        assert!(k.contains("pub n: String") && k.contains("Pra(u32)") && k.contains("Warna::Acc"));
    }

    #[test]
    fn tahap_satu_css_didukung() {
        let tok = ":root { --fg: #ffffff; --acc: #60cdff; --on: #071018; --ter: #7a7f8b; --line: rgba(255,255,255,.1); --r-lembar: 20px; }";
        let html = "<div class=\"s\"><div class=\"k\" data-tap=\"ok\"></div></div>\n<style>.s { inset: 0 0 auto; border-radius: var(--r-lembar) var(--r-lembar) 0 0; border: 2px solid var(--ter); border-top: 1px solid var(--line); place-items: center; z-index: 5; }\n.k:active { background: var(--acc); color: var(--on); z-index: 2; opacity: 0.9; }</style>";
        let k = terjemahkan("uji", "ui/uji.html", html, tok).unwrap();
        assert!(k.contains("sudut: Some([20.0, 20.0, 0.0, 0.0])"), "{k}");
        assert!(k.contains("garis: Some((2.0, Warna::Ter))"), "{k}");
        assert!(k.contains("garis_atas: Some((1.0, Warna::Line))"), "{k}");
        assert!(k.contains("z: 5"), "{k}");
        assert!(k.contains("Aktif { latar: Some(Warna::Acc), warna: Some(Warna::On), alfa: Some(0.9), z: Some(2)"), "{k}");
        assert!(k.contains("AlignItems::Center") && k.contains("JustifyContent::Center"), "{k}");
    }

    #[test]
    fn tahap_dua_css_didukung() {
        let tok = ":root { --fg: #ffffff; --acc: #60cdff; --card: #212227; --line: rgba(255,255,255,.1); }";
        let html = "<div class=\"g\"><div class=\"t\">hi</div></div>\n<style>.g { display: grid; grid-template-columns: repeat(4, 1fr); grid-auto-rows: 80px; justify-items: center; }\n.t { grid-column: span 2; grid-row: span 2; font-weight: 400; outline: 1px solid var(--line); outline-offset: -3px; background: linear-gradient(to right, var(--card), var(--acc)); }</style>";
        let k = terjemahkan("uji", "ui/uji.html", html, tok).unwrap();
        assert!(k.contains("grid_auto_rows: vec![length(80.0_f32)]"), "{k}");
        assert!(k.contains("justify_items: Some(AlignItems::Center)"), "{k}");
        assert!(k.contains("grid_column: Line { start: auto(), end: span(2) }"), "{k}");
        assert!(k.contains("grid_row: Line { start: auto(), end: span(2) }"), "{k}");
        assert!(k.contains("tepi_luar: Some((1.0, Warna::Line, -3.0))"), "{k}");
        assert!(k.contains("gradien: Some((true, Warna::Card, Warna::Acc))"), "{k}");
    }

    #[test]
    fn tahap_tiga_animasi_dan_efek_didukung() {
        let tok = ":root { --fg: #ffffff; --acc: #60cdff; --bad: #ff99a4; --card: #212227; }";
        let html = "<div class=\"a\" data-tap=\"ok\"><div class=\"b\">hi</div></div>\n<style>@keyframes flip{0%,88%,100%{transform:none}94%{transform:rotateX(90deg)}}\n@keyframes fall{0%{translate:0 -3px;opacity:.35}40%{opacity:1}100%{translate:-2px 5px;opacity:.35}}\n.a { animation: flip 9s infinite; box-shadow: 0 8px 24px rgba(0,0,0,.35); border: 2px solid var(--fg); border-color: var(--acc); cursor: pointer; }\n.a:active { filter: brightness(1.18); }\n.b { animation: fall 1.4s linear infinite; box-shadow: inset 0 0 0 2px var(--bad); font: 16px/1.5 Inter; overflow-wrap: break-word; }</style>";
        let k = terjemahkan("uji", "ui/uji.html", html, tok).unwrap();
        assert!(k.contains("animasi: Some(Animasi { durasi: 9.0"), "{k}");
        assert!(k.contains("rot_x: Some(90.0)"), "{k}");
        assert!(k.contains("Bayangan::Jatuh"), "{k}");
        assert!(k.contains("Bayangan::Inset { tebal: 2.0, warna: Warna::Bad }"), "{k}");
        assert!(k.contains("garis: Some((2.0, Warna::Acc))"), "{k}");
        assert!(k.contains("cerah: Some(1.18)"), "{k}");
        assert!(k.contains("huruf: 16.0"), "{k}");
    }

    #[test]
    fn data_delay_mengisi_tunda_animasi() {
        let tok = ":root { --acc: #60cdff; }";
        let html = "<div><div class=\"s\" data-for=\"sel\" data-delay=\"item.d\"></div></div>\n<style>@keyframes boot { to { opacity: 1; } } .s { animation: boot 0.5s ease-out forwards; }</style>";
        let k = terjemahkan("uji", "ui/uji.html", html, tok).unwrap();
        assert!(k.contains("tunda: item.d,"), "{k}");
        assert!(k.contains("pub d: f32"), "{k}");
    }

    #[test]
    fn yang_tidak_didukung_menyebut_baris() {
        for (html, cari) in [
            ("<div></div>\n<style>\ndiv { float: left; }</style>", "ui/uji.html:3: CSS belum didukung"),
            ("<div></div>\n<style>div { color: #ff0000; }</style>", "warna harus"),
            ("<div></div>\n<style>div:hover { opacity: 1; }</style>", "pemilih belum didukung"),
            ("<div></div>\n<style>div { border: 1px dashed var(--fg); }</style>", "border belum didukung"),
            ("<div></div>\n<style>div:active { float: left; }</style>", "CSS :active belum didukung"),
            ("<div></div>\n<style>div { grid-column: 1 / 3; }</style>", "span N"),
            ("<div></div>\n<style>div { background: linear-gradient(45deg, var(--fg), var(--acc)); }</style>", "linear-gradient"),
            ("<div>\n<p onclick=\"x\">a</p></div>", "ui/uji.html:2: atribut belum didukung"),
        ] {
            let e = coba(html).unwrap_err();
            assert!(e.contains(cari), "{e}");
        }
    }
}
