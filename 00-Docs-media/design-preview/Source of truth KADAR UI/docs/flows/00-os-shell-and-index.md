# 00. OS Shell & Indeks Alur UX KADAR

Dokumen ini menjadi peta utama navigasi sistem Mini OS (bahasa desain **KADAR**) sekaligus indeks ke seluruh berkas alur aplikasi. Seluruh alur mengacu pada Source of Truth [`kadar.src.html`](../Source%20of%20truth%20KADAR%20UI/kadar.src.html), [`07-design-system-kadar.md`](../../docs/07-design-system-kadar.md), dan [`08-fitur-app.md`](../../docs/08-fitur-app.md).

## Indeks Berkas Alur

| Berkas | Cakupan |
|---|---|
| `00-os-shell-and-index.md` | Master System Shell, gestur global, pola navigasi lintas app, dan aturan komponen bersama |
| `01-communication.md` | **Phone**, **Contacts**, **Messages** |
| `02-media-and-files.md` | **Camera**, **Photos**, **Files**, **Music**, **Recorder** |
| `03-daily-utilities.md` | **Clock**, **Calendar**, **Tasks**, **Notes**, **Weather**, **Water**, **Calculator**, **Compass** |
| `04-settings-and-system.md` | Settings, Memory, Screen Time, Clipboard, Backup, System Update, Setup Awal |
| `05-dockdroid-and-dev-tools.md` | DockDroid Android bridge, App Android, dan alat pengembang |

> [!NOTE]
> Prinsip **KADAR**: prose dan penjelasan ditulis dalam Bahasa Indonesia, sedangkan seluruh label UI tetap dalam Bahasa Inggris. Setiap nilai yang dapat diubah ditarik langsung pada bidangnya, dan setiap aksi utama diletakkan di **Deck** bawah dekat jempol.

---

## 1. Master System Shell Flow

Alur hidup layar sistem mulai dari menyalakan perangkat hingga permukaan harian (Lock, PIN, Start, All Apps, Search, Quick Panel & Notifications, Task View, Power Menu, USB Mode Sheet, dan Volume HUD).

```mermaid
flowchart TD
    Boot["Boot (16-cell grid · Mini OS Alpine Linux)"] --> Lock["Lock Screen (Level = Battery % · Live charge wave · Next event · Missed call)"]
    Lock -->|"Tap/Swipe up > 110 px"| PinCheck{"PIN aktif?"}
    Lock -->|"Gap AOSP: belum di kadar.src.html"| Emerg["Emergency Call (AOSP gap · butuh modem)"]
    PinCheck -->|"Ya"| PinPad["PIN Pad (6 digits · Level grows per digit)"]
    PinPad -->|"PIN salah (goyang 260 ms)"| PinPad
    PinPad -->|"PIN benar (lift 360 ms)"| Start
    PinCheck -->|"Tidak"| Start["Start (Live Tiles 4-col · Stack swipe up/down)"]

    Start -->|"Hold tile 520 ms"| EditStart["Edit Start (Move · Resize 1x1/2x1/2x2/4x2 · Unpin · Stack/Unstack)"]
    EditStart -->|"Add tile"| Apps
    EditStart -->|"Done"| Start

    Start -->|"Swipe left > 86 px / All apps"| Apps["All Apps (Screen time bars · Search · Sort by use)"]
    Apps -->|"Swipe right / Edge back"| Start
    Apps -->|"Long-press row 550 ms"| AppMenu["App Menu (Open · Pin to Start · App info · Uninstall)"]
    AppMenu -->|"Pin / Uninstall / Open"| Apps

    Start -->|"Pull down > 70 px di top"| Search["Search Everything (App · Contact · Note · File · Setting · Calc inline)"]
    Pill["Gesture Pill (area 1220-1280 px)"] -->|"Swipe right > 42 px"| Search
    Search -->|"Kembali ke-1 tutup keyboard · ke-2 keluar"| Start

    StatusBar["Status Bar (y 0-48 px)"] -->|"Pull down > 60 px"| Quick["Quick Panel & Notifications (4 controls + Notifications)"]
    Pill -->|"Swipe left > 42 px"| Quick
    Quick -->|"Pull again / All controls"| QuickAll["All Controls (Brightness & Volume levels · 4-12 controls)"]
    QuickAll -->|"Edit / Hold control"| QuickEdit["Edit Controls (Drag reorder · Add/Remove · min 4 max 12)"]
    QuickEdit -->|"Done"| QuickAll
    QuickAll -->|"Notifications"| Quick
    Quick -->|"Clear all / Swipe left row"| Quick
    Quick -->|"Tap notification"| OpenNotif["Buka app / layar tujuan"]

    Pill -->|"Tap / Swipe up > 36 px"| Start
    Pill -->|"Pull down > 24 px"| Reach["One-handed Reachability (geser view +180 px)"]
    Pill -->|"Hold 340 ms"| TaskView["Task View (Cards = RAM pool · 2 GB RAM bar)"]
    TaskView -->|"Tap card"| ActiveApp["App / Android App (expand 300 ms)"]
    TaskView -->|"Swipe card up"| CloseCard["Tutup kartu · RAM bar menyusut"]
    TaskView -->|"Close all"| Start
    TaskView -->|"Pin toggle"| TaskView

    Start -->|"Tap tile (turnstile 260/280 ms)"| ActiveApp
    ActiveApp -->|"Edge swipe / Chevron back"| BackPrev["Kembali (Stack / App pemanggil / Start)"]

    HwPower["Tombol Power / Settings Power"] --> PowerMenu["Power Menu (Drag full: Power off / Restart · Lock · Screenshot)"]
    PowerMenu -->|"Drag right >= 95%"| Gone["Phone is off / Restarting (tap untuk nyala lagi)"]
    PowerMenu -->|"Lock"| Lock
    PowerMenu -->|"Screenshot"| Crop["Screenshot Crop (Drag top/bottom edge · Save · Share · Delete)"]
    PowerMenu -->|"Cancel"| BackPrev

    UsbPlug["Kabel USB dicolokkan"] --> UsbSheet["USB Mode Sheet (Charging · File transfer MTP · USB RNDIS/tethering)"]
    UsbSheet -->|"Pilih mode / Cancel"| ActiveApp

    HwVol["Tombol Volume fisik"] --> VolHud["Volume HUD (Muncul 2 s · drag vertikal 0-100%)"]
```

### Catatan Celah & Detail Implementasi Shell

| Permukaan | Kondisi di `kadar.src.html` | Catatan Integrasi OS |
|---|---|---|
| **Boot** | `boot()` animasi kotak 4×4 mengisi | Di perangkat nyata mengikuti tahap `os-init` sebelum Lock |
| **Lock Screen** | `lock()` menampilkan jam raksasa, baterai (`level` + ombak saat `plug`), panggilan tak terjawab, acara berikut | **Emergency Call** adalah gap AOSP (belum digambar di HTML, wajib tersedia saat modem aktif) |
| **PIN Pad** | `pinpad()` 6 digit dengan batas percobaan (`tries` 5) dan animasi goyang saat salah | Tidak dapat ditutup lewat gestur tepi atau pill |
| **Start & Live Tiles** | Flip wajah kedua tiap `2800 ms` (1 tile per giliran); tumpukan tile (*stack*) digeser vertikal | Animasi tetes hujan & slideshow Photos dimatikan jika *Reduce motion* aktif |
| **Quick Panel** | `quick()` dan `qedit()`: 4 kontrol atas, tarik lagi untuk kecerahan/suara dan hingga 12 kontrol | Tombol **Screen Record** masuk sebagai kontrol panel/ekstensi OS (belum ada handler rekam layar penuh di HTML) |
| **Task View** | `recent()`: tinggi genangan kartu = RAM app Android (`MB`); app bawaan ditulis `Built in` | RAM hanya dihitung per-proses untuk app Android di DockDroid |
| **Power Menu** | `power()`: tarik kanan sampai `>= 95%` untuk Power off atau Restart; ketuk saja tidak menjalankan aksi | Mencegah mati/restart tidak sengaja |
| **USB Mode Sheet** | Belum memiliki layar khusus di `kadar.src.html` | Pola memakai `sheet()` saat USB tersambung (Charge / File transfer / RNDIS) |
| **Volume HUD** | `hud()`: tampil di sisi kanan selama 2 detik, dapat ditarik langsung | Mengikuti nilai `vol` (0–100%) |

---

## 2. Prioritas Gestur & Aturan Navigasi Lintas App

Jika dua area sentuh bertumpuk, urutan pemenang dari tertinggi ke terendah adalah:
1. **Status bar** (tarik turun > 60 px → Panel cepat)
2. **Gesture pill** (ketuk/naik → Start, tahan 340 ms → Task View, kiri → Quick Panel, kanan → Search, turun → Reachability)
3. **Tepi kiri/kanan** (lebar 34 px, tarik masuk > 54 px → Back)
4. **Lembar / dialog yang terbuka** (`sheet` / `menu`)
5. **Isi app** (lintasan yang bisa ditarik tidak boleh dimulai di zona tepi)

> [!IMPORTANT]
> Layar **Alarm Ringing**, **Time's Up**, dan **PIN Pad** terkunci: gestur tepi dan pill **tidak boleh** menutupnya.

### Tabel Aturan Navigasi & Komponen Bersama

| Mekanisme | Perilaku & Durasi | Kapan Dipakai | Sumber di `kadar.src.html` |
|---|---|---|---|
| **Stack & Back (`back()`)** | Mundur ke sub-halaman sebelumnya → lalu ke app pemanggil → terakhir Start. Jika `pop` terbuka, tutup lembar dulu | Semua navigasi maju/mundur lintas layar | `stack`, `back()`, `go(scr, o)` |
| **Chevron `<` kiri atas** | Hanya tampil di sub-halaman, detail, atau app yang dibuka dari app lain | Tidak tampil di halaman pertama app, dan tidak di layar yang sudah punya `Cancel`/`Done`/`Close` | `backBtn()`, `NOBACK`, `SUB` |
| **Edge Swipe** | Tarik masuk > 54 px dari tepi kiri/kanan (lebar 34 px) | Kembali cepat tanpa tombol Back di Deck | `intent()` |
| **Gesture Pill** | Ketuk/naik: Start · Tahan 340 ms: Task View · Kiri: Quick · Kanan: Search · Turun: Reachability | Selalu aktif di luar layar terkunci sistem | `swipePill()` |
| **Editor Modal (`editor`)** | Layar isian penuh dengan keyboard KADAR; tombol `Save` mati (`disabled`) sampai kolom wajib pertama terisi | Tambah/ubah kontak, tugas, acara, folder, rename, alarm, kota | `edit_()`, `editor()`, `do_save()` |
| **Sheet (`sheet` / `ask`)** | Muncul dari bawah (radius atas 40 px, latar gelap 50%); ketuk latar = batal | Menu tahan lama, pilihan daftar, konfirmasi, Open with, Share, izin | `ask()`, `popHtml()`, `rise()` |
| **Hold Button (`holdBtn`)** | Tekan & tahan selama **800 ms** hingga bidang merah terisi penuh; lepas sebelum penuh = batal | Semua aksi hapus permanen yang tidak bisa dibatalkan (Empty Trash, Delete forever, hapus di editor) | `holdBtn()`, `unhold()` |
| **Status Inline (Tanpa Bar Melayang)** | **Dilarang memakai notifikasi bar melayang** di seluruh UI KADAR. Konfirmasi aksi memakai status inline di header/baris; hapus reversibel pindah ke **Trash**; hapus permanen memakai **`sheet` konfirmasi + `holdBtn` 800 ms**; galat memakai inline field error atau `stateView` / `degradedBanner` | Seluruh konfirmasi, penghapusan, dan umpan balik galat | status inline, Trash, `holdBtn()`, `stateView()` |
| **State View (`stateView`)** | Ikon 192 px (atau grid loading 1100 ms), judul, 1 kalimat tindakan, aksi utama di Deck | Keadaan **Empty**, **Loading**, **Failed** (offline/gagal), **Blocked** (izin/hardware tidak tersedia) | `stateView()`, `states()` |

---

## 3. Aturan Transisi Gerak (Motion)

| Jenis Perubahan | Contoh | Gerak | Durasi Utama |
|---|---|---|---|
| **Pindah tempat** | Buka app dari tile, penampil file, editor, halaman Settings | Turnstile WP7 (maju ke kiri, mundur ke kanan) | Tile 260 ms · App in 280 ms · Out 210 ms |
| **Isi sama, data lain** | Masuk/naik folder, Trash, Large files | Isi tumbuh/naik, judul pudar masuk, Deck diam | 240 ms / 200 ms |
| **Tab bersebelahan** | Phone (Dial/People/Recents), Clock (Timer/Stopwatch/Alarm) | Isi bergeser 40 px ke arah tab | 200 ms |
| **Ubah mode/state** | Multi-select, paste, sort, tambah/hapus baris | Elemen bergeser ke posisi baru (*tween*), tanpa putar halaman | 180–260 ms |
| **Lapisan di atas layar** | Sheet, menu tahan lama, keyboard | Datang dari arah jari, keluar ke arah yang sama | Masuk 260–300 ms · Keluar 140–200 ms |
| **Task View** | App ↔ Task View | Layar mengecil jadi kartu / kartu membesar | 300 ms |
| **Panel Cepat** | Status bar ↔ Quick Panel ↔ All Controls | Tirai turun utuh; kontrol bergeser tanpa diskalakan | Masuk 320 ms · Keluar 240 ms |
