//! State terpusat untuk MINI OS (Fluent 2 Tiles).

use mini_ui_kit::components::EditOp;

use super::pin::PinHash;
use mini_ui_kit::{FluentAccent, IconMode, MiniIcon, SpeedMode, StrokeWeight, UiConfig, WallpaperStyle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiniAppId {
    Browser,
    Calculator,
    Calendar,
    Camera,
    Clock,
    Files,
    Health,
    Mail,
    Media,
    Messages,
    Notes,
    Phone,
    Photos,
    Settings,
    Tasks,
    Weather,
    // OS System Apps
    Android,
    Windows,
    Terminal,
    SystemInfo,
    Benchmark,
    /// Daftar kontak; tampil sebagai app sendiri, isinya tab Contacts di Phone.
    Contacts,
    /// Tidak ada di All apps, sama seperti prototype; dibuka lewat Search.
    Recorder,
    Compass,
}

impl MiniAppId {
    pub const ALL_SORTED: &'static [MiniAppId] = &[
        Self::Android, Self::Browser, Self::Calculator,
        Self::Calendar, Self::Camera, Self::Clock, Self::Contacts, Self::Files,
        Self::Health, Self::Media,
        Self::Notes, Self::Phone, Self::Photos, Self::Settings,
        Self::SystemInfo, Self::Tasks, Self::Terminal, Self::Weather,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Browser => "Browser", Self::Calculator => "Calculator", Self::Calendar => "Calendar",
            Self::Camera => "Camera", Self::Clock => "Clock", Self::Files => "Files",
            Self::Health => "Water", Self::Mail => "Mail", Self::Media => "Music",
            Self::Messages => "Messages", Self::Notes => "Notes", Self::Phone => "Phone",
            Self::Photos => "Photos", Self::Settings => "Settings", Self::Tasks => "Tasks",
            Self::Weather => "Weather", Self::Android => "Android Apps", Self::Windows => "Windows (.exe)",
            Self::Terminal => "Terminal", Self::SystemInfo => "Memory", Self::Benchmark => "3D Benchmark",
            Self::Contacts => "Contacts", Self::Recorder => "Recorder", Self::Compass => "Compass",
        }
    }

    pub fn icon(self) -> MiniIcon {
        match self {
            Self::Browser => MiniIcon::Browser, Self::Calculator => MiniIcon::Calculator,
            Self::Calendar => MiniIcon::Calendar, Self::Camera => MiniIcon::Camera,
            Self::Clock => MiniIcon::Clock, Self::Files => MiniIcon::Files,
            Self::Health => MiniIcon::Water, Self::Mail => MiniIcon::Mail,
            Self::Media => MiniIcon::Media, Self::Messages => MiniIcon::Messages,
            Self::Notes => MiniIcon::Notes, Self::Phone => MiniIcon::Phone,
            Self::Photos => MiniIcon::Photos, Self::Settings => MiniIcon::Settings,
            Self::Tasks => MiniIcon::Tasks, Self::Weather => MiniIcon::Weather,
            Self::Android => MiniIcon::Android, Self::Windows => MiniIcon::Windows,
            Self::Terminal => MiniIcon::Terminal, Self::SystemInfo => MiniIcon::Memory,
            Self::Benchmark => MiniIcon::Cpu, Self::Contacts => MiniIcon::Users,
            Self::Recorder => MiniIcon::Record, Self::Compass => MiniIcon::Compass,
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Settings => "Network, display & system",
            Self::Phone => "Dialpad, recents & contacts",
            Self::Messages => "Conversations & live tile reply",
            Self::Mail => "Focused inbox & drafts",
            Self::Calendar => "Month view & date ranges",
            Self::Clock => "Timer, stopwatch & alarms",
            Self::Weather => "Forecast",
            Self::Media => "Music player",
            Self::Camera => "Take photos",
            Self::Photos => "Your pictures",
            Self::Notes => "Quick notes",
            Self::Tasks => "To-do list",
            Self::Files => "Browse your storage",
            Self::Calculator => "Basic math",
            Self::Browser => "Opens your Android browser",
            Self::Health => "Water intake",
            Self::Android => "Apps running in DockDroid",
            Self::Windows => "Windows EXE compatibility",
            Self::Terminal => "Command line",
            Self::SystemInfo => "Memory and hardware",
            Self::Benchmark => "60 FPS render benchmark",
            Self::Contacts => "Names and numbers",
            Self::Recorder => "Voice recordings",
            Self::Compass => "Which way you face",
        }
    }

    pub fn first_letter(self) -> char {
        self.title().chars().next().unwrap_or('A').to_ascii_uppercase()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileSize {
    S1x1,
    S2x1,
    S2x2,
    S4x2,
}

impl TileSize {
    pub fn next(self) -> Self {
        match self {
            Self::S1x1 => Self::S2x1,
            Self::S2x1 => Self::S2x2,
            Self::S2x2 => Self::S4x2,
            Self::S4x2 => Self::S1x1,
        }
    }

    pub fn span(self) -> (i32, i32) {
        match self {
            Self::S1x1 => (1, 1),
            Self::S2x1 => (2, 1),
            Self::S2x2 => (2, 2),
            Self::S4x2 => (4, 2),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TileItem {
    pub app: MiniAppId,
    pub size: TileSize,
}

/// Susunan Start mockup (`TILES`).
pub fn default_tiles() -> Vec<TileItem> {
    use MiniAppId as M;
    use TileSize::*;
    [
        (M::Clock, S2x2), (M::Files, S2x2), (M::Weather, S4x2), (M::Phone, S2x1), (M::SystemInfo, S2x1),
        (M::Calendar, S2x1), (M::Health, S1x1), (M::Calculator, S1x1), (M::Photos, S2x2), (M::Tasks, S2x1),
        (M::Notes, S1x1), (M::Camera, S1x1), (M::Media, S2x1), (M::Settings, S2x1), (M::Contacts, S2x1),
    ]
    .map(|(app, size)| TileItem { app, size })
    .to_vec()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsPage {
    Root,
    Wifi,
    Bluetooth,
    Connectivity,
    Display,
    Sound,
    Gestures,
    DateTime,
    Battery,
    Android,
    About,
    Security,
    Notifications,
    /// Cari pengaturan.
    Find,
    Limits,
    Saver,
    Clip,
    Backup,
    Update,
    Hardware,
    Gyro,
    Developer,
    SpeedTest,
    Network,
    MobileNetwork,
    VpnDns,
    ConnectedDevices,
    UsbDevices,
    AppsHub,
    AllApps,
    AppInfo,
    DefaultApps,
    Storage,
    Memory,
    WallpaperStyle,
    SecurityPrivacy,
    Permissions,
    System,
    Languages,
    ResetOptions,
}

impl SettingsPage {
    /// Digambar layarnya sendiri, bukan `ui/halaman.html`.
    pub fn sendiri(self) -> bool {
        matches!(
            self,
            Self::Root
                | Self::Battery
                | Self::Limits
                | Self::Saver
                | Self::Clip
                | Self::Backup
                | Self::Update
                | Self::Hardware
                | Self::Gyro
                | Self::SpeedTest
        )
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Root => "Settings",
            Self::Wifi => "Wi-Fi",
            Self::Bluetooth => "Bluetooth",
            Self::Connectivity => "Connectivity",
            Self::Display => "Display",
            Self::Sound => "Sound",
            Self::Gestures => "Gestures",
            Self::DateTime => "Date and time",
            Self::Battery => "Battery",
            Self::Android => "Android apps",
            Self::About => "About",
            Self::Security => "Lock and PIN",
            Self::Notifications => "Notifications",
            Self::Find => "Find a setting",
            Self::Limits => "Screen time",
            Self::Saver => "Keep free",
            Self::Clip => "Clipboard",
            Self::Backup => "Backup",
            Self::Update => "System update",
            Self::Hardware => "Hardware",
            Self::Gyro => "Gyro Live",
            Self::Developer => "Developer & hardware",
            Self::SpeedTest => "Speed Test",
            Self::Network => "Network & internet",
            Self::MobileNetwork => "Mobile network & hotspot",
            Self::VpnDns => "VPN & Private DNS",
            Self::ConnectedDevices => "Connected devices",
            Self::UsbDevices => "USB & pairing",
            Self::AppsHub => "Apps",
            Self::AllApps => "All apps",
            Self::AppInfo => "App info",
            Self::DefaultApps => "Default apps",
            Self::Storage => "Storage",
            Self::Memory => "Memory",
            Self::WallpaperStyle => "Wallpaper & style",
            Self::SecurityPrivacy => "Security & privacy",
            Self::Permissions => "Permissions",
            Self::System => "System",
            Self::Languages => "Languages & keyboard",
            Self::ResetOptions => "Reset options",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// Kolom `os.formulir` yang sedang diketik.
    Isian,
    /// Kolom `os.ketik` milik layar yang sedang tampil.
    Ketik,
    Search,
    Terminal,
    Note,
    NewTask,
    /// Input teks eksternal untuk aplikasi Android (diteruskan ke `wl_keyboard`).
    AndroidIme,
}

// alamat fungsi hanya dibandingkan untuk mengenali tombol yang sama di satu frame
#[allow(unpredictable_function_pointer_comparisons)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiniAction {
    /// Tombol layar Kadar bernama, untuk layar yang disentuh lewat gesture lama.
    Layar(&'static str, super::kadar::Aksi),
    OpenApp(MiniAppId),
    NavBack,
    GoHome,
    ShowApps(bool),
    EnterEdit,
    ExitEdit,
    TileUnpin(usize),
    TileResize(usize),
    TileMoveUp(usize),
    TileMoveDown(usize),
    Lock,
    Unlock,
    ToggleQs,
    ToggleReach,
    ToggleThumbMap,
    CloseOverlays,
    HideToast,
    OpenJumpGrid,
    JumpToLetter(char),
    // Task View
    TaskOpen(usize),
    TaskClose(usize),
    TaskCloseAll,
    // Tema
    ToggleTheme,
    ToggleTileStyle,
    SetAccent(FluentAccent),
    SetWallpaper(WallpaperStyle),
    SetIconMode(IconMode),
    SetStroke(StrokeWeight),
    ToggleSpeed,
    // Sistem
    ToggleWifi,
    ToggleBt,
    ToggleFocus,
    ToggleAirplane,
    ToggleFlashlight,
    ToggleMute,
    ToggleClock24,
    SetTz(i32),
    SetTimeout(u32),
    SetTextScale(u16),
    ToggleBoldText,
    ToggleWideSpacing,
    ToggleHighContrast,
    ModalConfirm,
    ModalClose,
    /// Tombol prototype yang backend-nya belum ada.
    Belum(&'static str),
    /// Simpan angka ke kv `opsi.<kunci>`.
    Opsi(&'static str, u32),
    /// Pekerjaan kecil milik satu layar.
    Fungsi(fn(&mut super::MiniOs, u32), u32),
    /// Tombol hapus di lembar; bekerja sesudah ditahan 800 ms.
    TahanHapus,
    /// Ketukan pada badan lembar: tidak melakukan apa-apa.
    Diam,
    ModalItem(usize),
    Pin(MiniAppId),
    Unpin(MiniAppId),
    Undo,
    WifiForget,
    PinSet,
    PinRemove,
    ClearNotes,
    Edit(EditOp),
    ViewPicture(usize),
    CloseViewer,
    ToggleSection(u8),
    Screen(ScreenAct),
    ToggleQuiet,
    RangeMode,
    PlacesDrawer,
    GoFolder(u8),
    ChartTip(usize),
    Settings(SettingsPage),
    WifiScan,
    WifiPick(usize),
    WifiDisconnect,
    BtScan,
    BtPick(usize),
    BtConnect(usize),
    BtDisconnect(usize),
    BtRemove(usize),
    Focus(Field),
    TermRun(u8),
    TermStop,
    TermClear,
    ResetSettings,
    Reboot,
    Poweroff,
    // Aplikasi
    SetPivot(usize),
    AndroidLaunch(usize),
    AndroidToggle,
    AndroidCycleRam,
    AndroidRefresh,
    FilesOpen(usize),
    FilesUp,
    /// 0 = besar, 1 = nama, 2 = jenis.
    FilesSort(u8),
    MediaToggle,
    MediaPrev,
    MediaNext,
    TaskToggle(usize),
    HealthSteps,
    WeatherNextCity,
    WeatherToggleUnit,
    PhoneKey(char),
    PhoneDelete,
    PhoneCall,
    PhoneRedial(usize),
}

#[derive(Debug, Clone)]
pub struct TaskEntry {
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Clone)]
pub struct MiniPrefs {
    /// Data layar yang tersimpan, per kunci `<layar>.<nama>`; layar baru tidak perlu field sendiri.
    pub kv: std::collections::BTreeMap<String, String>,
    pub ui: UiConfig,
    pub icon_mode: IconMode,
    pub stroke: StrokeWeight,
    pub speed: SpeedMode,
    pub brightness: i32,
    pub volume: i32,
    pub muted: bool,
    pub clock_24h: bool,
    /// Durasi timer terakhir, detik.
    pub timer_secs: u32,
    /// Gelas air hari ini.
    pub water: u32,
    pub tz_hours: i32,
    /// 0 = layar tidak pernah mati sendiri
    pub timeout_secs: u32,
    /// Skala teks, persen: 90, 100, atau 115.
    pub text_scale: u16,
    pub bold_text: bool,
    pub wide_spacing: bool,
    pub lock_pin: Option<PinHash>,
    pub alarms: [Option<Alarm>; 4],
    /// Kontak lokal: (nama, nomor), urut nama.
    pub contacts: Vec<(String, String)>,
    /// Izin kamera; `None` = belum ditanya.
    pub camera: Option<bool>,
    pub setup_done: bool,
    /// Jam tenang (mulai, selesai) 0..24: kartu notifikasi melayang tidak muncul.
    pub quiet: Option<(u8, u8)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alarm {
    pub hour: u8,
    pub minute: u8,
    pub on: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenAct {
    Month(i8),
    Day(u8),
    AllowCamera,
    /// Izin kamera hanya sampai app ditutup.
    AllowCameraOnce,
    DenyCamera,
    AskCamera,
    ShareNote,
    ShareCopy,
    ShareTask,
    /// Isi berkas yang sedang dilihat di Files masuk ke catatan.
    NoteFromFile,
}

impl Default for MiniPrefs {
    fn default() -> Self {
        Self {
            kv: Default::default(),
            ui: UiConfig::default(),
            icon_mode: IconMode::Duotone,
            stroke: StrokeWeight::Regular150,
            speed: SpeedMode::Normal,
            brightness: 100,
            volume: 65,
            muted: false,
            clock_24h: true,
            timer_secs: 60,
            water: 0,
            tz_hours: 7,
            timeout_secs: 0,
            text_scale: 100,
            bold_text: false,
            wide_spacing: false,
            lock_pin: None,
            alarms: [None; 4],
            contacts: Vec::new(),
            camera: None,
            setup_done: true,
            quiet: None,
        }
    }
}

pub const WEATHER_CITIES: &[(&str, i32, &str)] = &[
    ("Banda Aceh", 28, "Partly Cloudy"),
    ("Jakarta", 31, "Sunny"),
    ("Tokyo", 14, "Clear Sky"),
    ("Seattle", 10, "Light Rain"),
];

pub const TRACKS: &[(&str, &str)] = &[
    ("Bloom Horizon", "Fluent Synth"),
    ("Mica Drift", "WinUI Ambient"),
    ("Turnstile 26", "Redmond Audio"),
    ("Glass Echoes", "Seattle Lo-Fi"),
];

