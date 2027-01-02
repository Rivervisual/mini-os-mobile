//! Jembatan OS <-> layar Kadar: menggambar `ui/*.html` dan meneruskan sentuhan ke logikanya.
//! Satu layar = `ui/<nama>.html` + `mini/kadar/<nama>.rs` yang berisi `pub(super) struct L`
//! dengan `impl Jembatan`. build.rs menemukan keduanya sendiri.
use std::any::{Any, TypeId};

use mini_view::{Keadaan, Simpul, Susunan, Tema, SKALA};

use mini_ui_kit::components::HitRect;

use super::state::{MiniAction, MiniAppId, SettingsPage};
use super::MiniOs;
use crate::canvas::Backbuffer;

include!(concat!(env!("OUT_DIR"), "/jembatan.rs"));

/// Geser sejauh ini (px layar) membatalkan ketukan pada tombol.
pub(super) const BATAS_KETUK: i32 = 24;
/// Tinggi layar mockup (piksel CSS): bidang yang ditarik mengikuti jari di layar setinggi apa pun.
pub(super) const TINGGI_DESAIN: f32 = 640.0;
/// Tepi kiri/kanan dibiarkan untuk gesture kembali.
const TEPI: i32 = 32;

/// Yang dilakukan sebuah layar. Hanya `aktif` dan `gambar` yang wajib.
pub(super) trait Jembatan: Sync {
    /// Layar ini yang sedang tampil? Syarat antar layar tidak boleh tumpang tindih.
    fn aktif(&self, os: &MiniOs) -> bool;
    /// Lapisan: layar dengan angka terbesar menang (0 = layar biasa, 1 = PIN, 2 = layar penuh di tumpukan, 3 = menu daya).
    fn lapisan(&self) -> u8 {
        0
    }
    /// Susun dan gambar, lewat `os.pasang`.
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer);
    /// Perlu digambar terus (animasi, jam berjalan).
    fn bergerak(&self, _os: &MiniOs) -> bool {
        false
    }
    /// Jari turun; `aksi` = tombol di bawahnya.
    fn turun(&self, _os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32) {}
    /// Jari bergerak sejauh (dx, dy) px layar. `true` = gerakan ini milik layar.
    fn geser(&self, _os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32, _dx: i32, _dy: i32) -> bool {
        false
    }
    /// Jari diangkat. `true` = sudah terpakai, jangan dianggap ketukan.
    fn lepas(&self, _os: &mut MiniOs) -> bool {
        false
    }
    fn ketuk(&self, _os: &mut MiniOs, _aksi: Aksi) {}
    /// Dipanggil tiap tick; `true` bila ada yang berubah (tahan lama).
    fn tahan(&self, _os: &mut MiniOs) -> bool {
        false
    }
    /// Gesture kembali; `true` bila layar ini menanganinya.
    fn kembali(&self, _os: &mut MiniOs) -> bool {
        false
    }
    /// `kembali` akan ditangani layar ini (masih di halaman dalam), jadi app belum akan tertutup.
    fn di_dalam(&self, _os: &MiniOs) -> bool {
        false
    }
    /// Pulang ke Start: tutup keadaan sementara. Dipanggil untuk semua layar.
    fn tutup(&self, _os: &mut MiniOs) {}
    /// Siapkan keadaan yang sama dengan mockup (`tools/kadar/<nama>.py`) untuk dipotret.
    #[cfg(test)]
    fn potret(&self, _os: &mut MiniOs, _keadaan: &str) {}
}

#[derive(Clone, Copy)]
pub(super) struct Layar {
    nama: &'static str,
    j: &'static dyn Jembatan,
}

/// Untuk potret uji.
#[cfg(test)]
pub(super) fn daftar() -> impl Iterator<Item = (&'static str, &'static dyn Jembatan)> {
    DAFTAR.iter().copied()
}

/// Jam mulai layar aktif untuk animasi CSS `@keyframes`.
struct WaktuLayar {
    mulai: std::time::Instant,
}

impl Default for WaktuLayar {
    fn default() -> Self {
        WaktuLayar { mulai: std::time::Instant::now() }
    }
}

#[derive(Default)]
struct GestureCache {
    key: u64,
    susunan: Option<Susunan<Aksi>>,
}

/// Transisi masuk/keluar `kadar_tumpuk` sesuai `MO` di `kadar.src.html` (WP curve),
/// serta posisi `tarik_jari` 1:1 saat jari sedang menarik turun panel/search.
#[derive(Default)]
struct GerakTumpuk {
    aktif: Option<(&'static str, std::time::Instant, f32, bool)>,
    tarik_jari: Option<(&'static str, i32)>,
}

fn durasi_tumpuk(nama: &str, masuk: bool) -> Option<f32> {
    match (nama, masuk) {
        ("panel", true) => Some(320.0),
        ("panel", false) => Some(240.0),
        ("search", true) => Some(300.0),
        ("search", false) => Some(200.0),
        _ => None,
    }
}

impl MiniOs {
    /// Layar app di bawah semua lapisan penuh.
    pub(super) fn layar_app(&self) -> Option<Layar> {
        DAFTAR.iter().filter(|(n, j)| *n != "pin" && (j.lapisan() < 2 || *n == "formulir") && j.aktif(self)).max_by_key(|(_, j)| j.lapisan()).map(|&(nama, j)| Layar { nama, j })
    }

    pub(super) fn layar_kadar(&self) -> Option<Layar> {
        DAFTAR.iter().filter(|(_, j)| j.aktif(self)).max_by_key(|(_, j)| j.lapisan()).map(|&(nama, j)| Layar { nama, j })
    }

    /// Keadaan sementara milik satu layar, tanpa menambah field di `MiniOs`.
    #[allow(dead_code)]
    pub(super) fn simpanan<T: Default + Send + 'static>(&mut self) -> &mut T {
        self.kadar_simpanan
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(T::default()) as Box<dyn Any + Send>)
            .downcast_mut()
            .expect("tipe simpanan")
    }

    /// Gambar satu layar bernama, untuk layar cangkang yang punya tempat sendiri di `scene.rs`.
    pub(super) fn gambar_layar(&mut self, nama: &str, bb: &mut Backbuffer) {
        if let Some(&(nama, j)) = DAFTAR.iter().find(|(n, _)| *n == nama) {
            self.render_kadar(bb, Layar { nama, j });
        }
    }

    /// Gambar satu layar melayang tanpa mengganti layar yang aktif.
    pub(super) fn gambar_lepas(&mut self, nama: &str, bb: &mut Backbuffer) {
        if let Some(&(_, j)) = DAFTAR.iter().find(|(n, _)| *n == nama) {
            j.gambar(self, bb);
        }
    }

    /// Layar cangkang di atas lock screen (PIN, menu daya) tetap menerima sentuhan selagi terkunci.
    pub(super) fn kadar_di_atas_kunci(&self) -> bool {
        self.layar_kadar().is_some_and(|l| l.j.lapisan() > 0)
    }

    pub(super) fn kadar_simpanan_baca<T: 'static>(&self) -> Option<&T> {
        self.kadar_simpanan.get(&TypeId::of::<T>()).and_then(|b| b.downcast_ref())
    }

    pub(super) fn tarik_tumpuk(&mut self, nama: &'static str, dy: i32) {
        if cfg!(test) {
            return;
        }
        let g = self.simpanan::<GerakTumpuk>();
        g.tarik_jari = Some((nama, dy.max(0)));
        self.dirty = true;
    }

    pub(super) fn lepas_tarik_tumpuk(&mut self) -> Option<(&'static str, i32)> {
        self.simpanan::<GerakTumpuk>().tarik_jari.take()
    }

    pub(super) fn tumpuk_bergerak(&self) -> bool {
        if cfg!(test) {
            return false;
        }
        self.kadar_simpanan_baca::<GerakTumpuk>().is_some_and(|g| {
            g.tarik_jari.is_some()
                || g.aktif.is_some_and(|(_, mulai, dur, _)| mulai.elapsed().as_secs_f32() * 1000.0 < dur)
        })
    }

    pub(super) fn kadar_bergerak(&self) -> bool {
        self.tumpuk_bergerak()
            || self.kadar_animasi
            || self.layar_kadar().is_some_and(|l| l.j.bergerak(self))
    }

    pub(super) fn tema(&self) -> Tema {
        let t = self.tokens();
        Tema { base: t.base_bg, card: t.card_solid, fg: t.fg, sec: t.fg_sec, ter: t.fg_ter, acc: t.accent, on: t.on_accent }
    }

    /// Tombol prototype yang backend-nya belum ada. Daftar sisanya: `grep 'belum(\|Belum('`.
    pub(super) fn belum(&mut self, nama: &str) {
        self.show_toast(format!("{nama} is not available yet"));
    }

    pub(super) fn pasang<A: Copy + PartialEq>(&mut self, bb: &mut Backbuffer, mut pohon: Simpul<A>, geser: (f32, f32), bungkus: fn(A) -> Aksi) {
        if let Some(nama) = self.layar_kadar().map(|l| l.nama) {
            if let Some(sheet) = hot_sheet_cached(nama) {
                mini_view::hot::terapkan_css(&mut pohon, &sheet);
            }
        }
        let tema = self.tema();
        let (w, h) = (self.width as f32 / SKALA, self.height as f32 / SKALA);
        let susunan: Susunan<Aksi> = mini_view::susun_gulir(pohon, w, h, self.kadar_gulir, &mut self.kadar_huruf).peta(bungkus);
        self.kadar_gulir = self.kadar_gulir.min(susunan.gulir_maks());
        let waktu = if cfg!(test) {
            0.0
        } else {
            self.kadar_simpanan_baca::<WaktuLayar>().map_or(0.0, |w| w.mulai.elapsed().as_secs_f32())
        };
        let keadaan = Keadaan { ditekan: self.kadar_tekan, geser, waktu };
        susunan.gambar(bb, &mut self.kadar_huruf, &mut self.icons, &tema, &keadaan);
        self.kadar_animasi |= susunan.ada_animasi();
        self.kadar = Some(susunan);
    }

    /// Layar cangkang yang digulir dan disentuh lewat gesture lama (geser antar pane, tahan, lontaran):
    /// digambar pada geseran `gulir`, lalu tombol yang terlihat didaftarkan ke `hits`.
    /// Hasil: batas gulir. Keduanya px layar.
    pub(super) fn pasang_gesture<A: Copy + PartialEq>(
        &mut self, bb: &mut Backbuffer, pohon: Simpul<A>, gulir: i32, bungkus: fn(A) -> Aksi, tujuan: impl Fn(&Self, Aksi) -> MiniAction,
    ) -> i32 {
        let semula = std::mem::replace(&mut self.kadar_gulir, gulir as f32 / SKALA);
        self.kadar_tekan = None;
        self.pasang(bb, pohon, (0.0, 1.0), bungkus);
        self.kadar_gulir = semula;
        let Some(susunan) = &self.kadar else { return 0 };
        let tombol: Vec<_> = susunan.tombol().map(|(a, k)| HitRect::new(k.0, k.1, k.2, k.3, tujuan(self, a))).collect();
        let maks = (susunan.gulir_maks() * SKALA) as i32;
        self.hits.extend(tombol);
        maks
    }

    /// Seperti `pasang_gesture`, tetapi menyimpan `Susunan<Aksi>` saat hanya posisi `gulir` berubah
    /// (menghindari `TaffyTree::new()` & shaping ulang tiap frame scroll).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn pasang_gesture_cached<A: Copy + PartialEq>(
        &mut self, bb: &mut Backbuffer, cache_key: u64, pohon: impl FnOnce() -> Simpul<A>, gulir: i32, bungkus: fn(A) -> Aksi, tujuan: impl Fn(&Self, Aksi) -> MiniAction,
    ) -> i32 {
        let hit = self.kadar_simpanan_baca::<GestureCache>().is_some_and(|c| c.key == cache_key && c.susunan.is_some());
        if !hit {
            let (w, h) = (self.width as f32 / SKALA, self.height as f32 / SKALA);
            let s: Susunan<Aksi> = mini_view::susun_gulir(pohon(), w, h, gulir as f32 / SKALA, &mut self.kadar_huruf).peta(bungkus);
            let c = self.simpanan::<GestureCache>();
            c.key = cache_key;
            c.susunan = Some(s);
        }
        let mut susunan = self.simpanan::<GestureCache>().susunan.take().unwrap();
        susunan.set_gulir(gulir as f32 / SKALA);
        let tema = self.tema();
        let keadaan = Keadaan { ditekan: None, geser: (0.0, 1.0), waktu: 0.0 };
        susunan.gambar(bb, &mut self.kadar_huruf, &mut self.icons, &tema, &keadaan);
        let tombol: Vec<_> = susunan.tombol().map(|(a, k)| HitRect::new(k.0, k.1, k.2, k.3, tujuan(self, a))).collect();
        let maks = (susunan.gulir_maks() * SKALA) as i32;
        self.hits.extend(tombol);
        // Simpan kembali ke `kadar` (untuk daerah/jendela) & kembalikan lewat `kembalikan_gesture_cached`.
        self.kadar = Some(susunan);
        maks
    }

    /// Kembalikan `Susunan` milik `pasang_gesture_cached` sesudah caller selesai membaca `daerah`/`jendela`.
    pub(super) fn kembalikan_gesture_cached(&mut self, cache_key: u64) {
        if self.kadar_simpanan_baca::<GestureCache>().is_some_and(|c| c.key == cache_key) {
            if let Some(s) = self.kadar.take() {
                self.simpanan::<GestureCache>().susunan = Some(s);
            }
        }
    }

    /// Ketukan yang datang lewat `hits`, untuk layar bernama.
    pub(super) fn ketuk_layar(&mut self, nama: &str, aksi: Aksi) {
        if let Some(&(_, j)) = DAFTAR.iter().find(|(n, _)| *n == nama) {
            j.ketuk(self, aksi);
        }
    }

    /// (posisi, batas) gulir layar Kadar yang sedang tampil, px layar.
    pub(super) fn gulir_kadar(&self) -> Option<(i32, i32)> {
        self.layar_kadar()?;
        let maks = self.kadar.as_ref()?.gulir_maks();
        (maks > 0.0).then_some(((self.kadar_gulir * SKALA) as i32, (maks * SKALA) as i32))
    }

    pub(super) fn render_kadar(&mut self, bb: &mut Backbuffer, layar: Layar) {
        if self.kadar_layar != layar.nama {
            self.kadar_layar = layar.nama;
            self.kadar_gulir = 0.0;
            self.simpanan::<WaktuLayar>().mulai = std::time::Instant::now();
        }
        layar.j.gambar(self, bb);
    }

    /// `true` bila sentuhan ini milik layar Kadar.
    pub(super) fn kadar_turun(&mut self, x: i32, y: i32) -> bool {
        let bilah = y >= self.height - self.gestures.bar_zone || y < super::STATUS_H;
        let Some(layar) = self.layar_kadar() else { return false };
        // layar di atas segalanya (PIN, menu daya) tidak terhalang lembar atau dialog lama
        let bebas = layar.j.lapisan() > 2
            || layar.j.lapisan() > 0 && self.modal.is_none()
            || (!self.tasks_open && !self.jump_open && self.modal.is_none() && !self.tertutup());
        if !bebas || bilah || x < TEPI || x >= self.width - TEPI {
            return false;
        }
        let Some(susunan) = &self.kadar else { return false };
        self.kadar_tekan = susunan.kena(x, y);
        self.kadar_gulir_awal = None;
        layar.j.turun(self, self.kadar_tekan, x);
        true
    }

    pub(super) fn kadar_geser(&mut self, x: i32, y: i32) {
        let Some((x0, y0)) = self.press else { return };
        let (dx, dy) = (x - x0, y - y0);
        if let Some(lalu) = self.kadar_gulir_awal {
            let kini = std::time::Instant::now();
            let dt = kini.duration_since(self.last_move).as_secs_f32().max(0.008);
            self.last_move = kini;
            self.kadar_gulir_awal = Some(y);
            if let Some((mut nilai, maks)) = self.gulir_kadar() {
                self.scroller.drag(&mut nilai, maks, lalu - y, dt);
                self.kadar_gulir = nilai as f32 / SKALA;
            }
            return;
        }
        if let Some(layar) = self.layar_kadar() {
            if layar.j.geser(self, self.kadar_tekan, x, dx, dy) {
                return;
            }
        }
        // tarik turun di puncak daftar: muat ulang
        if self.can_pull() && self.kadar_gulir <= 0.0 && (self.content.pull > 0 || dy > BATAS_KETUK && dy > dx.abs()) {
            self.content.pull = dy.max(1);
            self.kadar_tekan = None;
            return;
        }
        // geser tegak yang tidak diambil layar menggulir isinya
        if self.gulir_kadar().is_some() && dy.abs() > BATAS_KETUK && dy.abs() > dx.abs() {
            self.kadar_gulir_awal = Some(y);
            self.kadar_tekan = None;
        } else if dx.abs() > BATAS_KETUK || dy.abs() > BATAS_KETUK {
            self.kadar_tekan = None;
        }
    }

    pub(super) fn kadar_lepas(&mut self, x: i32, y: i32) {
        if self.kadar_gulir_awal.take().is_some() {
            self.scroller.release(self.last_move.elapsed() <= std::time::Duration::from_millis(90));
        }
        if std::mem::take(&mut self.content.pull) >= super::content::PULL_PX {
            self.refresh_content();
            return;
        }
        let terpakai = self.layar_kadar().is_some_and(|l| l.j.lepas(self));
        let Some(aksi) = self.kadar_tekan.take() else { return };
        if terpakai || self.kadar.as_ref().and_then(|s| s.kena(x, y)) != Some(aksi) {
            return;
        }
        self.ketuk_di = Some((x, y));
        if let Some(layar) = self.layar_kadar() {
            layar.j.ketuk(self, aksi);
        }
    }

    /// Tombol yang ditahan 520 ms tanpa bergeser; sekali saja per sentuhan dan bukan lagi ketukan.
    pub(super) fn ditahan(&mut self, boleh: fn(Aksi) -> bool) -> Option<Aksi> {
        let lama = self.press.is_some() && self.pressed_at.elapsed().as_millis() >= 520;
        self.kadar_tekan.take_if(|a| lama && boleh(*a))
    }

    /// Kolom teks `aksi` sedang diketik: catat tempat hurufnya, gambar pilihan dan kursornya, dan jaga kursor tetap terlihat.
    pub(super) fn kursor_teks(&mut self, bb: &mut Backbuffer, aksi: Aksi, field: super::state::Field) {
        if self.kb_field != Some(field) {
            return;
        }
        let kosong = self.field_text(field).is_empty();
        let Some((kotak, mut henti, tinggi)) = self.kadar.as_ref().and_then(|s| s.henti(aksi, &mut self.kadar_huruf)) else { return };
        if kosong {
            henti.truncate(1);
        }
        let warna = self.tokens().accent;
        if let Some((a, b)) = self.caret.selection() {
            for p in henti.windows(2).filter(|p| p[0].0 >= a && p[1].0 <= b && p[0].2 == p[1].2) {
                bb.fill_rect_alpha(p[0].1, p[0].2 - tinggi / 2, p[1].1 - p[0].1, tinggi, warna, 90);
            }
        }
        if let Some(&(_, x, y)) = henti.iter().find(|h| h.0 == self.caret.pos) {
            let (atas, bawah) = (kotak.1 + tinggi / 2, kotak.1 + kotak.3 - tinggi / 2);
            if y > bawah || y < atas {
                self.kadar_gulir = (self.kadar_gulir + (if y > bawah { y - bawah } else { y - atas }) as f32 / SKALA).max(0.0);
                self.dirty = true;
            } else {
                let t = (tinggi as f32 * 0.77) as i32;
                bb.fill_rect(x - 2, y - t / 2, 4, t, warna);
            }
        }
        self.text_area = Some((field, kotak));
        self.text_stops = henti;
    }

    /// Mulai mengetik di huruf yang diketuk.
    pub(super) fn ketik_di(&mut self, aksi: Aksi, field: super::state::Field) {
        self.open_keyboard(field);
        let Some((x, y)) = self.ketuk_di else { return };
        let henti = self.kadar.as_ref().and_then(|s| s.henti(aksi, &mut self.kadar_huruf));
        if let Some(i) = henti.and_then(|h| mini_ui_kit::components::nearest_stop(&h.1, x, y)) {
            self.caret.move_to(i.min(self.field_text(field).chars().count()));
        }
    }

    /// Dipanggil tiap tick.
    pub(super) fn kadar_tahan(&mut self) -> bool {
        let mut redraw = cek_hot_ui();
        redraw |= self.layar_kadar().is_some_and(|l| l.j.tahan(self));
        redraw
    }

    pub(super) fn di_dalam_app(&self) -> bool {
        self.active_app == Some(MiniAppId::Settings) && self.settings_page != SettingsPage::Root
            || self.layar_kadar().is_some_and(|l| l.j.lapisan() > 0 || l.j.di_dalam(self))
    }

    pub(super) fn kadar_kembali(&mut self) -> bool {
        let Some(layar) = self.layar_kadar() else { return false };
        if layar.j.kembali(self) {
            return true;
        }
        let atas = self.di_atas(layar.nama);
        if atas {
            self.tutup_layar(layar.nama);
        }
        atas
    }

    /// Buka layar penuh di atas apa pun yang sedang tampil; Kembali menutupnya.
    pub(super) fn buka_layar(&mut self, nama: &'static str) {
        self.close_keyboard();
        if self.kadar_tumpuk.is_empty() {
            self.kadar_bawah = (self.kadar_layar, self.kadar_gulir);
        }
        self.kadar_tumpuk.retain(|n| *n != nama);
        self.kadar_tumpuk.push(nama);
        if let Some(dur) = durasi_tumpuk(nama, true) {
            self.simpanan::<GerakTumpuk>().aktif = Some((nama, std::time::Instant::now(), dur, true));
        }
        self.dirty = true;
    }

    pub(super) fn tutup_layar(&mut self, nama: &str) {
        let ada = self.kadar_tumpuk.iter().any(|n| *n == nama);
        let static_nama = self.kadar_tumpuk.iter().find(|n| **n == nama).copied();
        self.kadar_tumpuk.retain(|n| *n != nama);
        if self.kadar_tumpuk.is_empty() {
            // layar di bawahnya kembali ke posisi gulirnya
            (self.kadar_layar, self.kadar_gulir) = self.kadar_bawah;
        }
        if ada {
            if let (Some(sn), Some(dur)) = (static_nama, durasi_tumpuk(nama, false)) {
                self.simpanan::<GerakTumpuk>().aktif = Some((sn, std::time::Instant::now(), dur, false));
            }
        }
        self.dirty = true;
    }

    /// Gestur Home: tutup layar penuh, kecuali yang tidak boleh hilang tanpa dijawab.
    pub(super) fn rapikan_tumpuk(&mut self) {
        let alarm = self.alarm_berbunyi();
        self.kadar_tumpuk.retain(|n| match *n {
            "dering" => alarm,
            n => ["panggilan", "bicara", "setup", "boot", "mati"].contains(&n),
        });
    }

    /// Ada layar penuh yang menutupi semuanya.
    pub(super) fn tertutup(&self) -> bool {
        !self.kadar_tumpuk.is_empty()
    }

    /// Layar penuh `nama` yang paling atas?
    pub(super) fn di_atas(&self, nama: &str) -> bool {
        self.kadar_tumpuk.last() == Some(&nama) && !self.formulir_tampil()
    }

    /// Layar isian di atas segalanya, kecuali di bawah alarm dan panggilan.
    pub(super) fn formulir_tampil(&self) -> bool {
        self.formulir.is_some() && !matches!(self.kadar_tumpuk.last(), Some(&("dering" | "panggilan" | "bicara" | "boot" | "mati")))
    }

    /// Gambar yang melayang di atas semuanya (toast, kartu, volume), tanpa mengganti layar yang disentuh.
    /// Hasil: kotak `aksi`, yang juga didaftarkan ke `atas`.
    pub(super) fn melayang<A: Copy + PartialEq>(
        &mut self, bb: &mut Backbuffer, pohon: Simpul<A>, geser: (f32, f32), aksi: A, tujuan: MiniAction,
    ) -> Option<(i32, i32, i32, i32)> {
        let tema = self.tema();
        let susunan = mini_view::susun(pohon, self.width as f32 / SKALA, self.height as f32 / SKALA, &mut self.kadar_huruf);
        susunan.gambar(bb, &mut self.kadar_huruf, &mut self.icons, &tema, &Keadaan { ditekan: None, geser, waktu: 0.0 });
        let (x, y, w, h) = susunan.daerah(aksi)?;
        let kotak = (x, y + (geser.0 * SKALA) as i32, w, h);
        self.atas.push(HitRect::new(kotak.0, kotak.1, kotak.2, kotak.3, tujuan));
        Some(kotak)
    }

    /// Layar penuh (`lapisan` 2) menutupi app, lembar, dan layar kunci.
    pub(super) fn render_tumpuk(&mut self, bb: &mut Backbuffer) {
        let tarik = if cfg!(test) {
            None
        } else {
            self.kadar_simpanan_baca::<GerakTumpuk>().and_then(|g| g.tarik_jari)
        };
        if let Some((tn, dy)) = tarik.filter(|_| self.kadar_tumpuk.is_empty()) {
            let y_off = dy.clamp(0, self.height) - self.height;
            let mut layer = std::mem::replace(&mut self.screen_layer, Backbuffer::new(0, 0));
            if let Some(list) = &mut layer.list {
                list.clear();
            }
            self.gambar_lepas(tn, &mut layer);
            self.status_bar(&mut layer);
            super::anim::copy_offset(bb, &layer, 0, y_off);
            self.screen_layer = layer;
            return;
        }
        let gerak = if cfg!(test) {
            None
        } else {
            self.kadar_simpanan_baca::<GerakTumpuk>().and_then(|g| g.aktif)
        };
        if let Some((gn, mulai, dur, masuk)) = gerak {
            let t = mulai.elapsed().as_secs_f32() * 1000.0 / dur;
            if t >= 1.0 {
                self.simpanan::<GerakTumpuk>().aktif = None;
            } else {
                let e = mini_view::kurva(t.clamp(0.0, 1.0));
                let k = if masuk { 1.0 - e } else { e };
                let dy = -(self.height as f32 * k).round() as i32;
                let mut layer = std::mem::replace(&mut self.screen_layer, Backbuffer::new(0, 0));
                if let Some(list) = &mut layer.list {
                    list.clear();
                }
                if masuk {
                    self.hanya_ini();
                    self.gambar_layar(if self.formulir_tampil() { "formulir" } else { gn }, &mut layer);
                    self.status_bar(&mut layer);
                    if self.kb_field.is_some() {
                        self.render_keyboard(&mut layer);
                    }
                } else {
                    self.gambar_lepas(gn, &mut layer);
                }
                super::anim::copy_offset(bb, &layer, 0, dy);
                self.screen_layer = layer;
                return;
            }
        }
        let Some(&nama) = self.kadar_tumpuk.last() else { return };
        self.hanya_ini();
        self.gambar_layar(if self.formulir_tampil() { "formulir" } else { nama }, bb);
        self.status_bar(bb);
        if self.kb_field.is_some() {
            self.render_keyboard(bb);
        }
    }

    /// Selagi satu layar menutupi semuanya, hanya layar itu yang bisa disentuh.
    pub(super) fn hanya_ini(&mut self) {
        self.hits.clear();
        self.sliders.clear();
        self.notes.rects.clear();
        self.content.rows.clear();
        self.text_area = None;
    }

    pub(super) fn kadar_tutup(&mut self) {
        for (_, j) in DAFTAR {
            j.tutup(self);
        }
        self.rapikan_tumpuk();
    }

    /// Foto yang sedang dibuka di layar Photos.
    pub(super) fn kadar_foto_buka(&self) -> Option<std::path::PathBuf> {
        self.kadar_simpanan.get(&TypeId::of::<crate::apps::photos::Galeri>())?.downcast_ref::<crate::apps::photos::Galeri>()?.buka.clone()
    }

    /// Titik tengah tombol layar Kadar, untuk uji.
    pub fn debug_kadar(&self, aksi: Aksi) -> Option<(i32, i32)> {
        self.kadar.as_ref().and_then(|s| s.tengah(aksi))
    }
}

#[derive(Default)]
struct HotUiCache {
    last_check: Option<std::time::Instant>,
    token_mtime: Option<std::time::SystemTime>,
    token_css: String,
    sheets: std::collections::HashMap<String, (std::time::SystemTime, Option<mini_view::hot::HotSheet>)>,
}

fn hot_cache() -> &'static std::sync::Mutex<HotUiCache> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<HotUiCache>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(HotUiCache::default()))
}

fn hot_ui_dir() -> Option<std::path::PathBuf> {
    if let Ok(d) = std::env::var("MINIOS_UI_DIR") {
        let p = std::path::PathBuf::from(d);
        if p.is_dir() {
            return Some(p);
        }
    }
    for cand in ["/mnt/cache/minios/ui", "/cache/minios/ui"] {
        let p = std::path::PathBuf::from(cand);
        if p.is_dir() {
            return Some(p);
        }
    }
    None
}

/// Dipanggil dari jalur render: murni baca RAM (0 I/O disk).
fn hot_sheet_cached(nama: &str) -> Option<mini_view::hot::HotSheet> {
    hot_cache().lock().ok()?.sheets.get(nama).and_then(|(_, s)| s.clone())
}

/// Dipanggil dari `tick()` (throttle 500 ms): muat ulang file HTML/CSS yang berubah `mtime`.
fn cek_hot_ui() -> bool {
    let Ok(mut c) = hot_cache().lock() else { return false };
    if c.last_check.is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(500)) {
        return false;
    }
    c.last_check = Some(std::time::Instant::now());
    let Some(dir) = hot_ui_dir() else {
        let had = !c.sheets.is_empty();
        c.sheets.clear();
        c.token_mtime = None;
        c.token_css.clear();
        return had;
    };

    let mut changed = false;
    let tok_path = dir.join("token.css");
    let new_tok_mt = std::fs::metadata(&tok_path).and_then(|m| m.modified()).ok();
    if new_tok_mt != c.token_mtime {
        c.token_mtime = new_tok_mt;
        c.token_css = new_tok_mt.and_then(|_| std::fs::read_to_string(&tok_path).ok()).unwrap_or_default();
        // token berubah: re-parse semua layar override yang sedang aktif
        c.sheets.clear();
        changed = true;
    }

    let Ok(entries) = std::fs::read_dir(&dir) else { return changed };
    let mut seen = std::collections::HashSet::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("html") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
        let Ok(mt) = entry.metadata().and_then(|m| m.modified()) else { continue };
        seen.insert(stem.clone());
        let needs_reload = c.sheets.get(&stem).is_none_or(|(old_mt, _)| *old_mt != mt);
        if !needs_reload {
            continue;
        }
        match std::fs::read_to_string(&path) {
            Ok(html) => match mini_view::hot::HotSheet::parse_html(&html, &c.token_css) {
                Ok(sheet) => {
                    eprintln!("[hot-ui] reloaded {stem}.html");
                    c.sheets.insert(stem, (mt, Some(sheet)));
                    changed = true;
                }
                Err(err) => {
                    eprintln!("[hot-ui] ERROR {stem}.html: {err} (fallback to compiled)");
                    c.sheets.insert(stem, (mt, None));
                }
            },
            Err(err) => {
                eprintln!("[hot-ui] READ ERROR {stem}.html: {err}");
            }
        }
    }
    let before = c.sheets.len();
    c.sheets.retain(|k, _| seen.contains(k));
    if c.sheets.len() != before {
        changed = true;
    }
    changed
}
