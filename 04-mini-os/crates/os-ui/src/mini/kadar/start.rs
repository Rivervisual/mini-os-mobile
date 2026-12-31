//! Start dan Edit Start. Wajah tile dari `apps/ubin.rs`, datanya dikumpulkan di `ubin.rs` sebelah.
//! Tampilan biasa digambar lewat `gambar_start` dan disentuh lewat gesture lama (ketuk, tahan,
//! geser ke All apps, turnstile); mode edit memakai sentuhan layar Kadar.
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use mini_ui_kit::components::HitRect;
use mini_view::{Keadaan, Simpul, Warna, SKALA};

use super::{Aksi, Jembatan, BATAS_KETUK};
use crate::apps::layar::{start, StartAksi as A, StartData, StartUbin};
use crate::apps::ubin::{self, Isi, Ubin, S};
use crate::canvas::Backbuffer;
use crate::mini::anim::{blit_pixels, Rect};
#[cfg(any(test, feature = "contoh"))]
use crate::mini::isi_ubin::Kumpulan;
use crate::mini::state::{MiniAction, MiniAppId, TileItem, TileSize};
use crate::mini::system::now_local;
use crate::mini::MiniOs;

/// Tinggi baris terhadap lebar kolom; di layar 360 petaknya 79,5 x 80 seperti mockup.
const RASIO: f32 = 80.0 / 79.5;
const CELAH: f32 = 6.0;
const ATAS: f32 = 110.0;
const TEPI: f32 = 12.0;
/// Ruang di bawah tile: tombol All apps, atau tombol Add tile dan Done.
const BAWAH: f32 = 84.0;
const BAWAH_UBAH: f32 = 110.0;

/// Tumpukan di `prefs.kv`: satu baris tiap tile, nama app dipisah koma, yang pertama = `TileItem::app`.
const TUMPUK: &str = "start.tumpuk";

const KELUAR_MS: f32 = 200.0;
const MASUK_MS: f32 = 260.0;
const JEDA: Duration = Duration::from_millis(2800);
/// `perspective(600px)` dalam px layar.
const JAUH: f32 = 600.0 * SKALA;
/// Lama satu foto tampil dan lama gesernya (detik).
const FOTO_TAMPIL: f32 = 4.0;
const FOTO_GESER: f32 = 0.64;

struct Balik {
    app: MiniAppId,
    mulai: Instant,
    /// 0 = membalik wajah, 1 atau -1 = tumpukan maju atau mundur.
    arah: i32,
    sudah: bool,
}

#[derive(Default)]
struct TileCache {
    epoch: u64,
    tiles: BTreeMap<usize, (u64, mini_gfx::DrawList)>,
    overlay: Option<(u64, mini_gfx::DrawList)>,
}

#[derive(Default)]
struct Ubah {
    pilih: usize,
    /// Tile yang sedang diseret dan geserannya (piksel CSS).
    seret: Option<(usize, f32, f32)>,
    /// Tempat jari sekarang (px layar).
    jari: (i32, i32),
    gulir_awal: Option<i32>,
    /// Tile (nama app pertamanya) yang sedang menampilkan wajah kedua.
    belakang: BTreeSet<&'static str>,
    /// App ke berapa yang tampil di tiap tumpukan.
    tampil: BTreeMap<&'static str, usize>,
    balik: Option<Balik>,
    giliran: usize,
    berikut: Option<Instant>,
}

/// Sikap tile yang sedang bergerak.
#[derive(Clone, Copy)]
struct Pose {
    /// rotateX dan rotateY, derajat.
    putar: (f32, f32),
    skala: f32,
    /// translateY, px CSS.
    turun: f32,
    alfa: f32,
}

impl Pose {
    const DIAM: Pose = Pose { putar: (0.0, 0.0), skala: 1.0, turun: 0.0, alfa: 1.0 };

    /// Empat sudut kotak (px layar) sesudah `perspective(600px)`: (x, y, faktor perspektif).
    fn sudut(self, x: f32, y: f32, w: f32, h: f32) -> [(f32, f32, f32); 4] {
        let ((sa, ca), (sb, cb)) = (self.putar.0.to_radians().sin_cos(), self.putar.1.to_radians().sin_cos());
        let (cx, cy) = (x + w / 2.0, y + h / 2.0 + self.turun * SKALA);
        [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(kx, ky)| {
            let (px, py) = (kx * w / 2.0 * self.skala, ky * h / 2.0 * self.skala);
            let (x1, z1) = (px * cb, -px * sb);
            let (y2, z2) = (py * ca - z1 * sa, py * sa + z1 * ca);
            let f = ((JAUH - z2) / JAUH).max(0.01);
            (cx + x1 / f, cy + y2 / f, f)
        })
    }
}

/// Sikap pada `ms` sejak mulai: keluar 200 ms (ease-in), masuk 260 ms (kurva WP).
fn pose_balik(ms: f32, arah: i32) -> Pose {
    let keluar = ms < KELUAR_MS;
    // seberapa jauh dari diam, 0..1
    let j = if keluar { (ms / KELUAR_MS).clamp(0.0, 1.0).powi(2) } else { 1.0 - mini_view::kurva((ms - KELUAR_MS) / MASUK_MS) };
    let tanda = if keluar { 1.0 } else { -1.0 };
    if arah == 0 {
        Pose { putar: (tanda * 90.0 * j, 0.0), ..Pose::DIAM }
    } else {
        Pose { turun: -tanda * 24.0 * j * arah as f32, alfa: 1.0 - j, ..Pose::DIAM }
    }
}

/// (kolom, baris, lebar, tinggi) tiap tile, ditaruh di celah pertama yang muat.
fn susun_petak(tiles: &[TileItem]) -> Vec<(usize, usize, usize, usize)> {
    let mut isi: Vec<[bool; 4]> = Vec::new();
    tiles
        .iter()
        .map(|t| {
            let (w, h) = t.size.span();
            let (w, h) = (w as usize, h as usize);
            let mut r = 0;
            loop {
                isi.resize(isi.len().max(r + h), [false; 4]);
                if let Some(c) = (0..=4 - w).find(|&c| (r..r + h).all(|y| (c..c + w).all(|x| !isi[y][x]))) {
                    isi[r..r + h].iter_mut().for_each(|b| b[c..c + w].fill(true));
                    break (c, r, w, h);
                }
                r += 1;
            }
        })
        .collect()
}

/// Lebar satu kolom: empat kolom selalu mengisi lebar layar (piksel CSS).
fn kolom(lebar_layar: f32) -> f32 {
    (lebar_layar - 2.0 * TEPI - 3.0 * CELAH) / 4.0
}

/// Kotak [x, y, w, h] dalam piksel CSS; `gulir` menaikkan isinya.
fn kotak(p: (usize, usize, usize, usize), kolom: f32, gulir: f32) -> [f32; 4] {
    let (c, r, w, h) = p;
    [
        TEPI + c as f32 * (kolom + CELAH),
        ATAS - gulir + r as f32 * (kolom * RASIO + CELAH),
        w as f32 * kolom + (w - 1) as f32 * CELAH,
        h as f32 * kolom * RASIO + (h - 1) as f32 * CELAH,
    ]
}

fn tinggi_isi(petak: &[(usize, usize, usize, usize)], kolom: f32, layar: f32, bawah: f32) -> f32 {
    let baris = petak.iter().map(|p| p.1 + p.3).max().unwrap_or(0) as f32;
    (ATAS + baris * (kolom * RASIO + CELAH) + bawah).max(layar)
}

fn px(v: f32) -> i32 {
    (v * SKALA).round() as i32
}

fn dari_nama(nama: &str) -> Option<MiniAppId> {
    MiniAppId::ALL_SORTED.iter().copied().find(|a| a.title() == nama)
}


#[path = "start/aksi.rs"]
mod aksi;
#[cfg(test)]
#[path = "start/uji.rs"]
mod uji;

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.edit_mode && os.active_app.is_none() && !os.in_apps && !os.tasks_open && !os.locked
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        os.hits.clear();
        os.segarkan_ubin();
        let (lebar, layar) = (os.width as f32 / SKALA, os.height as f32 / SKALA);
        let petak = susun_petak(&os.tiles);
        let kol = kolom(lebar);
        let total = tinggi_isi(&petak, kol, layar, BAWAH_UBAH);
        os.start_max_scroll = px(total - layar);
        os.start_scroll = os.start_scroll.min(os.start_max_scroll);
        let gulir = os.start_scroll as f32 / SKALA;
        let akhir = os.tiles.len().saturating_sub(1);
        let u = os.simpanan::<Ubah>();
        u.pilih = u.pilih.min(akhir);
        let (pilih, seret) = (u.pilih, u.seret);
        let base = os.tokens().base_bg;
        bb.fill_rect(0, 0, os.width, os.height, base);
        let k: Vec<_> = petak.iter().map(|&p| kotak(p, kol, gulir)).collect();
        // yang terpilih digambar terakhir supaya di atas tile lain
        for i in (0..k.len()).filter(|&i| i != pilih).chain((pilih < k.len()).then_some(pilih)) {
            let [mut x, mut y, w, h] = k[i];
            if let Some((_, dx, dy)) = seret.filter(|s| s.0 == i) {
                (x, y) = (x + dx, y + dy);
            }
            if y + h < 96.0 || y > layar {
                continue;
            }
            if i == pilih {
                let mut garis: S = Simpul { latar: Some(Warna::Fg), radius: ubin::RADIUS + 2.0, ..Simpul::baru() };
                garis.gaya.margin = mini_view::sisi(y - 2.0, 0.0, 0.0, x - 2.0);
                garis.gaya.size = mini_view::taffy::prelude::Size::from_lengths(w + 4.0, h + 4.0);
                let mut dasar: S = Simpul { latar: Some(Warna::Base), radius: ubin::RADIUS, ..Simpul::baru() };
                dasar.gaya.margin = mini_view::sisi(2.0, 0.0, 0.0, 2.0);
                dasar.gaya.size = mini_view::taffy::prelude::Size::from_lengths(w, h);
                garis.anak.push(dasar);
                os.gambar_pohon(bb, vec![garis]);
            }
            os.gambar_ubin(bb, i, [x, y, w, h]);
        }
        let data = os.data_start(true, gulir, total, &k);
        os.pasang(bb, start(&data), (0.0, 1.0), Aksi::Start);
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        let gulir = os.start_scroll;
        let u = os.simpanan::<Ubah>();
        u.seret = None;
        u.gulir_awal = Some(gulir);
        if let Some(Aksi::Start(A::Tile(i))) = aksi {
            u.pilih = i as usize;
        }
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, dx: i32, dy: i32) -> bool {
        let jauh = dx.abs() > BATAS_KETUK || dy.abs() > BATAS_KETUK;
        let awal = os.press.unwrap_or_default();
        match aksi {
            Some(Aksi::Start(A::Tile(i))) => {
                let u = os.simpanan::<Ubah>();
                if jauh || u.seret.is_some() {
                    u.seret = Some((i as usize, dx as f32 / SKALA, dy as f32 / SKALA));
                    u.jari = (awal.0 + dx, awal.1 + dy);
                }
                true
            }
            Some(_) => false,
            None => {
                let maks = os.start_max_scroll;
                if let Some(awal) = os.simpanan::<Ubah>().gulir_awal {
                    os.start_scroll = (awal - dy).clamp(0, maks);
                }
                true
            }
        }
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        let u = os.simpanan::<Ubah>();
        let Some((i, ..)) = u.seret.take() else { return false };
        let (jx, jy) = (u.jari.0 as f32 / SKALA, u.jari.1 as f32 / SKALA);
        let (kol, gulir) = (kolom(os.width as f32 / SKALA), os.start_scroll as f32 / SKALA);
        let tujuan = susun_petak(&os.tiles).into_iter().map(|p| kotak(p, kol, gulir)).enumerate().find(|&(j, [x, y, w, h])| j != i && jx >= x && jx <= x + w && jy >= y && jy <= y + h);
        let Some((j, [x, y, w, h])) = tujuan.filter(|_| i < os.tiles.len()) else { return true };
        // dilepas tepat di tengah tile seukuran: ditumpuk; selain itu pindah tempat
        let tengah = (jx - x - w / 2.0).abs() < w * 0.2 && (jy - y - h / 2.0).abs() < h * 0.2;
        if tengah && os.tiles[i].size == os.tiles[j].size {
            os.tumpuk_tile(i, j);
        } else {
            let t = os.tiles.remove(i);
            os.tiles.insert(j, t);
            os.simpanan::<Ubah>().pilih = j;
        }
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let pilih = os.simpanan::<Ubah>().pilih.min(os.tiles.len().saturating_sub(1));
        match aksi {
            Aksi::Start(A::Buang) => {
                os.dispatch(MiniAction::TileUnpin(pilih));
                os.simpanan::<Ubah>().pilih = pilih.saturating_sub(1);
            }
            Aksi::Start(A::Ukur) => os.dispatch(MiniAction::TileResize(pilih)),
            Aksi::Start(A::Urai) => os.urai_tile(pilih),
            Aksi::Start(A::Tambah) => {
                os.edit_mode = false;
                os.dispatch(MiniAction::ShowApps(true));
            }
            Aksi::Start(A::Selesai) => os.edit_mode = false,
            _ => {}
        }
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        os.edit_mode = false;
        true
    }
    /// `ubah`, `bawah` (tergulir), atau semua tile di satu ukuran: `kecil`, `lebar`, `besar`, `panjang`.
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.isi_contoh();
        let ukuran = match keadaan {
            "kecil" => Some(TileSize::S1x1),
            "lebar" => Some(TileSize::S2x1),
            "besar" => Some(TileSize::S2x2),
            "panjang" => Some(TileSize::S4x2),
            _ => None,
        };
        if let Some(u) = ukuran {
            os.tiles.iter_mut().for_each(|t| t.size = u);
        }
        // giliran tile hidup tidak boleh berjalan selagi dipotret
        os.simpanan::<Ubah>().berikut = Some(Instant::now() + Duration::from_secs(3600));
        os.edit_mode = keadaan == "ubah";
        if os.edit_mode {
            os.simpanan::<Ubah>().pilih = 0;
        }
        if keadaan == "bawah" {
            os.start_scroll = 860;
        }
    }
}

