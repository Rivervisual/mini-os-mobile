//! Pohon kotak hasil terjemahan HTML: disusun dengan taffy, digambar lewat `UiPainter`.
//! Ukuran di pohon memakai piksel CSS; satu piksel CSS = `SKALA` piksel layar.
mod animasi;
mod gambar;
mod gaya;
pub mod hot;
mod huruf;
mod petak;

use mini_ui_kit::{MiniIcon, MiniIconCache, UiPainter};
pub use taffy;
use taffy::prelude::*;
use taffy::{BoxSizing, Style};

pub use animasi::{kurva, Animasi, FrameKunci, Kurva};
pub use gaya::{Aktif, Bayangan, Tema, Warna};
pub use huruf::Huruf;
pub use petak::petak;

use animasi::{hitung_xf, Xf};
use gambar::gambar_kotak;

pub const SKALA: f32 = 2.0;

pub struct Simpul<A> {
    pub tag: &'static str,
    pub kelas: &'static str,
    pub gaya: Style,
    pub latar: Option<Warna>,
    pub radius: f32,
    /// Radius 4 sudut [kiri-atas, kanan-atas, kanan-bawah, kiri-bawah] bila berbeda.
    pub sudut: Option<[f32; 4]>,
    /// Latar gradien 2 warna (`(mendatar, awal, akhir)`).
    pub gradien: Option<(bool, Warna, Warna)>,
    /// Garis luar (`(tebal_px, warna, offset_px)`).
    pub tepi_luar: Option<(f32, Warna, f32)>,
    /// Garis tepi penuh (`border: <tebal>px solid <warna>`).
    pub garis: Option<(f32, Warna)>,
    /// Garis tepi atas (`border-top: <tebal>px solid <warna>`).
    pub garis_atas: Option<(f32, Warna)>,
    /// Urutan tumpuk (`z-index`); default 0.
    pub z: i32,
    /// Override gaya saat ditekan (`:active`).
    pub aktif: Option<Aktif>,
    /// Bayangan (`box-shadow`).
    pub bayangan: Option<Bayangan>,
    /// Pengali kecerahan (`filter: brightness(N)`), default 1.0.
    pub cerah: f32,
    /// Geser statis (`translate: x y`), `(nilai, persen)`.
    pub geser_statis: Option<((f32, bool), (f32, bool))>,
    /// Titik asal transform (`transform-origin`), default `(0.5, 0.5)`.
    pub asal_skala: (f32, f32),
    /// Animasi CSS (`@keyframes`).
    pub animasi: Option<Animasi>,
    pub alfa: f32,
    pub warna: Warna,
    pub huruf: f32,
    pub jarak: f32,
    pub tabular: bool,
    pub tengah: bool,
    pub teks: Option<String>,
    /// Teks yang lebih lebar dari kotaknya dipotong dengan titik tiga.
    pub pangkas: bool,
    /// Teks dipecah ke baris berikutnya; nilainya tinggi satu baris (piksel CSS).
    pub bungkus: Option<f32>,
    /// Garis di tengah teks (`text-decoration: line-through`).
    pub coret: bool,
    pub ikon: Option<MiniIcon>,
    pub aksi: Option<A>,
    /// Hanya terlihat dari (1 - nilai) x tinggi ke bawah.
    pub potong: Option<f32>,
    /// `potong` berlaku mendatar: hanya terlihat dari kiri sampai nilai x lebar.
    pub mendatar: bool,
    /// Isi boleh lebih tinggi dari kotak dan digulir tegak (`data-scroll`).
    pub gulir: bool,
    /// Isi yang keluar dari kotaknya tidak digambar.
    pub klip: bool,
    /// Ikut digeser oleh `Keadaan::geser` (angka yang baru berubah).
    pub gerak: bool,
    /// Latar hanya mengisi di bawah garis ini: tinggi 0..1 pada titik berjarak sama dari kiri ke kanan.
    pub kurva: Vec<f32>,
    pub anak: Vec<Simpul<A>>,
}

/// Gaya bawaan kode hasil terjemahan (sama dengan `box-sizing: border-box`).
pub fn gaya() -> Style {
    Style { box_sizing: BoxSizing::BorderBox, ..Default::default() }
}

/// margin/padding dalam urutan CSS: atas, kanan, bawah, kiri.
pub fn sisi<T: FromLength>(atas: f32, kanan: f32, bawah: f32, kiri: f32) -> Rect<T> {
    Rect { left: length(kiri), right: length(kanan), top: length(atas), bottom: length(bawah) }
}

impl<A> Simpul<A> {
    /// Kotak kosong; kode hasil terjemahan hanya menulis yang berbeda dari ini.
    pub fn baru() -> Self {
        Simpul {
            tag: "", kelas: "", gaya: gaya(), latar: None, radius: 0.0, sudut: None, gradien: None, tepi_luar: None, garis: None, garis_atas: None, z: 0, aktif: None, bayangan: None, cerah: 1.0, geser_statis: None, asal_skala: (0.5, 0.5), animasi: None, alfa: 1.0, warna: Warna::Fg, huruf: 14.0, jarak: 0.0, tabular: false,
            tengah: false, teks: None, pangkas: false, bungkus: None, coret: false, ikon: None, aksi: None, potong: None, mendatar: false, gulir: false, klip: false, gerak: false, kurva: Vec::new(), anak: Vec::new(),
        }
    }
}

pub(crate) struct Kotak<A> {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub atas: f32,
    pub kanan: f32,
    pub jendela: (f32, f32),
    pub latar: Option<Warna>,
    pub radius: f32,
    pub sudut: Option<[f32; 4]>,
    pub gradien: Option<(bool, Warna, Warna)>,
    pub tepi_luar: Option<(f32, Warna, f32)>,
    pub garis: Option<(f32, Warna)>,
    pub garis_atas: Option<(f32, Warna)>,
    pub z: i32,
    pub aktif: Option<Aktif>,
    pub bayangan: Option<Bayangan>,
    pub cerah: f32,
    pub geser_statis: Option<((f32, bool), (f32, bool))>,
    pub asal_skala: (f32, f32),
    pub animasi: Option<Animasi>,
    pub alfa: f32,
    pub warna: Warna,
    pub huruf: f32,
    pub jarak: f32,
    pub tabular: bool,
    pub tengah: bool,
    pub teks: Option<String>,
    pub bantalan: [f32; 4],
    pub naik: f32,
    pub pangkas: bool,
    pub bungkus: Option<f32>,
    pub coret: bool,
    pub ikon: Option<MiniIcon>,
    pub aksi: Option<A>,
    pub gerak: bool,
    pub kurva: Vec<f32>,
    pub induk: Option<usize>,
}

/// Hasil susun: daftar kotak berurutan gambar.
pub struct Susunan<A> {
    kotak: Vec<Kotak<A>>,
    gulir_maks: f32,
    gulir_kini: f32,
}

/// Hal yang berubah antar frame tanpa menyusun ulang.
pub struct Keadaan<A> {
    pub ditekan: Option<A>,
    /// (geser tegak dalam piksel CSS, kepekatan) untuk simpul `data-anim`.
    pub geser: (f32, f32),
    /// Waktu berjalan dalam detik untuk evaluasi `@keyframes`.
    pub waktu: f32,
}

impl<A> Default for Keadaan<A> {
    fn default() -> Self {
        Keadaan { ditekan: None, geser: (0.0, 1.0), waktu: 0.0 }
    }
}

struct Teks {
    lebar: f32,
    bungkus: Option<(String, f32, f32, bool, f32)>,
}

fn ukur(f: &mut Huruf, teks: &Teks, diketahui: Size<Option<f32>>, ruang: Size<AvailableSpace>) -> Size<f32> {
    let Some((isi, huruf, jarak, tabular, baris)) = &teks.bungkus else {
        return Size { width: diketahui.width.unwrap_or(teks.lebar), height: diketahui.height.unwrap_or(0.0) };
    };
    let batas = diketahui.width.unwrap_or(match ruang.width {
        AvailableSpace::Definite(w) => w,
        AvailableSpace::MinContent => 0.0,
        AvailableSpace::MaxContent => f32::INFINITY,
    });
    let isi = f.pecah(isi, batas, *huruf, *jarak, *tabular);
    let lebar = isi.iter().map(|b| f.lebar(b, *huruf, *jarak, *tabular)).fold(0.0, f32::max);
    Size { width: diketahui.width.unwrap_or(lebar), height: diketahui.height.unwrap_or(isi.len() as f32 * baris) }
}

fn pasang<A>(t: &mut TaffyTree<Teks>, f: &mut Huruf, s: &Simpul<A>) -> NodeId {
    let anak: Vec<_> = s.anak.iter().map(|a| pasang(t, f, a)).collect();
    match &s.teks {
        Some(teks) if anak.is_empty() => {
            let lebar = f.lebar(teks, s.huruf, s.jarak, s.tabular);
            let bungkus = s.bungkus.map(|b| (teks.clone(), s.huruf, s.jarak, s.tabular, b));
            t.new_leaf_with_context(s.gaya.clone(), Teks { lebar, bungkus }).unwrap()
        }
        _ => t.new_with_children(s.gaya.clone(), &anak).unwrap(),
    }
}

#[allow(clippy::too_many_arguments)]
fn kumpulkan<A>(t: &TaffyTree<Teks>, id: NodeId, s: Simpul<A>, x: f32, y: f32, potong: f32, kanan: f32, jendela: (f32, f32), gulir: f32, tergulir: f32, induk: Option<usize>, out: &mut Susunan<A>) {
    let l = t.layout(id).unwrap();
    let (x, y, w, h) = (x + l.location.x, y + l.location.y, l.size.width, l.size.height);
    let (mut potong, mut kanan) = (potong, kanan);
    match s.potong {
        Some(v) if s.mendatar => kanan = kanan.min(x + w * v.clamp(0.0, 1.0)),
        Some(v) => potong = potong.max(y + h * (1.0 - v.clamp(0.0, 1.0))),
        None => {}
    }
    let (mut jendela_anak, mut naik) = (jendela, 0.0);
    if s.gulir {
        let isi = (0..s.anak.len())
            .map(|i| {
                let a = t.layout(t.child_at_index(id, i).unwrap()).unwrap();
                a.location.y + a.size.height
            })
            .fold(0.0, f32::max);
        let maks = (isi - h).max(0.0);
        out.gulir_maks = out.gulir_maks.max(maks);
        naik = gulir.clamp(0.0, maks);
        jendela_anak = (jendela.0.max(y), jendela.1.min(y + h));
    }
    let kanan_anak = if s.klip { kanan.min(x + w) } else { kanan };
    if s.klip {
        jendela_anak = (jendela_anak.0.max(y), jendela_anak.1.min(y + h));
    }
    let indeks = out.kotak.len();
    out.kotak.push(Kotak {
        jendela, x, y, w, h, atas: potong, kanan, latar: s.latar, radius: s.radius, sudut: s.sudut,
        gradien: s.gradien, tepi_luar: s.tepi_luar, garis: s.garis, garis_atas: s.garis_atas, z: s.z,
        aktif: s.aktif, bayangan: s.bayangan, cerah: s.cerah, geser_statis: s.geser_statis,
        asal_skala: s.asal_skala, animasi: s.animasi, alfa: s.alfa, warna: s.warna, huruf: s.huruf,
        jarak: s.jarak, tabular: s.tabular, tengah: s.tengah, teks: s.teks,
        bantalan: [l.padding.left, l.padding.top, l.padding.right, l.padding.bottom],
        naik: tergulir, pangkas: s.pangkas, bungkus: s.bungkus, coret: s.coret, ikon: s.ikon,
        aksi: s.aksi, gerak: s.gerak, kurva: s.kurva, induk,
    });
    for (i, a) in s.anak.into_iter().enumerate() {
        kumpulkan(t, t.child_at_index(id, i).unwrap(), a, x, y - naik, potong, kanan_anak, jendela_anak, gulir, tergulir + naik, Some(indeks), out);
    }
}

/// Susun pada layar `lebar` x `tinggi` piksel CSS.
pub fn susun<A>(pohon: Simpul<A>, lebar: f32, tinggi: f32, f: &mut Huruf) -> Susunan<A> {
    susun_gulir(pohon, lebar, tinggi, 0.0, f)
}

/// Seperti `susun`, dengan isi `data-scroll` digeser `gulir` piksel CSS ke atas.
pub fn susun_gulir<A>(pohon: Simpul<A>, lebar: f32, tinggi: f32, gulir: f32, f: &mut Huruf) -> Susunan<A> {
    let mut t: TaffyTree<Teks> = TaffyTree::new();
    t.disable_rounding();
    let akar = pasang(&mut t, f, &pohon);
    let ruang = Size { width: AvailableSpace::Definite(lebar), height: AvailableSpace::Definite(tinggi) };
    t.compute_layout_with_measure(akar, ruang, |diketahui, ruang, _, isi, _| match isi {
        Some(teks) => ukur(f, teks, diketahui, ruang),
        None => Size { width: diketahui.width.unwrap_or(0.0), height: diketahui.height.unwrap_or(0.0) },
    })
    .unwrap();
    let mut hasil = Susunan { kotak: Vec::new(), gulir_maks: 0.0, gulir_kini: 0.0 };
    let bebas = (f32::NEG_INFINITY, f32::INFINITY);
    kumpulkan(&t, akar, pohon, 0.0, 0.0, 0.0, f32::INFINITY, bebas, gulir, 0.0, None, &mut hasil);
    hasil.gulir_kini = gulir.clamp(0.0, hasil.gulir_maks);
    if hasil.kotak.iter().any(|k| k.z != 0) {
        let mut urutan: Vec<usize> = (0..hasil.kotak.len()).collect();
        urutan.sort_by_key(|&i| hasil.kotak[i].z);
        let mut peta = vec![0usize; urutan.len()];
        for (baru, &lama) in urutan.iter().enumerate() {
            peta[lama] = baru;
        }
        let mut lama_v: Vec<Option<Kotak<A>>> = hasil.kotak.into_iter().map(Some).collect();
        let mut baru_v = Vec::with_capacity(urutan.len());
        for &idx in &urutan {
            let mut k = lama_v[idx].take().unwrap();
            k.induk = k.induk.map(|p| peta[p]);
            baru_v.push(k);
        }
        hasil.kotak = baru_v;
    }
    hasil
}

impl<A: Copy + PartialEq> Susunan<A> {
    /// Ganti jenis aksi, supaya beberapa layar bisa disimpan dalam satu tipe.
    pub fn peta<B>(self, f: impl Fn(A) -> B) -> Susunan<B> {
        let kotak = self.kotak.into_iter().map(|k| Kotak {
            jendela: k.jendela, x: k.x, y: k.y, w: k.w, h: k.h, atas: k.atas, kanan: k.kanan, latar: k.latar, radius: k.radius, sudut: k.sudut, gradien: k.gradien, tepi_luar: k.tepi_luar, garis: k.garis, garis_atas: k.garis_atas, z: k.z, aktif: k.aktif, bayangan: k.bayangan, cerah: k.cerah, geser_statis: k.geser_statis, asal_skala: k.asal_skala, animasi: k.animasi, alfa: k.alfa,
            warna: k.warna, huruf: k.huruf, jarak: k.jarak, tabular: k.tabular, tengah: k.tengah,
            teks: k.teks, bantalan: k.bantalan, naik: k.naik, pangkas: k.pangkas, bungkus: k.bungkus, coret: k.coret, ikon: k.ikon, aksi: k.aksi.map(&f), gerak: k.gerak, kurva: k.kurva, induk: k.induk,
        });
        Susunan { kotak: kotak.collect(), gulir_maks: self.gulir_maks, gulir_kini: self.gulir_kini }
    }

    /// Geser isi `data-scroll` ke posisi baru tanpa menyusun ulang TaffyTree.
    pub fn set_gulir(&mut self, gulir_baru: f32) {
        let target = gulir_baru.clamp(0.0, self.gulir_maks);
        let delta = target - self.gulir_kini;
        if delta.abs() < 0.001 {
            return;
        }
        for k in &mut self.kotak {
            if k.jendela.0.is_finite() || k.jendela.1.is_finite() {
                k.y -= delta;
                k.naik = (k.naik + delta).max(0.0);
            }
        }
        self.gulir_kini = target;
    }

    /// Ada animasi CSS `@keyframes` yang perlu dirender berulang?
    pub fn ada_animasi(&self) -> bool {
        self.kotak.iter().any(|k| k.animasi.is_some())
    }

    /// Aksi di titik (piksel layar); kotak yang digambar terakhir menang.
    pub fn kena(&self, px: i32, py: i32) -> Option<A> {
        let (x, y) = (px as f32 / SKALA, py as f32 / SKALA);
        self.kotak
            .iter()
            .rev()
            .filter(|k| x >= k.x && x < k.x + k.w && y >= k.y && y < k.y + k.h && y >= k.jendela.0 && y < k.jendela.1)
            .find_map(|k| k.aksi)
    }

    /// Geseran terjauh bidang `data-scroll`; 0 bila tidak ada yang bisa digulir.
    pub fn gulir_maks(&self) -> f32 { self.gulir_maks }

    /// Posisi mendatar `px` di dalam tombol beraksi itu, 0..1.
    pub fn bagian(&self, aksi: A, px: i32) -> Option<f32> {
        let k = self.kotak.iter().find(|k| k.aksi == Some(aksi))?;
        Some((px as f32 / SKALA - k.x) / k.w)
    }

    /// Kotak sentuh (x, y, w, h dalam piksel layar) tombol beraksi itu.
    pub fn daerah(&self, aksi: A) -> Option<(i32, i32, i32, i32)> {
        let k = self.kotak.iter().find(|k| k.aksi == Some(aksi))?;
        let px = |v: f32| (v * SKALA).round() as i32;
        Some((px(k.x), px(k.y), px(k.w), px(k.h)))
    }

    /// Semua tombol yang terlihat dengan kotaknya (piksel layar), urut gambar; bagian di luar jendela gulir dibuang.
    pub fn tombol(&self) -> impl Iterator<Item = (A, (i32, i32, i32, i32))> + '_ {
        let px = |v: f32| (v * SKALA).round() as i32;
        self.kotak.iter().filter_map(move |k| {
            let (atas, bawah) = (k.y.max(k.jendela.0), (k.y + k.h).min(k.jendela.1));
            (bawah > atas).then_some((k.aksi?, (px(k.x), px(atas), px(k.w), px(bawah - atas))))
        })
    }

    /// Jendela gulir (atas, bawah) tempat tombol itu berada, piksel layar.
    pub fn jendela(&self, aksi: A) -> Option<(i32, i32)> {
        let k = self.kotak.iter().find(|k| k.aksi == Some(aksi))?;
        let px = |v: f32| if v.is_finite() { (v * SKALA).round() as i32 } else if v > 0.0 { i32::MAX } else { i32::MIN };
        Some((px(k.jendela.0), px(k.jendela.1)))
    }

    /// Titik tengah (piksel layar) tombol dengan aksi itu.
    pub fn tengah(&self, aksi: A) -> Option<(i32, i32)> {
        let k = self.kotak.iter().find(|k| k.aksi == Some(aksi))?;
        Some((((k.x + k.w / 2.0) * SKALA) as i32, ((k.y + k.h / 2.0) * SKALA) as i32))
    }

    /// Tempat kursor di teks milik `aksi`: kotaknya, lalu (indeks huruf, x, tengah baris) dan tinggi baris, px layar.
    #[allow(clippy::type_complexity)]
    pub fn henti(&self, aksi: A, f: &mut Huruf) -> Option<((i32, i32, i32, i32), Vec<(usize, i32, i32)>, i32)> {
        let mulai = self.kotak.iter().position(|k| k.aksi == Some(aksi))?;
        let luar = &self.kotak[mulai];
        let k = self.kotak[mulai..].iter().find(|k| k.teks.is_some())?;
        let isi: Vec<char> = k.teks.as_deref()?.chars().collect();
        let [kiri, naik, kanan, _] = k.bantalan;
        let (x, y, w) = (k.x + kiri, k.y + naik, k.w - kiri - kanan);
        let tinggi = k.bungkus.unwrap_or(k.h);
        let baris = match k.bungkus {
            Some(_) => f.pecah(k.teks.as_deref()?, w + 0.01, k.huruf, k.jarak, k.tabular),
            None => vec![isi.iter().collect()],
        };
        let (mut out, mut i) = (Vec::new(), 0);
        for (n, b) in baris.iter().enumerate() {
            let tengah = ((y + (n as f32 + 0.5) * tinggi) * SKALA) as i32;
            let mut awalan = String::new();
            let mut panjang = b.chars().count();
            while isi.get(i + panjang) == Some(&' ') && (n + 1 == baris.len() || isi.get(i + panjang + 1).is_some()) {
                panjang += 1;
            }
            for j in 0..=panjang {
                let lebar = f.lebar(&awalan, k.huruf, k.jarak, k.tabular).min(w);
                out.push((i + j, ((x + lebar) * SKALA) as i32, tengah));
                awalan.extend(isi.get(i + j));
            }
            i += panjang;
            if isi.get(i) == Some(&'\n') { i += 1; }
        }
        let px = |v: f32| (v * SKALA) as i32;
        Some(((px(luar.x), px(luar.y), px(luar.w), px(luar.h)), out, px(tinggi)))
    }

    pub fn kotak(&self) -> Vec<[f32; 4]> {
        self.kotak.iter().map(|k| [k.x, k.y, k.w, k.h]).collect()
    }

    pub fn gambar(&self, p: &mut dyn UiPainter, f: &mut Huruf, ikon: &mut MiniIconCache, tema: &Tema, keadaan: &Keadaan<A>) {
        let tekan = keadaan.ditekan.and_then(|a| self.kotak.iter().find(|k| k.aksi == Some(a))).map(|k| (k.x, k.y, k.w, k.h));
        let mut xf_cache: Vec<Option<Xf>> = vec![None; self.kotak.len()];
        let mut angkat: Vec<(usize, &Kotak<A>)> = Vec::new();
        let mut active_clip: Option<[i32; 4]> = None;
        for (i, k) in self.kotak.iter().enumerate() {
            let sedang_aktif = k.aksi.is_some() && k.aksi == keadaan.ditekan;
            let xf = hitung_xf(i, &self.kotak, &mut xf_cache, keadaan);
            if sedang_aktif && k.aktif.is_some_and(|a| a.z.is_some_and(|z| z > k.z)) {
                angkat.push((i, k));
                continue;
            }
            gambar_kotak(k, xf, tekan, sedang_aktif, p, f, ikon, tema, keadaan, &mut active_clip);
        }
        angkat.sort_by_key(|(_, k)| k.aktif.and_then(|a| a.z).unwrap_or(k.z));
        for (i, k) in angkat {
            let xf = hitung_xf(i, &self.kotak, &mut xf_cache, keadaan);
            gambar_kotak(k, xf, tekan, true, p, f, ikon, tema, keadaan, &mut active_clip);
        }
        if active_clip.is_some() {
            p.pop_clip();
        }
    }
}
