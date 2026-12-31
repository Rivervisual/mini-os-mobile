//! Daftar perintah gambar untuk GPU. Saat `Backbuffer::list` di os-ui terisi, fungsi gambar
//! mencatat perintah di sini dan tidak menyentuh piksel.
//!
//! Semua bilangan i32 little-endian (sudut QUAD berupa bit f32):
//!   GRAD    atas, bawah, aksen, geser, cahaya (mengosongkan sasaran)
//!   HOLE    x, y, w, h, alpha                 (bidang app tembus sebanyak alpha)
//!   RRECT   x, y, w, h, radius, rgb, alpha
//!   TEXDEF  id, w, h, w*h byte alpha          (sekali per bentuk)
//!   MASK    x, y, w, h, id, rgb, alpha
//!   RING    x, y, w, h, radius, rgb, alpha
//!   IMGDEF  id, w, h, w*h*4 byte BGRA         (sekali per gambar)
//!   TARGET  id, hash_lo, hash_hi              (mulai lapisan `id`)
//!   END                                       (kembali ke sasaran sebelumnya)
//!   QUAD    jenis(0 lapisan,1 gambar), id, sx, sy, sw, sh,
//!           4 x (x, y, w), radius, alpha, buram
//!   CLIP    x, y, w, h                        (w < 0 atau h < 0 = pop)
//!   BOX     x, y, w, h, r_tl, r_tr, r_br, r_bl, rgb0, rgb1, alpha, border_w, border_rgb, grad_mode
//!   SHADOW  x, y, w, h, r_tl, r_tr, r_br, r_bl, blur, rgb, alpha

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};

static CACHE_EPOCH: AtomicU64 = AtomicU64::new(1);

pub const OP_GRAD: u8 = 1;
pub const OP_RRECT: u8 = 2;
pub const OP_TEXDEF: u8 = 3;
pub const OP_MASK: u8 = 4;
pub const OP_RING: u8 = 5;
pub const OP_IMGDEF: u8 = 6;
pub const OP_TARGET: u8 = 7;
pub const OP_END: u8 = 8;
pub const OP_QUAD: u8 = 9;
pub const OP_HOLE: u8 = 10;
pub const OP_CLIP: u8 = 11;
pub const OP_BOX: u8 = 12;
pub const OP_SHADOW: u8 = 13;

/// Hash 64-bit cepat (FNV-1a/FxHash campuran) tanpa biaya SipHash untuk hot path 60 FPS.
#[inline]
pub fn fast_hash_bytes(op: u8, w: i32, h: i32, data: &[u8]) -> u64 {
    let mut h64 = 0xcbf2_9ce4_8422_2325u64;
    h64 = (h64 ^ u64::from(op)).wrapping_mul(0x517c_c1b7_2722_0a95);
    h64 = (h64 ^ w as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    h64 = (h64 ^ h as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    let mut i = 0;
    while i + 8 <= data.len() {
        let word = u64::from_le_bytes(data[i..i + 8].try_into().unwrap());
        h64 = (h64.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
        i += 8;
    }
    while i < data.len() {
        h64 = (h64.rotate_left(5) ^ u64::from(data[i])).wrapping_mul(0x517c_c1b7_2722_0a95);
        i += 1;
    }
    h64
}

#[inline]
fn fast_hash_u32(w: i32, h: i32, pixels: &[u32]) -> u64 {
    let mut h64 = 0xcbf2_9ce4_8422_2325u64;
    h64 = (h64 ^ w as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    h64 = (h64 ^ h as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    for &p in pixels {
        h64 = (h64.rotate_left(5) ^ u64::from(p)).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    h64
}

/// Tekstur yang sudah dikenal GPU dan yang masih menunggu dikirim.
#[derive(Default)]
struct Textures {
    ids: HashMap<u64, i32>,
    keyed: HashMap<u64, i32>,
    keyed_img: HashMap<u64, i32>,
    next_id: i32,
    pending: Vec<u8>,
    /// Sidik isi tiap slot lapisan yang sudah dipegang (committed) compositor.
    layers: HashMap<i32, u64>,
    /// Sidik isi lapisan yang baru direkam pada frame berjalan (belum diakui GPU).
    staged_layers: HashMap<i32, u64>,
    /// Isi slot gambar layar app, dan slot yang dipakai berikutnya.
    streams: [u64; STREAM_SLOTS],
    next_stream: usize,
}

/// Slot tekstur untuk gambar layar app, di ujung atas id (lihat `MAX_TEX` di compositor).
const STREAM_SLOTS: usize = 8;
const STREAM_TOP: i32 = 4095;

thread_local!(static TEXTURES: RefCell<Textures> = RefCell::default());

fn push_tex(t: &mut Textures, op: u8, id: i32, w: i32, h: i32, data: &[u8]) {
    t.pending.push(op);
    for a in [id, w, h] {
        t.pending.extend_from_slice(&a.to_le_bytes());
    }
    t.pending.extend_from_slice(data);
}

fn push_img(t: &mut Textures, id: i32, w: i32, h: i32, pixels: &[u32]) {
    t.pending.push(OP_IMGDEF);
    for a in [id, w, h] {
        t.pending.extend_from_slice(&a.to_le_bytes());
    }
    t.pending.reserve(pixels.len() * 4);
    for p in pixels {
        t.pending.extend_from_slice(&p.to_le_bytes());
    }
}

fn texture(op: u8, w: i32, h: i32, data: &[u8]) -> i32 {
    let hash = fast_hash_bytes(op, w, h, data);
    TEXTURES.with(|t| {
        let t = &mut *t.borrow_mut();
        let next = t.next_id;
        let id = *t.ids.entry(hash).or_insert_with(|| {
            t.next_id += 1;
            next
        });
        if id == next {
            push_tex(t, op, id, w, h, data);
        }
        id
    })
}

fn texture_keyed(op: u8, key: u64, w: i32, h: i32, data: &[u8]) -> i32 {
    TEXTURES.with(|t| {
        let t = &mut *t.borrow_mut();
        if let Some(&id) = t.keyed.get(&key) {
            return id;
        }
        let id = t.next_id;
        t.next_id += 1;
        t.keyed.insert(key, id);
        push_tex(t, op, id, w, h, data);
        id
    })
}

/// Sama dengan `MAX_LAYER` di compositor/scene.c.
const LAYER_SLOTS: i32 = 128;

/// Sumber sebuah QUAD: seluruh lapisan atau gambar.
#[derive(Clone, Copy)]
pub enum Source {
    Layer(i32),
    Image(i32),
}

pub struct DrawList {
    bytes: Vec<u8>,
    layer_id: i32,
}

impl Default for DrawList {
    fn default() -> Self {
        static NEXT: AtomicI32 = AtomicI32::new(1);
        Self { bytes: Vec::new(), layer_id: NEXT.fetch_add(1, Ordering::Relaxed) }
    }
}

impl DrawList {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn layer_id(&self) -> i32 {
        self.layer_id
    }

    /// Versi cache tekstur saat ini; naik saat `reset_cache()` atau ID dibungkus ulang.
    pub fn cache_epoch() -> u64 {
        CACHE_EPOCH.load(Ordering::Relaxed)
    }

    /// Buang seluruh cache tekstur/lapisan (dipanggil saat compositor restart).
    pub fn reset_cache() {
        CACHE_EPOCH.fetch_add(1, Ordering::Relaxed);
        TEXTURES.with(|t| {
            *t.borrow_mut() = Textures::default();
        });
    }

    /// Frame siap kirim: tekstur baru lebih dulu, lalu perintahnya.
    /// Daftar tekstur yang terlalu panjang dimulai ulang; GPU menimpa id lama.
    pub fn frame(&self) -> Vec<u8> {
        let mut out = TEXTURES.with(|t| {
            let t = &mut *t.borrow_mut();
            let out = std::mem::take(&mut t.pending);
            if t.next_id > 3000 {
                CACHE_EPOCH.fetch_add(1, Ordering::Relaxed);
                t.ids.clear();
                t.keyed.clear();
                t.keyed_img.clear();
                t.next_id = 0;
                t.layers.clear();
                t.staged_layers.clear();
            }
            out
        });
        out.extend_from_slice(&self.bytes);
        out
    }

    /// Tekstur baru yang belum terkirim (untuk deretan frame: semua ikut frame pertama).
    pub fn take_textures() -> Vec<u8> {
        TEXTURES.with(|t| std::mem::take(&mut t.borrow_mut().pending))
    }

    fn put(&mut self, op: u8, args: &[i32]) {
        self.bytes.push(op);
        for a in args {
            self.bytes.extend_from_slice(&a.to_le_bytes());
        }
    }

    /// Frame baru: perintah lama dibuang karena latar menutup seluruh sasaran.
    pub fn grad(&mut self, top: u32, bottom: u32) {
        self.bytes.clear();
        self.put(OP_GRAD, &[top as i32, bottom as i32, 0, 0, 0]);
    }

    /// Gradasi dengan dua cahaya aurora yang ikut bergeser saat swipe.
    pub fn aurora(&mut self, top: u32, bottom: u32, accent: u32, parallax: i32) {
        self.bytes.clear();
        self.put(OP_GRAD, &[top as i32, bottom as i32, accent as i32, parallax, 1]);
    }

    /// Buang semua perintah (isi berikutnya menutup seluruh sasaran).
    pub fn clear(&mut self) {
        self.bytes.clear();
    }

    /// Lubang tembus pandang: bidang app di bawah gambar UI terlihat di sini.
    pub fn hole(&mut self, x: i32, y: i32, w: i32, h: i32, alpha: u8) {
        self.put(OP_HOLE, &[x, y, w, h, i32::from(alpha)]);
    }

    pub fn rrect(&mut self, x: i32, y: i32, w: i32, h: i32, radius: i32, rgb: u32, alpha: u8) {
        if w > 0 && h > 0 && alpha > 0 {
            self.put(OP_RRECT, &[x, y, w, h, radius, rgb as i32, i32::from(alpha)]);
        }
    }

    /// Garis tepi 1 px mengikuti kotak membulat (satu perintah, bukan titik per titik).
    pub fn ring(&mut self, x: i32, y: i32, w: i32, h: i32, radius: i32, rgb: u32, alpha: u8) {
        self.put(OP_RING, &[x, y, w, h, radius, rgb as i32, i32::from(alpha)]);
    }

    pub fn mask(&mut self, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32, alpha: u8) {
        if w <= 0 || h <= 0 || alpha == 0 || mask.len() < (w * h) as usize {
            return;
        }
        let id = texture(OP_TEXDEF, w, h, &mask[..(w * h) as usize]);
        self.put(OP_MASK, &[x, y, w, h, id, rgb as i32, i32::from(alpha)]);
    }

    /// Varian `mask` dengan kunci stabil O(1) tanpa hash ulang byte `mask` tiap frame.
    pub fn mask_keyed(&mut self, key: u64, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32, alpha: u8) {
        if w <= 0 || h <= 0 || alpha == 0 || mask.len() < (w * h) as usize {
            return;
        }
        let id = texture_keyed(OP_TEXDEF, key, w, h, &mask[..(w * h) as usize]);
        self.put(OP_MASK, &[x, y, w, h, id, rgb as i32, i32::from(alpha)]);
    }

    /// Daftarkan gambar `0xAARRGGBB` (hash dulu tanpa alokasi Vec bila sudah ada di cache).
    pub fn image(pixels: &[u32], w: i32, h: i32) -> Source {
        let len = (w * h) as usize;
        let pixels = &pixels[..len];
        let hash = fast_hash_u32(w, h, pixels);
        TEXTURES.with(|t| {
            let t = &mut *t.borrow_mut();
            let next = t.next_id;
            let id = *t.ids.entry(hash).or_insert_with(|| {
                t.next_id += 1;
                next
            });
            if id == next {
                push_img(t, id, w, h, pixels);
            }
            Source::Image(id)
        })
    }

    /// Varian `image` dengan kunci stabil O(1) tanpa hashing ulang piksel tiap frame.
    pub fn image_keyed(key: u64, pixels: &[u32], w: i32, h: i32) -> Source {
        let pixels = &pixels[..(w * h) as usize];
        TEXTURES.with(|t| {
            let t = &mut *t.borrow_mut();
            if let Some(&id) = t.keyed_img.get(&key) {
                return Source::Image(id);
            }
            let id = t.next_id;
            t.next_id += 1;
            t.keyed_img.insert(key, id);
            push_img(t, id, w, h, pixels);
            Source::Image(id)
        })
    }

    /// Gambar layar app: besar dan sering berganti, jadi memakai beberapa slot tetap
    /// supaya tidak menumpuk tekstur. Isi yang masih ada di slot tidak dikirim lagi.
    /// Isi baru mendapat id lain, sehingga lapisan yang memuatnya ikut digambar ulang.
    pub fn stream_image(pixels: &[u32], w: i32, h: i32) -> Source {
        let pixels = &pixels[..(w * h) as usize];
        let hash = fast_hash_u32(w, h, pixels);
        TEXTURES.with(|t| {
            let t = &mut *t.borrow_mut();
            if let Some(slot) = t.streams.iter().position(|&s| s == hash) {
                return Source::Image(STREAM_TOP - slot as i32);
            }
            let slot = t.next_stream;
            t.next_stream = (slot + 1) % STREAM_SLOTS;
            t.streams[slot] = hash;
            let id = STREAM_TOP - slot as i32;
            push_img(t, id, w, h, pixels);
            Source::Image(id)
        })
    }

    /// Tandai semua lapisan staged sebagai sudah diterima GPU (`REPLY_SHOWN`).
    pub fn commit_layers() {
        TEXTURES.with(|t| {
            let t = &mut *t.borrow_mut();
            let staged = std::mem::take(&mut t.staged_layers);
            for (slot, hash) in staged {
                t.layers.insert(slot, hash);
            }
        });
    }

    /// Buang lapisan staged (mis. saat `render_ahead()` abort atau IPC ditolak/gagal).
    pub fn rollback_layers() {
        TEXTURES.with(|t| {
            t.borrow_mut().staged_layers.clear();
        });
    }

    /// Clip scissor GPU; dipasangkan dengan `clip_pop()`.
    pub fn clip_push(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.put(OP_CLIP, &[x, y, w.max(0), h.max(0)]);
    }

    pub fn clip_pop(&mut self) {
        self.put(OP_CLIP, &[0, 0, -1, -1]);
    }

    /// Kotak SDF GPU 1 draw call: radius per-corner `[tl, tr, br, bl]`,
    /// solid (`grad_mode=0`) / linear horizontal (`1`) / linear vertikal (`2`),
    /// dan border tebal (`border_w > 0`).
    #[allow(clippy::too_many_arguments)]
    pub fn box_sdf(
        &mut self,
        rect: [i32; 4],
        radii: [i32; 4],
        rgb0: u32,
        rgb1: u32,
        alpha: u8,
        border_w: i32,
        border_rgb: u32,
        grad_mode: i32,
    ) {
        if rect[2] <= 0 || rect[3] <= 0 || (alpha == 0 && border_w <= 0) {
            return;
        }
        self.put(
            OP_BOX,
            &[
                rect[0],
                rect[1],
                rect[2],
                rect[3],
                radii[0].max(0),
                radii[1].max(0),
                radii[2].max(0),
                radii[3].max(0),
                rgb0 as i32,
                rgb1 as i32,
                i32::from(alpha),
                border_w.max(0),
                border_rgb as i32,
                grad_mode,
            ],
        );
    }

    /// Drop-shadow analitik di shader GPU (1 draw call).
    pub fn shadow_sdf(&mut self, rect: [i32; 4], radii: [i32; 4], blur: i32, rgb: u32, alpha: u8) {
        if rect[2] <= 0 || rect[3] <= 0 || alpha == 0 {
            return;
        }
        self.put(
            OP_SHADOW,
            &[
                rect[0],
                rect[1],
                rect[2],
                rect[3],
                radii[0].max(0),
                radii[1].max(0),
                radii[2].max(0),
                radii[3].max(0),
                blur.max(1),
                rgb as i32,
                i32::from(alpha),
            ],
        );
    }

    /// Lapisan `src` untuk dipakai `quad`. Isinya hanya dikirim bila berubah; compositor
    /// menyimpannya, jadi gulir dan geser cukup mengirim posisi.
    pub fn layer(&mut self, src: &DrawList) -> Source {
        let hash = fast_hash_bytes(OP_TARGET, src.layer_id, 0, &src.bytes);
        self.layer_hashed(src, hash)
    }

    /// Seperti `layer()`, tetapi memakai sidik `hash` yang sudah dihitung pemanggil (0 ms hash ulang).
    pub fn layer_hashed(&mut self, src: &DrawList, hash: u64) -> Source {
        let kept = TEXTURES.with(|t| {
            let t = &mut *t.borrow_mut();
            let slot = src.layer_id % LAYER_SLOTS;
            let known = t.staged_layers.get(&slot).or_else(|| t.layers.get(&slot)).copied();
            if known == Some(hash) {
                true
            } else {
                t.staged_layers.insert(slot, hash);
                false
            }
        });
        if !kept {
            self.put(OP_TARGET, &[src.layer_id, hash as i32, (hash >> 32) as i32]);
            self.bytes.extend_from_slice(&src.bytes);
            self.bytes.push(OP_END);
        }
        Source::Layer(src.layer_id)
    }


    /// Salin seluruh perintah dari `src` (tanpa OP_TARGET/OP_END) sambil menggeser
    /// posisi `(x, y)` sebesar `(dx, dy)`. Dipakai cache tile Start agar scroll 0 ms.
    pub fn append_translated(&mut self, src: &DrawList, dx: i32, dy: i32) {
        let b = &src.bytes;
        let mut i = 0;
        while i < b.len() {
            let op = b[i];
            let nargs: usize = match op {
                OP_GRAD => 5,
                OP_RRECT | OP_MASK | OP_RING => 7,
                OP_TEXDEF | OP_IMGDEF => 3,
                OP_TARGET => 3,
                OP_END => 0,
                OP_QUAD => 21,
                OP_HOLE => 5,
                OP_CLIP => 4,
                OP_BOX => 14,
                OP_SHADOW => 11,
                _ => break,
            };
            let end = i + 1 + nargs * 4;
            if end > b.len() {
                break;
            }
            if op == OP_TEXDEF || op == OP_IMGDEF {
                let w = i32::from_le_bytes(b[i + 5..i + 9].try_into().unwrap()) as usize;
                let h = i32::from_le_bytes(b[i + 9..i + 13].try_into().unwrap()) as usize;
                let bytes = w * h * if op == OP_IMGDEF { 4 } else { 1 };
                let full_end = (end + bytes).min(b.len());
                self.bytes.extend_from_slice(&b[i..full_end]);
                i = full_end;
                continue;
            }
            let start_out = self.bytes.len();
            self.bytes.extend_from_slice(&b[i..end]);
            match op {
                OP_RRECT | OP_MASK | OP_RING | OP_HOLE | OP_BOX | OP_SHADOW => {
                    let x = i32::from_le_bytes(b[i + 1..i + 5].try_into().unwrap()) + dx;
                    let y = i32::from_le_bytes(b[i + 5..i + 9].try_into().unwrap()) + dy;
                    self.bytes[start_out + 1..start_out + 5].copy_from_slice(&x.to_le_bytes());
                    self.bytes[start_out + 5..start_out + 9].copy_from_slice(&y.to_le_bytes());
                }
                OP_CLIP => {
                    let w = i32::from_le_bytes(b[i + 9..i + 13].try_into().unwrap());
                    let h = i32::from_le_bytes(b[i + 13..i + 17].try_into().unwrap());
                    if w >= 0 && h >= 0 {
                        let x = i32::from_le_bytes(b[i + 1..i + 5].try_into().unwrap()) + dx;
                        let y = i32::from_le_bytes(b[i + 5..i + 9].try_into().unwrap()) + dy;
                        self.bytes[start_out + 1..start_out + 5].copy_from_slice(&x.to_le_bytes());
                        self.bytes[start_out + 5..start_out + 9].copy_from_slice(&y.to_le_bytes());
                    }
                }
                OP_QUAD => {
                    // 4 sudut (x, y, w) dimulai di argumen indeks 6 (offset byte 1 + 24 = 25).
                    let (dxf, dyf) = (dx as f32, dy as f32);
                    for c in 0..4 {
                        let off = i + 1 + (6 + c * 3) * 4;
                        let out_off = start_out + 1 + (6 + c * 3) * 4;
                        let x = f32::from_bits(u32::from_le_bytes(b[off..off + 4].try_into().unwrap())) + dxf;
                        let y = f32::from_bits(u32::from_le_bytes(b[off + 4..off + 8].try_into().unwrap())) + dyf;
                        self.bytes[out_off..out_off + 4].copy_from_slice(&x.to_bits().to_le_bytes());
                        self.bytes[out_off + 4..out_off + 8].copy_from_slice(&y.to_bits().to_le_bytes());
                    }
                }
                _ => {}
            }
            i = end;
        }
    }

    /// Bagian `part` (x, y, w, h) dari sumber ke empat sudut layar `(x, y, w)`:
    /// kiri atas, kanan atas, kiri bawah, kanan bawah. `w` = faktor perspektif.
    /// `opaque` mengabaikan alpha gambar.
    pub fn quad(&mut self, src: Source, part: (i32, i32, i32, i32), corners: [(f32, f32, f32); 4], radius: i32, alpha: u8, opaque: bool) {
        let (kind, id) = match src {
            Source::Layer(id) => (0, id),
            Source::Image(id) => (1, id),
        };
        let mut a = vec![kind, id, part.0, part.1, part.2, part.3];
        for (x, y, w) in corners {
            a.extend([x.to_bits() as i32, y.to_bits() as i32, w.to_bits() as i32]);
        }
        a.extend([radius, i32::from(alpha), i32::from(opaque)]);
        self.put(OP_QUAD, &a);
    }
}

/// Sudut persegi tanpa perspektif.
pub fn flat(x: f32, y: f32, w: f32, h: f32) -> [(f32, f32, f32); 4] {
    [(x, y, 1.0), (x + w, y, 1.0), (x, y + h, 1.0), (x + w, y + h, 1.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_app_image_is_uploaded_once() {
        let id = |s| match s {
            Source::Image(id) | Source::Layer(id) => id,
        };
        DrawList::take_textures();
        let first = id(DrawList::stream_image(&[1, 2, 3, 4], 2, 2));
        assert!(!DrawList::take_textures().is_empty());
        assert_eq!(id(DrawList::stream_image(&[1, 2, 3, 4], 2, 2)), first);
        assert!(DrawList::take_textures().is_empty());
        assert_ne!(id(DrawList::stream_image(&[5, 2, 3, 4], 2, 2)), first);
        assert!(!DrawList::take_textures().is_empty());
    }

    #[test]
    fn unchanged_layer_is_sent_once() {
        let mut inner = DrawList::default();
        inner.rrect(0, 0, 4, 4, 0, 0xFF, 255);
        let mut out = DrawList::default();
        out.layer(&inner);
        let first = out.as_bytes().len();
        assert!(first > 0);
        out.layer(&inner);
        assert_eq!(out.as_bytes().len(), first);
        inner.rrect(0, 0, 4, 4, 0, 0xFE, 255);
        out.layer(&inner);
        assert!(out.as_bytes().len() > first);
    }

    #[test]
    fn staged_layer_rollback_resends_on_next_frame() {
        DrawList::reset_cache();
        let mut inner = DrawList::default();
        inner.rrect(0, 0, 8, 8, 0, 0xAA, 255);

        let mut frame1 = DrawList::default();
        frame1.layer(&inner);
        let len1 = frame1.as_bytes().len();
        assert!(len1 > 0);

        // Simulasikan render_ahead() abort: staged dibuang, GPU belum terima.
        DrawList::rollback_layers();
        let mut frame2 = DrawList::default();
        frame2.layer(&inner);
        assert_eq!(frame2.as_bytes().len(), len1, "harus kirim ulang OP_TARGET setelah rollback");

        // Setelah REPLY_SHOWN, commit membuat frame berikutnya tidak kirim ulang.
        DrawList::commit_layers();
        let mut frame3 = DrawList::default();
        frame3.layer(&inner);
        assert_eq!(frame3.as_bytes().len(), 0, "tidak boleh kirim ulang setelah commit");
    }

    #[test]
    fn keyed_image_and_translate() {
        DrawList::reset_cache();
        let a = DrawList::image_keyed(42, &[1, 2, 3, 4], 2, 2);
        let uploaded = DrawList::take_textures();
        assert!(!uploaded.is_empty());
        let b = DrawList::image_keyed(42, &[1, 2, 3, 4], 2, 2);
        assert!(DrawList::take_textures().is_empty());
        match (a, b) {
            (Source::Image(id1), Source::Image(id2)) => assert_eq!(id1, id2),
            _ => panic!("expected image"),
        }

        let mut tile = DrawList::default();
        tile.rrect(10, 20, 50, 60, 8, 0x112233, 255);
        let mut frame = DrawList::default();
        frame.append_translated(&tile, 5, 100);
        let bytes = frame.as_bytes();
        assert_eq!(bytes[0], OP_RRECT);
        assert_eq!(i32::from_le_bytes(bytes[1..5].try_into().unwrap()), 15);
        assert_eq!(i32::from_le_bytes(bytes[5..9].try_into().unwrap()), 120);
    }
}
