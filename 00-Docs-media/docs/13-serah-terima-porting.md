# 13. Serah terima porting Kadar (2026-12-26)

Baca juga: 10 (HTML ke Rust), 11 (aturan dan kriteria), 12 (progres, cara menambah layar), 07 (design system).

## Tujuan
Semua layar `design-preview/kadar.html` (acuan final, jangan diubah) ada di OS. **Frontend saja dulu**:
tampilan dan sentuhan. Backend, penyimpanan baru, dan integrasi sistem ditunda. Fungsi yang sudah jalan
tetap tersambung; yang belum ada tampil kosong apa adanya, tanpa data karangan dan tanpa tombol pura-pura.

## Keadaan repo
Branch utama kerja: `mini-os-shell`, commit fondasi `0742cc9` (7 layar lulus: Timer, Water, Calculator,
Stopwatch, Time is up, Alarm, form Alarm).

Belum digabung, ada di `.claude/worktrees/`:

| Branch | Selesai (ter-commit) | WIP belum diuji | Belum |
|---|---|---|---|
| worktree-agent-aa37925751fd8cffe | Lock, menu daya, keypad PIN | Start + edit tile (`55ee016`) | All apps, menu, cari, panel cepat, notifikasi, Task View, volume, boot, setup |
| worktree-agent-a0231e04e45ed2c2e | halaman utama Settings | lembar bawah, izin, bagikan (`15670ba`) | Files, penampil, subhalaman Settings, buka dengan, Memory |
| worktree-agent-aa85ce05c63bcb971 | Weather, Music, Camera (hanya keadaan "belum tersedia") | Photos (`f7c1c73`) | desain asli Music/Weather/Camera, potong foto, Recorder, Compass |
| worktree-agent-a299d61365ad093ca | Tasks, Calendar dan acara | Phone, Contacts, orang, riwayat (`0e52a0a`) | Notes, Messages, panggilan |

Angka K2 di laporan agent belum diuji ulang setelah digabung. Commit WIP bisa jadi tidak bisa dikompilasi.
`platform/` di repo utama untracked dan bukan bagian pekerjaan ini: jangan disentuh.

## Bentrok yang sudah diketahui saat menggabung
- `crates/mini-view-build/src/lib.rs`: daftar `WARNA` (panjang array) dan ukuran CSS `kadar-icon`
  diubah oleh lebih dari satu branch; gabungkan isinya.
- `crates/os-ui/ui/token.css`, `apps/mod.rs`, `mini/tests.rs`, `docs/12`: tambahan dari beberapa branch.
- Lembar bawah milik branch sistem; branch lain jangan membuat sendiri.

## Sisa kecil
- Ikon keadaan kosong di `ui/alarms.html` 24 px, mockup 96 px.
- Water: tombol Goal dan gelombang. Time is up: batang berdenyut. Form Alarm: nama dan sakelar.
- Komponen yang belum ada: cells, keyboard/kolom isian, comb (ada di WIP Photos), curve.

## Uji
    cargo test -p mini-view-build -p mini-gfx -p mini-ui-kit -p os-ui   # --workspace gagal di Windows
    python tools/uji_kadar.py        # banding dengan mockup di Edge (Playwright)
Lulus = K2 <= 1% dan tes hijau. Ambang tidak boleh diubah, dan sisi mockup tidak boleh dirakit sendiri
di skrip uji (acuan harus keadaan yang dibuat oleh kode mockup).

## Aturan
- HP tidak disentuh tanpa izin. Nanti hanya `fastboot boot`, kabari sebelum restart; flash permanen perlu
  izin terpisah; `persist`, `aboot`, `sbl1`, `tz`, `rpm` tidak ditulis.
- Sesi lain juga bekerja di repo ini: cek `git status`, commit hanya file sendiri. Push hanya bila diminta.
- Sebut OS dasar "Alpine Linux" (bukan AOSP) dan DockDroid apa adanya.
- Ke pemilik proyek: jawab dalam bahasa Indonesia, singkat dan sederhana, sertakan potret banding
  (mockup | OS | beda) berikut persentasenya.
