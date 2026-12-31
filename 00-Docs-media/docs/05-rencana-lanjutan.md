# Rencana lanjutan (dibuat 2026-12-24)

## Keadaan sekarang
- Cabang `mini-os-shell`, belum di-push. **Belum di-flash**: semua hasil hanya hidup dari boot RAM.
- Selesai: loop layar dipecah, unggahan gambar GPU diperbaiki, kekhususan Redmi 3S pindah ke
  `device.toml` (sebagian besar).

| Target | Status |
|---|---|
| 60 fps, tidak ada frame > 33 ms | Belum: 30-40 ms saat pindah layar, 60-70 ms saat keluar dari Brave |
| Tidak ada gambar UI di CPU | Hampir: potret Brave dan layar pengisian daya |
| Tidak ada yang khas HP ini di luar `device/` | Hampir: Wi-Fi WCNSS dan panel MDP5 |
| Porting = tambah `device/<hp>/` | Belum terbukti |
| Tes lulus, rapi, dokumen sesuai | Sudah |

## Urutan kerja
Tiap tahap: tes PC, boot RAM di HP, cek mata, satu commit.

**0. Flash (hanya bila pemilik bilang "flash").** Sesudah cek mata: Brave, Task View, tirai,
animasi buka/tutup.

**1. Frame > 33 ms saat pindah layar.**
- Ukur waktu gambar per lapisan di `compositor/scene.c`.
- Siapkan lapisan Task View dan Start selagi jari masih menggeser, bukan saat dilepas.
- Potong biaya sisi OS saat keluar app: potret ganda (9 ms), pengecilan gambar (bagian dari 20 ms).
- Lulus: tidak ada `LAMBAT` > 33 ms di `/run/os-gpu.log` dan `/run/os-diag.log` pada uji Brave.
- Risiko: kartu basi atau berkedip. Bila tidak tercapai, lapor angkanya dan berhenti.

**2. Sisa gambar CPU.**
- Layar pengisian daya digambar GPU, atau diterima sebagai pengecualian.
- Potret Brave tidak bisa dihilangkan di driver ini (tidak ada impor dmabuf ke GPU).

**3. Sisa kekhususan HP.**
- Penyalaan Wi-Fi dipilih dari profil, bukan dari kode `sys.rs`.
- Partisi firmware (modem, DSP, persist) tidak pernah ter-mount: cari jalur yang benar.

**4. Porting.** Mulai dari pemeriksa HP (skrip PowerShell yang hanya membaca), lalu seperti di
[06-banyak-hp.md](06-banyak-hp.md). Pembuktiannya butuh HP kedua di tangan.

## Alat uji
`tools/e2e/sesi/` (salinan dari folder sementara, belum masuk git). Jalur di `cycle.sh` masih
menunjuk folder sementara lama; sesuaikan dulu. PIN tidak disimpan di repo.
