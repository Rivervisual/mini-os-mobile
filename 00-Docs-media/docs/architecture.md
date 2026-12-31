# Arsitektur grafis MINI OS

```
crates/os-ui      logika, tata letak, animasi -> daftar gambar berlapis
crates/mini-gfx   daftar gambar dan protokol berversi (dipakai os-ui, os-init)
crates/os-init    boot, input, daya, Wayland untuk Android; mengirim daftar gambar
compositor/       program C (bionic): menggambar di GPU, memasang ke panel
device/<hp>/      device.toml, kernel, blob
```

## Alur satu frame
1. `os-init` meneruskan input ke `os-ui` (atau ke app Android: `screen/input.rs` lalu `android/input.rs`).
2. `os-ui` menggambar ke `Backbuffer` yang `list`-nya terisi: yang tercatat perintah, bukan piksel.
3. Lapisan yang isinya sama tidak dikirim ulang; compositor menyimpan teksturnya.
4. `compositor` menggambar di GPU (tiga buffer gralloc) lalu `MSMFB_ATOMIC_COMMIT` tanpa salinan.
5. App Android tidak disalin: buffer dmabuf-nya dipasang sebagai bidang panel di bawah UI.
   Saat kartunya digeser atau mengecil ke Start, panel yang menskalakan bidang itu dan UI melubanginya.

Animasi yang jalannya pasti (turnstile, geser, zoom, tirai sesudah jari lepas): `os-ui` menghitung
posisinya sekaligus (`render_ahead`). Frame pertama membawa lapisan, sisanya praktis hanya posisi
(sekitar 80 KB per animasi). `compositor/anim.c` memutarnya satu per refresh, tanpa menunggu OS
(diuji: thread OS ditahan 200 ms, jeda antar frame tetap 16,7 ms). Sentuhan baru menghentikannya.
Waktunya dihitung di `os-ui`, jadi rumus animasi hanya ada di satu tempat.

Huruf dan ikon kecil berbagi satu atlas di compositor. Lapisan layar dasar hanya dipakai bila ada
yang menimpanya (tirai, keyboard, dialog); saat gulir layar digambar langsung.

## Loop layar (`crates/os-init/src`)
| Berkas | Tugas |
|---|---|
| `screen/mod.rs` | satu putaran: masukan, sinkron app, frame app, permintaan shell, tampilkan |
| `screen/input.rs` | sentuhan dan tombol, ke app Android atau shell |
| `screen/gpu.rs` | jalur normal: kirim daftar gambar, bidang app, animasi |
| `screen/cpu.rs` | cadangan saat GPU mati |
| `screen/diag.rs`, `screen/wait.rs` | catatan frame lambat; tidur sampai ada kejadian |
| `android/session.rs` | kapan app ada di layar, masuk/keluar, pengambilan frame |

Keadaan layar selalu tepat satu (`android::View`): `Shell`, `App`, `AppCovered`, `AppShrinking`.

## Protokol
Didefinisikan di `crates/mini-gfx/src/protocol.rs` dan `compositor/protocol.h`; tes
`c_header_matches` menjaga keduanya sama. Ubah format = naikkan `VERSION` di keduanya.
`compositor/scene.c` dan pemutar tes `crates/os-ui/src/mini/replay_tests.rs` harus ikut berubah
bila ada perintah gambar baru.

## Jalur cadangan
Bila compositor gagal mulai atau berhenti menjawab, `os-ui` menggambar di CPU ke `/dev/fb0`.
Jalur aktif tertulis di Settings > About dan `/run/os-renderer.log`.

## Diagnosis di HP
| Berkas | Isi |
|---|---|
| `/run/os-renderer.log` | jalur gambar, waktu susun CPU |
| `/run/os-gpu.log` | compositor: kecepatan frame, animasi, bidang app |
| `/run/os-diag.log` | frame lambat, lapisan app Android |

Tangkapan layar UI: `touch /run/gpuroot/mnt/shot`, picu satu frame, baca
`/run/gpuroot/mnt/screen.raw` (RGBA, ukuran kanvas). Bidang app tidak ikut.

## Uji
- PC: `cargo test -p mini-gfx -p os-hal -p os-ui -p mini-ui-kit --lib`
- Pratinjau PC layar lain: `MINI_OS_HEIGHT=1600 cargo run -p os-preview`
- HP: `tools/e2e/touch.c` + `tools/e2e/stress.sh`

## Belum ada
- Baris daftar masih dicatat ulang tiap frame gulir (~0,45 ms CPU). Menyimpannya butuh pelacakan
  perubahan per layar di `os-ui`; risiko tampilan basi tidak sebanding dengan hematnya.
- App Android dengan beberapa permukaan digabung CPU. Di Mi8937 Android selalu mengirim satu.
- Frame yang menggambar 3-4 lapisan sekaligus (frame pertama, awal turnstile, masuk Task View)
  masih 30-40 ms.
- Layar pengisian daya digambar CPU.
