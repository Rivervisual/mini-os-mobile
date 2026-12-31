//! Layar ditemukan sendiri: `ui/*.html` diterjemahkan, `src/mini/kadar/*.rs` didaftarkan.
//! Menambah layar tidak perlu menyunting berkas bersama.
use std::fmt::Write;

fn main() {
    let layar = mini_view_build::semua_layar();
    mini_view_build::bangun(&layar);

    println!("cargo:rerun-if-changed=src/mini/kadar");
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap().replace('\\', "/");
    let modul: Vec<String> = mini_view_build::nama_berkas("src/mini/kadar", "rs").into_iter().filter(|n| n != "mod").collect();
    let besar = |n: &str| format!("{}{}", n[..1].to_uppercase(), &n[1..]);
    let mut kode = String::new();
    for n in &modul {
        writeln!(kode, "#[path = \"{dir}/src/mini/kadar/{n}.rs\"]\npub(crate) mod {n};").unwrap();
    }
    kode += "/// Aksi semua layar; satu varian per `ui/*.html`.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Aksi {\n";
    for n in &layar {
        writeln!(kode, "    {0}(crate::apps::layar::{0}Aksi),", besar(n)).unwrap();
    }
    kode += "}\nstatic DAFTAR: &[(&str, &dyn Jembatan)] = &[\n";
    for n in &modul {
        writeln!(kode, "    (\"{n}\", &{n}::L),").unwrap();
    }
    kode += "];\n";
    std::fs::write(format!("{}/jembatan.rs", std::env::var("OUT_DIR").unwrap()), kode).unwrap();
}
