# 01. Alur Komunikasi (Phone, Contacts, Messages)

Cakupan: **Phone**, **Contacts**, dan **Messages**. Ketiganya saling terhubung lewat `dial(name)` (membuka Active Call), `thread(name)` (membuka percakapan Messages), dan `contact(i)` (membuka Contact Card).

> [!IMPORTANT]
> **Status hardware:** Modem seluler belum aktif di perangkat target saat ini. Layar panggilan dan SMS di `kadar.src.html` menampilkan keterangan jujur (`Sample call, no modem yet` / `Sample messages, no modem yet`) dan pada OS nyata harus jatuh ke keadaan terdegradasi jika modem tidak tersedia.

---

## 1. Phone

Memiliki tiga tab di Deck bawah: **Dialpad**, **People** (berbagi tampilan dengan app Contacts), dan **Recents**.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> Phone["Phone (3 tab di Deck: Dialpad · People · Recents)"]

    Phone --> Dial["Dialpad (Keypad 0-9 * # · T9 match max 2 hasil)"]
    Dial -->|"Ketik angka / Backspace"| Dial
    Dial -->|"Ketuk saran kontak"| Card["Contact Card (via stack)"]
    Dial -->|"Tidak ada kecocokan · Add to contacts"| NewC["Editor: New contact (pre-fill nomor)"]
    Dial -->|"Tombol Call (hijau/aksen)"| Calling["Active Call (Timer · Waveform · Mute · Speaker · Dialpad)"]
    Calling -->|"End call"| Phone

    Phone --> PeopleTab["People tab (komponen sama dengan Contacts)"]
    PeopleTab -->|"Ketuk orang"| Card

    Phone --> Recents["Recents tab (Bar length = talk time)"]
    Recents -->|"Data kosong"| RecEmpty["StateView: No calls yet"]
    Recents -->|"Ketuk kontak dikenal"| Card
    Recents -->|"Ketuk nomor tak dikenal"| Dial
    Recents -->|"Hold baris"| LogSheet["Sheet: Call · Message · Remove from recents (Undo 5s)"]
    LogSheet -->|"Call"| Calling
    LogSheet -->|"Message"| Thread["Messages: Thread chat"]
    LogSheet -->|"Remove"| CallRemoved["Status inline: Call removed (pulihkan dari Trash)"]

    ModemIn["Panggilan masuk (sistem)"] --> Incoming["Incoming Call (Layar terkunci · geser naik 95%)"]
    Incoming -->|"Drag up >= 95% (Answer)"| Calling
    Incoming -->|"Decline"| DeclineLog["Masuk Recents (Declined) · kembali ke layar asal"]
    Incoming -->|"Reply with a message"| QuickReply["Sheet: I will call you back · On my way · In a meeting"]
    QuickReply -->|"Kirim & tolak"| DeclineLog
```

### Ringkasan Alur Phone

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Dialpad + T9** | Ketuk angka `0-9`, `*`, `#` | Mencocokkan awalan nomor atau huruf T9 (maks 2 saran tampil) | Jika kosong dan diketik tanpa hasil: tombol `Add to contacts` |
| **People tab** | Ketuk ikon `Users` di Deck | Membuka daftar/petak kontak yang sama persis dengan app Contacts | Tab tetap terlihat di bawah kontrol pencarian |
| **Recents** | Ketuk ikon `Clock` di Deck | Panjang bar = lama bicara (`m/24`) | Ketuk nomor dikenal → Contact Card; tak dikenal → isi ke Dialpad |
| **Hold Recents** | Tahan baris riwayat | Sheet `Call`, `Message`, `Remove from recents` | Hapus memindahkan ke Trash dengan status inline |
| **Active Call** | Tombol Call / Answer | Menampilkan durasi, waveform animasi, Mute, Speaker, Dialpad, End call | Tombol Mute mematikan gelombang menjadi garis rata |
| **Incoming Call** | Panggilan masuk | Layar penuh `stopper()`: drag up >= 95% untuk jawab, `Decline`, atau `Reply with a message` | Balasan cepat otomatis mencatat `Declined` dan mengirim SMS |

---

## 2. Contacts

Berbagi implementasi `people()` dengan tab People di Phone. Mode tampilan dapat diganti antara **List A–Z** (Favourites di atas) dan **Grid (Treemap)** berukuran sebanding lama bicara.

```mermaid
flowchart TD
    Entry["Contacts / Phone -> People tab"] --> Mode{"Mode tampilan"}
    Mode -->|"List"| ListAZ["List A-Z (Favourites di atas · header alfabet)"]
    Mode -->|"Grid"| GridTree["Grid Treemap (Luas & warna = lama bicara)"]
    Entry -->|"Kosong"| EmptyC["StateView: No contacts"]

    ListAZ -->|"Toggle List/Grid"| GridTree
    GridTree -->|"Toggle List/Grid"| ListAZ

    ListAZ -->|"Search deck di bawah"| SearchC["Filter nama atau nomor (keyboard KADAR aktif)"]
    GridTree -->|"Search deck di bawah"| SearchC
    SearchC -->|"Tidak cocok"| NoMatch["Pesan: No contact matches"]

    ListAZ -->|"New contact (+)"| EditorNew["Editor Modal: Name (wajib) · Phone · Email · Address · Note"]
    GridTree -->|"New contact (+)"| EditorNew
    EditorNew -->|"Save (aktif jika Name terisi)"| Saved["Status inline: saved · kembali ke Contacts"]

    ListAZ -->|"Hold baris"| HoldC["Sheet: Call · Message · Add/Remove Favourite · Delete (Undo)"]
    GridTree -->|"Hold petak"| HoldC

    ListAZ -->|"Ketuk baris"| Card["Contact Card (Inisial besar · Favourite · 8-week talk chart)"]
    GridTree -->|"Ketuk petak"| Card
    Card -->|"Toggle Heart"| Card
    Card -->|"Call"| ActiveCall["Phone: Active Call"]
    Card -->|"Message"| MsgThread["Messages: Thread chat"]
    Card -->|"Share"| ShareSheet["Share Sheet"]
    Card -->|"Edit (pensil)"| EditorEdit["Editor Modal: Edit contact"]
    EditorEdit -->|"Save"| Card
    EditorEdit -->|"Hold Delete 800 ms"| DelUndo["Pindah ke Trash + kembali · status inline"]
```

### Ringkasan Alur Contacts

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **List A–Z vs Grid** | Tombol toggle di Deck | List mengelompokkan favorit di atas lalu A–Z; Grid memakai `tree()` berdasarkan `talk + 1.5` | Saat mencari (`q`) atau keyboard aktif, Grid otomatis kembali ke List |
| **Bottom Search Deck** | Ketuk kotak `Search` di Deck | Keyboard KADAR terbuka di bawah; daftar menyusut ke area atas | Mencocokkan nama (case-insensitive) atau nomor tanpa spasi |
| **New / Edit Contact** | Tombol `UserPlus` / ikon `Edit` | Layar `editor` dengan avatar inisial; kolom: Name (wajib), Phone number, Email, Address, Note | Tombol `Save` mati sampai `Name` tidak kosong |
| **Contact Card** | Ketuk kontak | Menampilkan favorit, detail (Email/Address/Note) atau grafik batang 8 minggu lama bicara | Tombol lintas app: `Call` dan `Message`, plus `Share` |
| **Hapus Kontak** | Hold Delete `800 ms` di Editor / Hold sheet | Kontak dihapus dari daftar | Dipindahkan ke Trash dengan status inline (atau `holdBtn` 800 ms untuk hapus permanen) |

---

## 3. Messages

Daftar percakapan memakai panjang bar sebagai indikator jumlah pesan di dalam thread, dan kepekatan penuh (`100`) untuk percakapan yang belum dibaca.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> List["Thread List (Hero: X unread · Bar = panjang percakapan)"]
    List -->|"Data kosong"| EmptyM["StateView: No conversations"]
    List -->|"No modem (OS nyata)"| DegradedM["StateView Degraded: Modem unavailable / Sample mode"]

    List -->|"New message"| PickContact["Sheet: New message to (daftar kontak)"]
    PickContact -->|"Pilih orang"| Thread["Thread Chat (Bubble kanan=saya · kiri=kontak)"]

    List -->|"Ketuk percakapan"| Thread
    List -->|"Hold percakapan"| HoldThread["Sheet: Call · Delete conversation (Undo 5s)"]
    HoldThread -->|"Call"| ActiveCall["Phone: Active Call"]
    HoldThread -->|"Delete"| DelT["Pindah ke Trash · status inline"]

    Thread -->|"Tombol Phone kanan atas"| ActiveCall
    Thread -->|"Ketuk Message di Deck"| Compose["KADAR Keyboard aktif di bawah"]
    Compose -->|"Ketik + tombol Send"| Thread
    Thread -->|"Hold gelembung pesan"| HoldBub["Sheet: Copy -> Clipboard · Delete (Undo 5s)"]
    HoldBub -->|"Copy"| Clip["Disimpan ke Clipboard History · status inline Copied"]
    HoldBub -->|"Delete"| DelB["Pindah ke Trash · status inline"]
    Thread -->|"Edge back / Chevron"| List
```

### Ringkasan Alur Messages

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Thread List** | Buka app Messages | Hero menampilkan total `unread`; baris dengan pesan baru berwarna aksen penuh (`100`) | Percakapan baru tanpa isi tidak disimpan jika batal |
| **Thread Chat** | Ketuk baris / dari Contact Card | Gelembung kanan (`tint 100`) = pengirim, kiri (`card`) = penerima; bar compose di Deck | Ikon telepon di kanan atas memanggil `dial()` |
| **New Message** | Tombol `New message` di Deck | Membuka `sheet` daftar kontak (hingga 7 kontak teratas di contoh HTML) | Jika thread sudah ada, langsung membuka thread tersebut |
| **Hold Bubble** | Tahan gelembung pesan | Sheet berisi `Copy` (masuk riwayat Clipboard) dan `Delete` | `Delete` memindahkan pesan ke Trash dengan status inline |
| **Degraded No-Modem** | Modem tidak terdeteksi | Tampilkan subjudul jujur / `stateView` terblokir | Di HTML tertulis `Sample messages, no modem yet` |
