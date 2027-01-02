# 03. Alur Utilitas Harian (Clock, Calendar, Tasks, Notes, Weather, Water, Calculator, Compass)

Cakupan delapan utilitas harian yang masing-masing menonjolkan **satu alat utama**:
- **Clock** (Timer kadar vertikal, Stopwatch sisir, Alarms lintasan hari)
- **Calendar** (Heatmap kesibukan bulanan & blok waktu harian)
- **Tasks** (Lintasan progres harian yang dapat ditarik)
- **Notes** (Treemap seluas isi catatan)
- **Weather** (Lengkung suhu 24 jam + batang hujan)
- **Water** (Kadar cairan bergelombang)
- **Calculator** (Hasil langsung + pita 2 baris)
- **Compass** (Pita arah & waterpas)

---

## 1. Clock

Tiga tab di Deck atas (**Timer**, **Stopwatch**, **Alarms**). Layar `Time's Up` dan `Alarm Ringing` bersifat terkunci sistem (tidak bisa ditutup lewat gestur tepi atau pill).

```mermaid
flowchart TD
    Start["Start / All Apps"] --> Clock["Clock (3 tab: Timer · Stopwatch · Alarms)"]

    Clock --> Timer["Timer (Level vertikal · presets 1/5/10/25 m · +1 m · Reset)"]
    Timer -->|"Drag vertikal bidang"| Timer
    Timer -->|"Play / Pause"| Timer
    Timer -->|"Waktu habis (00:00)"| TimeUp["Time's Up (full-screen stopper · +1 min · Restart)"]
    TimeUp -->|"Drag up >= 95%"| Timer

    Clock --> Stop["Stopwatch (60-bar comb · Laps tercepat disorot aksen)"]
    Stop -->|"Start / Pause · Lap / Reset"| Stop

    Clock --> Alarms["Alarms (Baris 24 jam · maks 4 · drag waktu · tap On/Off)"]
    Alarms -->|"Kosong"| AlEmpty["StateView: No alarms"]
    Alarms -->|"Add / Hold alarm"| AlForm["Editor Form: Hour/Min drag · Name · Weekdays · Vibrate · Sound · Repeat · Volume"]
    AlForm -->|"Save"| Alarms
    AlForm -->|"Hold Delete 800 ms"| AlDel["Hapus alarm · status inline di daftar"]

    AlTrigger["Jadwal alarm tercapai (sistem)"] --> Ringing["Alarm Ringing (full-screen stopper · Snooze 9 min)"]
    Ringing -->|"Snooze 9 min"| Snoozed["Snoozed level (8% · Stop now)"]
    Ringing -->|"Drag up >= 95%"| Stopped["Alarm Stopped (Ring again)"]
```

### Ringkasan Alur Clock

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Timer** | Drag vertikal / preset `1, 5, 10, 25 m` | Hitung mundur mengisi layar; `+1 m` menambah durasi; habis → `Time's Up` | Di `timeup()`, geser tepi dan pill terkunci |
| **Stopwatch** | Tombol Play/Pause, Flag/Undo | Menampilkan 3 putaran terakhir; lap tercepat berwarna aksen penuh | Saat berhenti, tombol Lap berubah menjadi Reset |
| **Alarms** | Tap nyala/mati, drag waktu, hold edit | Maksimal **4 alarm** (`do_alarm+` menolak > 4). *Catatan: tombol `+` di `clock()` HTML mengecek `< 3`, perlu diselaraskan ke `< 4` saat port* | Hapus lewat form menggunakan `holdBtn` 800 ms + Undo |
| **World Clock (catatan)** | Opsional (belum ada tab di HTML) | Zona waktu UTC saat ini dikelola di Setup & Settings (`Date and time`) | Tidak wajib sebelum fitur multi-kota diminta |

---

## 2. Calendar

Kalender menampilkan bulan sebagai heatmap kesibukan (`busy(d)` berdasarkan total jam acara terhadap 8 jam) dengan agenda harian di bawahnya.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> Cal["Calendar (Heatmap bulan · Agenda hari terpilih · Prev/Next month)"]
    Cal -->|"Ketuk tanggal"| Cal
    Cal -->|"Bulan sebelumnya / berikut"| Cal
    Cal -->|"Hari kosong"| FreeDay["Pesan: A free day"]

    Cal -->|"Add an event"| BlockDrag["Event Time-Block (Drag blok mulai & tinggi durasi 07:00-22:00)"]
    BlockDrag -->|"Add X h"| TitleEd["Editor Modal: New event (Title wajib)"]
    TitleEd -->|"Add"| Cal

    Cal -->|"Tap / Hold acara di agenda"| EvSheet["Sheet: Change time · Rename · Delete (Undo 5s)"]
    EvSheet -->|"Change time"| BlockDrag
    EvSheet -->|"Rename"| RenEd["Editor Modal: Rename event"]
    EvSheet -->|"Delete"| DelE["Pindah ke Trash · status inline"]
```

### Ringkasan Alur Calendar

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Heatmap Bulan** | Buka app / ganti bulan | Tinggi isian tiap sel tanggal = jam terencana / 8 jam | Tanggal lewat berwarna redup (`38`), hari ini/mendatang penuh (`100`) |
| **Add / Edit Event** | `Add an event` / `Change time` | Layar `event()`: drag blok vertikal (jam mulai) atau gagang bawah (durasi) | Event baru dilanjutkan ke `editor` judul; ubah jam langsung kembali & status inline di header |
| **Agenda Sheet** | Ketuk acara harian | Sheet `Change time`, `Rename`, `Delete` | Hapus memindahkan ke Trash dengan status inline |

---

## 3. Tasks

Satu angka besar di atas menunjukkan sisa tugas belum selesai; setiap baris dapat diketuk untuk toggle selesai atau ditarik mendatar untuk mengubah persentase kemajuan.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> List["Tasks (Hero: X left today · Track % per tugas · maks 6 tugas)"]
    List -->|"Drag horizontal baris"| List
    List -->|"Tap baris"| Toggle["Toggle 0% / 100% (coret saat selesai)"]
    List -->|"Add a task"| CheckMax{"Jumlah < 6?"}
    CheckMax -->|"Tidak"| MaxErr["Inline error: Finish or remove a task first"]
    CheckMax -->|"Ya"| AddEd["Editor Modal: New task"]
    AddEd -->|"Add"| List
    List -->|"Hold baris"| TaskSheet["Sheet: Rename · Delete (Undo 5s)"]
    TaskSheet -->|"Rename"| RenEd["Editor Modal: Rename task"]
    TaskSheet -->|"Delete"| DelT["Pindah ke Trash · status inline"]
    List -->|"Clear done (Trash)"| ClearDel["Pindah tugas selesai ke Trash · status inline"]
```

### Ringkasan Alur Tasks

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Hero & Progress** | Buka app | Menampilkan jumlah tugas `< 100%` dan rata-rata progres harian | Bar selesai (100%) meredup (`34`) dengan teks dicoret |
| **Add Task** | Tombol `Add a task` | Dibatasi maksimal 6 tugas agar tetap satu layar fokus | Lewat batas memicu inline error pada form tugas |
| **Hold & Clear Done** | Hold baris / tombol Trash | `Rename` lewat editor; `Delete` & `Clear done` selalu bisa di-Undo | Tombol Trash hanya muncul jika ada tugas 100% |

---

## 4. Notes

Tampilan utama memakai **treemap**: semakin panjang isi catatan, semakin luas dan terang petaknya.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> Grid["Notes Treemap (Luas & warna = panjang karakter)"]
    Grid -->|"Tidak ada catatan"| EmptyN["StateView: No notes yet"]
    Grid -->|"Search ikon Deck"| Search["Search Everything"]

    Grid -->|"New note / ketuk petak"| Editor["Note Editor (Level panjang / 500 · KADAR Keyboard)"]
    Editor -->|"Done / Back saat kosong"| Discard["Auto-discard catatan kosong"]
    Editor -->|"Share"| ShareSheet["Share Sheet"]
    Editor -->|"Delete"| DelUndo["Pindah catatan ke Trash · status inline"]
    Editor -->|"Done / Back"| Grid

    Grid -->|"Hold petak"| NoteSheet["Sheet: Share · Copy text · Delete (Undo 5s)"]
    NoteSheet -->|"Copy text"| Clip["Simpan ke Clipboard · status inline Copied"]
    NoteSheet -->|"Delete"| DelUndo
```

### Ringkasan Alur Notes

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Treemap** | Buka app | Luas proporsional `sqrt(len+12) * (len+60)` | Maksimum visual kadar editor = 500 karakter |
| **Editor** | Ketuk catatan / `New note` | Baris bawah layar menyembunyikan Deck saat keyboard aktif | Catatan yang ditutup dalam keadaan kosong dibuang otomatis |
| **Hold Menu** | Tahan petak catatan | `Share`, `Copy text` (masuk Clipboard), `Delete` (Undo 5 detik) | Pencarian diarahkan ke **Search Everything** |

---

## 5. Weather

Lengkung suhu 24 jam di tengah dapat ditarik ke kiri/kanan untuk memeriksa cuaca dan peluang hujan per jam, diikuti prakiraan 4 hari di bagian bawah.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> State{"Status jaringan & data"}
    State -->|"Memuat"| Loading["StateView Loading: Getting the weather"]
    State -->|"Offline + data lama"| Stale["StateView Failed: from X hours ago · Try again"]
    State -->|"Siap"| Main["Weather (Temp besar · Lengkung 24h · Batang hujan · 4-day forecast)"]

    Main -->|"Drag horizontal kurva"| Main
    Main -->|"Refresh"| Loading
    Loading -->|"Selesai"| Main
    Main -->|"City picker"| CitySheet["Sheet: Pilih kota · Add a city"]
    CitySheet -->|"Add a city"| CityEd["Editor Modal: Add a city"]
    CityEd -->|"Add"| Main
```

### Ringkasan Alur Weather

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **24h Curve Drag** | Tarik horizontal di layar | Garis waktu & angka suhu bergerak mulus; latar berubah antara siang/malam | Batang hujan vertikal di dalam grafik |
| **City Picker** | Tombol lokasi kanan atas | Memilih dari daftar kota tersimpan atau `Add a city` lewat `editor` | Data HTML diberi keterangan contoh hingga jaringan terhubung |
| **Loading & Offline** | Refresh / gagal jaringan | `stateView` memuat (1400 ms di demo) atau gagal menyebut umur data lama | Tombol `Try again` memicu muat ulang |

---

## 6. Water

Seluruh layar adalah permukaan air bergelombang yang melambangkan jumlah gelas harian terhadap target.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> Water["Water (Wave level vertikal · Angka besar · liter tercapai)"]
    Water -->|"Drag permukaan vertikal"| Water
    Water -->|"Add a cup (+1) / Remove (-1)"| Water
    Water -->|"Goal X (kanan atas)"| GoalSheet["Sheet Daily goal: 6 · 8 · 10 · 12 cups"]
    GoalSheet -->|"Pilih target"| Water
```

### Ringkasan Alur Water

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Wave Level** | Tarik vertikal / `+1` / `-1` | Ombak bergerak pelan (`wave(t)`), 1 gelas = 0,25 liter | Tinggi penuh dibatasi 82% layar agar angka dan judul tetap lega |
| **Daily Goal Sheet** | Tombol `Goal` kanan atas | Pilihan cepat: `6`, `8`, `10`, `12` cups | Nilai gelas otomatis dijepit (`min`) jika target baru lebih kecil |

---

## 7. Calculator

Kalkulator langsung menghitung sambil mengetik, tanpa perlu menunggu tombol `=`.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> Calc["Calculator (2-row tape · Ekspresi aktif · Hasil langsung besar)"]
    Calc -->|"Ketuk angka / operator"| Calc
    Calc -->|"Ketuk '=' "| PushTape["Simpan ke pita 2 baris · hasil jadi ekspresi baru"]
    PushTape --> Calc
    Calc -->|"Ketuk baris pita lama"| Reuse["Pakai ulang hasil ke ekspresi aktif"]
    Reuse --> Calc
    Calc -->|"Clear / Backspace"| Calc
```

### Ringkasan Alur Calculator

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Live Result** | Setiap ketukan tombol | Ukuran font hasil mengecil otomatis jika > 6 atau > 9 digit | Ekspresi tidak valid menampilkan `Error` |
| **Reusable Tape** | Ketuk salah satu dari 2 baris atas | Memasukkan kembali angka hasil sebelumnya | Tombol `C` menghapus seluruh ekspresi, `⌫` menghapus 1 karakter |

---

## 8. Compass

Menampilkan sudut derajat besar, pita arah mata angin horizontal yang dapat digeser, serta indikator waterpas (*bubble level*) di bawahnya.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> CheckSensor{"Sensor magnetometer?"}
    CheckSensor -->|"Tidak tersedia"| Degraded["StateView: Compass unavailable (no magnetometer)"]
    CheckSensor -->|"Tersedia"| Compass["Compass (Derajat besar · Pita arah N-NE-E-... · Bubble level)"]
    Compass -->|"Drag horizontal / rotasi HP"| Compass
```

### Ringkasan Alur Compass

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Heading Tape & Level** | Rotasi sensor / drag di demo | Pita bergeser real-time; penanda tengah tetap diam | Di bawah pita ada indikator waterpas (`Lying flat`) |
| **No-Magnetometer State** | Sensor tidak ada | Tampilkan `stateView` jujur tanpa angka palsu | Di HTML berlabel `Sample heading, drag to turn` |
