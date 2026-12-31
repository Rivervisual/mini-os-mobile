# 12. Progres porting Kadar

Target: semua layar `design-preview/kadar.html` di OS, frontend dulu. Kriteria: `11-aturan-dan-kriteria.md`.
Uji: `cargo test -p os-ui` dan `python tools/uji_kadar.py`. Rincian per layar: `09-peta-porting.md`.

## Selesai (2026-12-25, diuji di PC, belum di HP)

| Layar | Beda dengan mockup | Yang belum |
|---|---|---|
| Timer | 0,87% | |
| Water | 0,51% | tombol Goal, gelombang permukaan |
| Calculator | 0,52% | |
| Stopwatch | 0,56% | |
| Time is up | 0,55% | animasi batang berdenyut |
| Alarm (daftar) | 0,37% | |
| Form alarm | 0,99% (sampai bawah lintasan Minute) | Name dan sakelar (butuh keyboard), toast "Alarm saved", undo sesudah hapus |
| Settings (halaman utama) | 0,96% | tombol Search (butuh keyboard); baris Notifications, Screen time, Keep memory free, Clipboard (belum ada fungsinya). Ditambah baris Personalization, Airplane mode, Power. Subhalaman masih tampilan lama |

Keterangan baris alarm di OS dihitung dari jam sebenarnya (today / tonight / tomorrow); mockup memakai batas tetap.

### Cangkang (2026-12-26)

| Layar | Beda dengan mockup | Yang belum / beda |
|---|---|---|
| Lock | 0,52% | panggilan tak terjawab (tak ada modem), perkiraan habis baterai; baris kedua = alarm berikutnya |
| Menu daya | 0,46% | Screenshot (OS belum bisa memotret layar) |
| PIN (buka, buat, ulang) | 0,41% (buka kunci) | animasi goyang saat salah |

Layar di atas kunci memakai `Jembatan::lapisan()` (1 = PIN, 2 = menu daya).

## Belum

Banyak layar di bawah sudah ada di OS dengan tampilan lama.

## Cara agent menambah satu layar

Cukup berkas baru; tidak ada daftar yang perlu disunting.

1. `crates/os-ui/ui/<nama>.html` — tampilan. `<nama>` satu kata huruf kecil.
2. `crates/os-ui/src/mini/kadar/<nama>.rs` — `pub(super) struct L; impl Jembatan for L` (contoh: `alarms.rs`). `aktif()` tidak boleh tumpang tindih dengan layar lain.
3. Logika (tanpa menggambar) di `apps/<app>.rs`, dengan uji. Modul baru perlu satu baris di `apps/mod.rs`.
4. Keadaan sementara: `os.simpanan::<T>()`. Data tersimpan: `os.prefs.kv["<nama>.<kunci>"]`. Jangan menambah field di `MiniOs`/`MiniPrefs`.
5. Uji sentuhan: `#[cfg(test)] mod uji` di berkas jembatan, pakai `crate::mini::kadar_tests::Hp`.
6. Banding: `fn potret` di jembatan + `tools/kadar/<nama>.py`. Jalankan `python tools/uji_kadar.py <nama>`.
7. Hapus tampilan lama layar itu (cabang di `mini/apps.rs` atau file kelompok sendiri).

Penerjemah: `data-if`, `data-for`, `data-text`, `data-tap="nama"` / `"nama:angka"` / `"nama:item.i"`, `data-x/y/w/h` (pecahan; `data-h` piksel), `data-alpha`, `data-tint` (persen aksen), `data-scroll` (gulir tegak, gesturnya otomatis), `data-anim`, `<kadar-level>`, `<kadar-track>`, `<kadar-icon>`. Petak: `mini_view::petak`.

Belum ada: lembar/dialog/menu tahan versi Kadar (toast: `os.show_toast`), keyboard dan kolom isian, `comb`, `curve`, gulir dengan lontaran. Layar cangkang (Start, Lock, panel) belum lewat `render_kadar`; kait gambarnya perlu dipasang oleh kelompok 1.

## Pembagian kelompok (tidak saling tumpang)

| Kelompok | Layar | Catatan |
|---|---|---|
| 1 Cangkang | Start, edit tile, All apps, menu, cari, Lock, PIN, panel cepat, notifikasi, Task View, daya, volume, boot, setup | satu agent; menyentuh berkas inti `mini/` |
| 2 Sistem | Settings, Files/penampil, Memory, izin, bagikan, buka dengan | pakai `data-scroll`, `petak` |
| 3 Media | Music, Photos/potong, Camera, Recorder, Weather, Compass | banyak UI saja (bergantung perangkat); Weather butuh `curve` |
| 4 Data pribadi | Notes, Tasks, Calendar/acara, Phone, Contacts, panggilan, Messages | yang butuh keyboard dikerjakan terakhir |

Gerak turnstile dan keyboard: sesudah keempat kelompok digabung.

Catatan worktree: tiap worktree butuh `target` sendiri (sekitar 8 GB) dan build pertama beberapa menit. `design-preview/*.html` terlacak git.
