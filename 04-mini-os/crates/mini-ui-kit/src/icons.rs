//! Unified 24x24 Monochrome & Duotone Vector Icon Registry (tanpa emoji; gambarnya di `icon_art`).
//! Gaya Line, Duotone, dan Fill dengan tiga ketebalan garis.

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree};

use crate::icon_art::{art_of, Art};
use crate::painter::UiPainter;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconMode {
    Mono,
    Duotone,
    Fill,
}

impl IconMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Mono => Self::Duotone,
            Self::Duotone => Self::Fill,
            Self::Fill => Self::Mono,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mono => "Mono",
            Self::Duotone => "Duotone",
            Self::Fill => "Fill",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrokeWeight {
    Thin125,
    Regular150,
    Medium175,
}

impl StrokeWeight {
    pub const ALL: [StrokeWeight; 3] = [Self::Thin125, Self::Regular150, Self::Medium175];

    pub fn px(self) -> f32 {
        match self {
            Self::Thin125 => 1.25,
            Self::Regular150 => 1.5,
            Self::Medium175 => 1.75,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Thin125 => "1.25px",
            Self::Regular150 => "1.5px",
            Self::Medium175 => "1.75px",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MiniIcon {
    Phone,
    Messages,
    Mail,
    Calendar,
    Clock,
    Weather,
    Media,
    Camera,
    Photos,
    Notes,
    Tasks,
    Files,
    Calculator,
    Browser,
    Health,
    Settings,
    Wifi,
    Signal,
    Battery,
    Bluetooth,
    Moon,
    Sun,
    Volume,
    Lock,
    Search,
    Back,
    Grid,
    Layers,
    Plus,
    Check,
    Close,
    Trash,
    Send,
    Play,
    Pause,
    Next,
    Prev,
    Pin,
    Resize,
    Up,
    Down,
    Right,
    Eye,
    Edit,
    Shutter,
    Star,
    Refresh,
    Water,
    FolderPlus,
    Mic,
    Reply,
    Bookmark,
    Sliders,
    Hand,
    // OS-specific system icons
    Android,
    Windows,
    Terminal,
    Cpu,
    Left,
    Home,
    Power,
    Restart,
    Unlock,
    Flashlight,
    Airplane,
    Rotate,
    Location,
    BatteryCharging,
    Share,
    Copy,
    Paste,
    Cut,
    Download,
    Upload,
    Filter,
    Minus,
    More,
    Menu,
    Info,
    Warning,
    Bell,
    BellOff,
    Alarm,
    EyeOff,
    Folder,
    File,
    Heart,
    User,
    Contacts,
    Keyboard,
    Forward,
    MoreVertical,
    List,
    Sort,
    ChevronsUp,
    ChevronsDown,
    Expand,
    Collapse,
    ExternalLink,
    DragHandle,
    AppsSwitcher,
    Sleep,
    Shield,
    Key,
    Fingerprint,
    FaceId,
    BatteryLow,
    BatteryFull,
    BatterySaver,
    Plug,
    Usb,
    Memory,
    Storage,
    SdCard,
    Thermometer,
    Update,
    DownloadSystem,
    Bug,
    WifiOff,
    Wifi1,
    Wifi2,
    WifiLock,
    SignalOff,
    Sim,
    BluetoothOff,
    BluetoothConnected,
    Hotspot,
    Nfc,
    Ethernet,
    Vpn,
    Cast,
    Sync,
    SyncOff,
    Cloud,
    CloudOff,
    CloudUpload,
    CloudDownload,
    QrCode,
    VolumeLow,
    VolumeOff,
    Vibrate,
    Silent,
    MicOff,
    Headphones,
    Speaker,
    BrightnessAuto,
    RotateLock,
    Focus,
    BatterySaverMode,
    Contrast,
    TextSize,
    Palette,
    Wallpaper,
    BellRing,
    Error,
    Success,
    Help,
    Question,
    Timer,
    Stopwatch,
    Hourglass,
    Loader,
    Undo,
    Redo,
    Save,
    ReplyAll,
    ForwardMessage,
    Link,
    Unlink,
    Attach,
    Archive,
    Unarchive,
    PinOff,
    StarOff,
    Flag,
    ZoomIn,
    ZoomOut,
    Crop,
    Move,
    SelectAll,
    Print,
    Scan,
    FolderOpen,
    FilePlus,
    FileText,
    FileImage,
    FileAudio,
    FileVideo,
    FileZip,
    FileCode,
    FilePdf,
    Drive,
    PhoneIncoming,
    PhoneOutgoing,
    PhoneMissed,
    PhoneOff,
    Dialpad,
    ChatDots,
    MailOpen,
    Inbox,
    UserPlus,
    Users,
    Video,
    VideoOff,
    AtSign,
    Stop,
    Rewind,
    FastForward,
    Shuffle,
    Repeat,
    RepeatOne,
    Record,
    Playlist,
    Album,
    Radio,
    Podcast,
    CameraOff,
    CameraSwitch,
    Flash,
    FlashOff,
    ImagePlus,
    Film,
    Fullscreen,
    FullscreenExit,
    PictureInPicture,
    CalendarPlus,
    Globe,
    Store,
    Wallet,
    Maps,
    Compass,
    Navigation,
    Backspace,
    Shift,
    Enter,
    Emoji,
    Clipboard,
    Book,
    Gamepad,
    Translate,
    CloudSun,
    Cloudy,
    Rain,
    Drizzle,
    Thunderstorm,
    Snow,
    Fog,
    Wind,
    Sunrise,
    Sunset,
    MoonStars,
    Umbrella,
    Steps,
    Flame,
    HeartPulse,
    Bed,
    Dumbbell,
    Bike,
    Run,
    Toggle,
    LayoutGrid,
    Sidebar,
    Table,
    ChartBar,
    ChartLine,
    ChartPie,
    Code,
    Command,
    Touch,
    Swipe,
    Accessibility,
    Language,
    Mouse,
    Gift,
    Cart,
    CreditCard,
    Tag,
    CalendarClock,
}

impl MiniIcon {
    pub const ALL: &'static [MiniIcon] = &[
        Self::Phone, Self::Messages, Self::Mail, Self::Calendar,
        Self::Clock, Self::Weather, Self::Media, Self::Camera,
        Self::Photos, Self::Notes, Self::Tasks, Self::Files,
        Self::Calculator, Self::Browser, Self::Health, Self::Settings,
        Self::Wifi, Self::Signal, Self::Battery, Self::Bluetooth,
        Self::Moon, Self::Sun, Self::Volume, Self::Lock,
        Self::Search, Self::Back, Self::Grid, Self::Layers,
        Self::Plus, Self::Check, Self::Close, Self::Trash,
        Self::Send, Self::Play, Self::Pause, Self::Next,
        Self::Prev, Self::Pin, Self::Resize, Self::Up,
        Self::Down, Self::Right, Self::Eye, Self::Edit,
        Self::Shutter, Self::Star, Self::Refresh, Self::Water,
        Self::FolderPlus, Self::Mic, Self::Reply, Self::Bookmark,
        Self::Sliders, Self::Hand, Self::Android, Self::Windows,
        Self::Terminal, Self::Cpu,
        Self::Left, Self::Home, Self::Power, Self::Restart,
        Self::Unlock, Self::Flashlight, Self::Airplane, Self::Rotate,
        Self::Location, Self::BatteryCharging, Self::Share, Self::Copy,
        Self::Paste, Self::Cut, Self::Download, Self::Upload,
        Self::Filter, Self::Minus, Self::More, Self::Menu,
        Self::Info, Self::Warning, Self::Bell, Self::BellOff,
        Self::Alarm, Self::EyeOff, Self::Folder, Self::File,
        Self::Heart, Self::User, Self::Contacts, Self::Keyboard,
        Self::Forward, Self::MoreVertical, Self::List, Self::Sort,
        Self::ChevronsUp, Self::ChevronsDown, Self::Expand, Self::Collapse,
        Self::ExternalLink, Self::DragHandle, Self::AppsSwitcher, Self::Sleep,
        Self::Shield, Self::Key, Self::Fingerprint, Self::FaceId,
        Self::BatteryLow, Self::BatteryFull, Self::BatterySaver, Self::Plug,
        Self::Usb, Self::Memory, Self::Storage, Self::SdCard,
        Self::Thermometer, Self::Update, Self::DownloadSystem, Self::Bug,
        Self::WifiOff, Self::Wifi1, Self::Wifi2, Self::WifiLock,
        Self::SignalOff, Self::Sim, Self::BluetoothOff, Self::BluetoothConnected,
        Self::Hotspot, Self::Nfc, Self::Ethernet, Self::Vpn,
        Self::Cast, Self::Sync, Self::SyncOff, Self::Cloud,
        Self::CloudOff, Self::CloudUpload, Self::CloudDownload, Self::QrCode,
        Self::VolumeLow, Self::VolumeOff, Self::Vibrate, Self::Silent,
        Self::MicOff, Self::Headphones, Self::Speaker, Self::BrightnessAuto,
        Self::RotateLock, Self::Focus, Self::BatterySaverMode, Self::Contrast,
        Self::TextSize, Self::Palette, Self::Wallpaper, Self::BellRing,
        Self::Error, Self::Success, Self::Help, Self::Question,
        Self::Timer, Self::Stopwatch, Self::Hourglass, Self::Loader,
        Self::Undo, Self::Redo, Self::Save, Self::ReplyAll,
        Self::ForwardMessage, Self::Link, Self::Unlink, Self::Attach,
        Self::Archive, Self::Unarchive, Self::PinOff, Self::StarOff,
        Self::Flag, Self::ZoomIn, Self::ZoomOut, Self::Crop,
        Self::Move, Self::SelectAll, Self::Print, Self::Scan,
        Self::FolderOpen, Self::FilePlus, Self::FileText, Self::FileImage,
        Self::FileAudio, Self::FileVideo, Self::FileZip, Self::FileCode,
        Self::FilePdf, Self::Drive, Self::PhoneIncoming, Self::PhoneOutgoing,
        Self::PhoneMissed, Self::PhoneOff, Self::Dialpad, Self::ChatDots,
        Self::MailOpen, Self::Inbox, Self::UserPlus, Self::Users,
        Self::Video, Self::VideoOff, Self::AtSign, Self::Stop,
        Self::Rewind, Self::FastForward, Self::Shuffle, Self::Repeat,
        Self::RepeatOne, Self::Record, Self::Playlist, Self::Album,
        Self::Radio, Self::Podcast, Self::CameraOff, Self::CameraSwitch,
        Self::Flash, Self::FlashOff, Self::ImagePlus, Self::Film,
        Self::Fullscreen, Self::FullscreenExit, Self::PictureInPicture, Self::CalendarPlus,
        Self::Globe, Self::Store, Self::Wallet, Self::Maps,
        Self::Compass, Self::Navigation, Self::Backspace, Self::Shift,
        Self::Enter, Self::Emoji, Self::Clipboard, Self::Book,
        Self::Gamepad, Self::Translate,
        Self::CloudSun, Self::Cloudy, Self::Rain, Self::Drizzle,
        Self::Thunderstorm, Self::Snow, Self::Fog, Self::Wind,
        Self::Sunrise, Self::Sunset, Self::MoonStars, Self::Umbrella,
        Self::Steps, Self::Flame, Self::HeartPulse, Self::Bed,
        Self::Dumbbell, Self::Bike, Self::Run, Self::Toggle,
        Self::LayoutGrid, Self::Sidebar, Self::Table, Self::ChartBar,
        Self::ChartLine, Self::ChartPie, Self::Code, Self::Command,
        Self::Touch, Self::Swipe, Self::Accessibility, Self::Language,
        Self::Mouse, Self::Gift, Self::Cart, Self::CreditCard,
        Self::Tag, Self::CalendarClock,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Phone => "phone", Self::Messages => "messages", Self::Mail => "mail",
            Self::Calendar => "calendar", Self::Clock => "clock", Self::Weather => "weather",
            Self::Media => "media", Self::Camera => "camera", Self::Photos => "photos",
            Self::Notes => "notes", Self::Tasks => "tasks", Self::Files => "files",
            Self::Calculator => "calc", Self::Browser => "browser", Self::Health => "health",
            Self::Settings => "settings", Self::Wifi => "wifi", Self::Signal => "signal",
            Self::Battery => "battery", Self::Bluetooth => "bt", Self::Moon => "moon",
            Self::Sun => "sun", Self::Volume => "volume", Self::Lock => "lock",
            Self::Search => "search", Self::Back => "back", Self::Grid => "grid",
            Self::Layers => "layers", Self::Plus => "plus", Self::Check => "check",
            Self::Close => "close", Self::Trash => "trash", Self::Send => "send",
            Self::Play => "play", Self::Pause => "pause", Self::Next => "next",
            Self::Prev => "prev", Self::Pin => "pin", Self::Resize => "resize",
            Self::Up => "up", Self::Down => "down", Self::Right => "right",
            Self::Eye => "eye", Self::Edit => "edit", Self::Shutter => "shutter",
            Self::Star => "star", Self::Refresh => "refresh", Self::Water => "water",
            Self::FolderPlus => "folder+", Self::Mic => "mic", Self::Reply => "reply",
            Self::Bookmark => "mark", Self::Sliders => "sliders", Self::Hand => "hand",
            Self::Android => "android", Self::Windows => "windows", Self::Terminal => "term",
            Self::Cpu => "cpu",
            Self::Left => "left",
            Self::Home => "home",
            Self::Power => "power",
            Self::Restart => "restart",
            Self::Unlock => "unlock",
            Self::Flashlight => "flashlight",
            Self::Airplane => "airplane",
            Self::Rotate => "rotate",
            Self::Location => "location",
            Self::BatteryCharging => "battery-charging",
            Self::Share => "share",
            Self::Copy => "copy",
            Self::Paste => "paste",
            Self::Cut => "cut",
            Self::Download => "download",
            Self::Upload => "upload",
            Self::Filter => "filter",
            Self::Minus => "minus",
            Self::More => "more",
            Self::Menu => "menu",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Bell => "bell",
            Self::BellOff => "bell-off",
            Self::Alarm => "alarm",
            Self::EyeOff => "eye-off",
            Self::Folder => "folder",
            Self::File => "file",
            Self::Heart => "heart",
            Self::User => "user",
            Self::Contacts => "contacts",
            Self::Keyboard => "keyboard",
            Self::Forward => "forward",
            Self::MoreVertical => "more-vertical",
            Self::List => "list",
            Self::Sort => "sort",
            Self::ChevronsUp => "chevrons-up",
            Self::ChevronsDown => "chevrons-down",
            Self::Expand => "expand",
            Self::Collapse => "collapse",
            Self::ExternalLink => "external-link",
            Self::DragHandle => "drag-handle",
            Self::AppsSwitcher => "apps-switcher",
            Self::Sleep => "sleep",
            Self::Shield => "shield",
            Self::Key => "key",
            Self::Fingerprint => "fingerprint",
            Self::FaceId => "face-id",
            Self::BatteryLow => "battery-low",
            Self::BatteryFull => "battery-full",
            Self::BatterySaver => "battery-saver",
            Self::Plug => "plug",
            Self::Usb => "usb",
            Self::Memory => "memory",
            Self::Storage => "storage",
            Self::SdCard => "sd-card",
            Self::Thermometer => "thermometer",
            Self::Update => "update",
            Self::DownloadSystem => "download-system",
            Self::Bug => "bug",
            Self::WifiOff => "wifi-off",
            Self::Wifi1 => "wifi-1",
            Self::Wifi2 => "wifi-2",
            Self::WifiLock => "wifi-lock",
            Self::SignalOff => "signal-off",
            Self::Sim => "sim",
            Self::BluetoothOff => "bluetooth-off",
            Self::BluetoothConnected => "bluetooth-connected",
            Self::Hotspot => "hotspot",
            Self::Nfc => "nfc",
            Self::Ethernet => "ethernet",
            Self::Vpn => "vpn",
            Self::Cast => "cast",
            Self::Sync => "sync",
            Self::SyncOff => "sync-off",
            Self::Cloud => "cloud",
            Self::CloudOff => "cloud-off",
            Self::CloudUpload => "cloud-upload",
            Self::CloudDownload => "cloud-download",
            Self::QrCode => "qr-code",
            Self::VolumeLow => "volume-low",
            Self::VolumeOff => "volume-off",
            Self::Vibrate => "vibrate",
            Self::Silent => "silent",
            Self::MicOff => "mic-off",
            Self::Headphones => "headphones",
            Self::Speaker => "speaker",
            Self::BrightnessAuto => "brightness-auto",
            Self::RotateLock => "rotate-lock",
            Self::Focus => "focus",
            Self::BatterySaverMode => "battery-saver-mode",
            Self::Contrast => "contrast",
            Self::TextSize => "text-size",
            Self::Palette => "palette",
            Self::Wallpaper => "wallpaper",
            Self::BellRing => "bell-ring",
            Self::Error => "error",
            Self::Success => "success",
            Self::Help => "help",
            Self::Question => "question",
            Self::Timer => "timer",
            Self::Stopwatch => "stopwatch",
            Self::Hourglass => "hourglass",
            Self::Loader => "loader",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::Save => "save",
            Self::ReplyAll => "reply-all",
            Self::ForwardMessage => "forward-message",
            Self::Link => "link",
            Self::Unlink => "unlink",
            Self::Attach => "attach",
            Self::Archive => "archive",
            Self::Unarchive => "unarchive",
            Self::PinOff => "pin-off",
            Self::StarOff => "star-off",
            Self::Flag => "flag",
            Self::ZoomIn => "zoom-in",
            Self::ZoomOut => "zoom-out",
            Self::Crop => "crop",
            Self::Move => "move",
            Self::SelectAll => "select-all",
            Self::Print => "print",
            Self::Scan => "scan",
            Self::FolderOpen => "folder-open",
            Self::FilePlus => "file-plus",
            Self::FileText => "file-text",
            Self::FileImage => "file-image",
            Self::FileAudio => "file-audio",
            Self::FileVideo => "file-video",
            Self::FileZip => "file-zip",
            Self::FileCode => "file-code",
            Self::FilePdf => "file-pdf",
            Self::Drive => "drive",
            Self::PhoneIncoming => "phone-incoming",
            Self::PhoneOutgoing => "phone-outgoing",
            Self::PhoneMissed => "phone-missed",
            Self::PhoneOff => "phone-off",
            Self::Dialpad => "dialpad",
            Self::ChatDots => "chat-dots",
            Self::MailOpen => "mail-open",
            Self::Inbox => "inbox",
            Self::UserPlus => "user-plus",
            Self::Users => "users",
            Self::Video => "video",
            Self::VideoOff => "video-off",
            Self::AtSign => "at-sign",
            Self::Stop => "stop",
            Self::Rewind => "rewind",
            Self::FastForward => "fast-forward",
            Self::Shuffle => "shuffle",
            Self::Repeat => "repeat",
            Self::RepeatOne => "repeat-one",
            Self::Record => "record",
            Self::Playlist => "playlist",
            Self::Album => "album",
            Self::Radio => "radio",
            Self::Podcast => "podcast",
            Self::CameraOff => "camera-off",
            Self::CameraSwitch => "camera-switch",
            Self::Flash => "flash",
            Self::FlashOff => "flash-off",
            Self::ImagePlus => "image-plus",
            Self::Film => "film",
            Self::Fullscreen => "fullscreen",
            Self::FullscreenExit => "fullscreen-exit",
            Self::PictureInPicture => "picture-in-picture",
            Self::CalendarPlus => "calendar-plus",
            Self::Globe => "globe",
            Self::Store => "store",
            Self::Wallet => "wallet",
            Self::Maps => "maps",
            Self::Compass => "compass",
            Self::Navigation => "navigation",
            Self::Backspace => "backspace",
            Self::Shift => "shift",
            Self::Enter => "enter",
            Self::Emoji => "emoji",
            Self::Clipboard => "clipboard",
            Self::Book => "book",
            Self::Gamepad => "gamepad",
            Self::Translate => "translate",
            Self::CloudSun => "cloud-sun",
            Self::Cloudy => "cloudy",
            Self::Rain => "rain",
            Self::Drizzle => "drizzle",
            Self::Thunderstorm => "thunderstorm",
            Self::Snow => "snow",
            Self::Fog => "fog",
            Self::Wind => "wind",
            Self::Sunrise => "sunrise",
            Self::Sunset => "sunset",
            Self::MoonStars => "moon-stars",
            Self::Umbrella => "umbrella",
            Self::Steps => "steps",
            Self::Flame => "flame",
            Self::HeartPulse => "heart-pulse",
            Self::Bed => "bed",
            Self::Dumbbell => "dumbbell",
            Self::Bike => "bike",
            Self::Run => "run",
            Self::Toggle => "toggle",
            Self::LayoutGrid => "layout-grid",
            Self::Sidebar => "sidebar",
            Self::Table => "table",
            Self::ChartBar => "chart-bar",
            Self::ChartLine => "chart-line",
            Self::ChartPie => "chart-pie",
            Self::Code => "code",
            Self::Command => "command",
            Self::Touch => "touch",
            Self::Swipe => "swipe",
            Self::Accessibility => "accessibility",
            Self::Language => "language",
            Self::Mouse => "mouse",
            Self::Gift => "gift",
            Self::Cart => "cart",
            Self::CreditCard => "credit-card",
            Self::Tag => "tag",
            Self::CalendarClock => "calendar-clock",
        }
    }
}

struct CachedIcon {
    size: i32,
    stroke_mask: Vec<u8>,
    fill_mask: Vec<u8>,
    solid_mask: Vec<u8>,
}

pub struct MiniIconCache {
    mode: IconMode,
    stroke: StrokeWeight,
    sizes: Vec<(u32, Vec<(MiniIcon, CachedIcon)>)>,
}

impl MiniIconCache {
    pub fn new(mode: IconMode, stroke: StrokeWeight) -> Self {
        let mut cache = Self {
            mode,
            stroke,
            sizes: Vec::new(),
        };
        cache.ensure_size(24);
        cache.ensure_size(36);
        cache.ensure_size(52);
        cache
    }

    pub fn mode(&self) -> IconMode {
        self.mode
    }

    pub fn stroke(&self) -> StrokeWeight {
        self.stroke
    }

    pub fn reconfigure(&mut self, mode: IconMode, stroke: StrokeWeight) {
        self.mode = mode;
        if self.stroke != stroke {
            self.stroke = stroke;
            let tracked: Vec<u32> = self.sizes.iter().map(|(s, _)| *s).collect();
            self.sizes.clear();
            for s in tracked {
                self.ensure_size(s);
            }
        }
    }

    fn ensure_size(&mut self, px: u32) {
        if self.sizes.iter().any(|(s, _)| *s == px) {
            return;
        }
        let sw = self.stroke.px();
        let mut items = Vec::with_capacity(MiniIcon::ALL.len());
        for &icon in MiniIcon::ALL {
            let art = art_of(icon);
            let line = format!("{}{}{}", art.body, art.detail, art.free);
            let stroke_mask = rasterize_mask(&svg(&line, sw, false), px);
            let fill_mask = if art.body.is_empty() { Vec::new() } else { rasterize_mask(&svg(art.body, 0.0, true), px) };
            let solid_mask = solid(&art, sw, px);
            items.push((
                icon,
                CachedIcon {
                    size: px as i32,
                    stroke_mask,
                    fill_mask,
                    solid_mask,
                },
            ));
        }
        self.sizes.push((px, items));
    }

    pub fn draw(&mut self, p: &mut dyn UiPainter, icon: MiniIcon, cx: i32, cy: i32, size: u32, color: u32) {
        let bucket = if size <= 26 {
            24
        } else if size <= 40 {
            36
        } else {
            52
        };
        self.draw_exact(p, icon, cx, cy, bucket, color);
    }

    /// Sama seperti `draw`, tetapi tepat pada ukuran yang diminta (tanpa pembulatan ke ember).
    pub fn draw_exact(&mut self, p: &mut dyn UiPainter, icon: MiniIcon, cx: i32, cy: i32, bucket: u32, color: u32) {
        self.ensure_size(bucket);
        if let Some((_, list)) = self.sizes.iter().find(|(s, _)| *s == bucket) {
            if let Some((_, ci)) = list.iter().find(|(k, _)| *k == icon) {
                let x = cx - ci.size / 2;
                let y = cy - ci.size / 2;
                // Nibble atas 0xE = namespace ikon agar tidak bentrok dengan key glyph di `DrawList`.
                let base_key = (0xEu64 << 60)
                    | ((icon as u64) << 32)
                    | (u64::from(bucket & 0xFFFF) << 16)
                    | (u64::from(self.stroke as u8) << 4);
                if self.mode == IconMode::Fill {
                    p.draw_alpha_mask_keyed(base_key | 2, x, y, ci.size, ci.size, &ci.solid_mask, color, 255);
                    return;
                }
                if self.mode == IconMode::Duotone && !ci.fill_mask.is_empty() {
                    p.draw_alpha_mask_keyed(base_key | 1, x, y, ci.size, ci.size, &ci.fill_mask, color, 58);
                }
                p.draw_alpha_mask_keyed(base_key, x, y, ci.size, ci.size, &ci.stroke_mask, color, 255);
            }
        }
    }
}

/// SVG 24x24 putih; `filled` mengisi bentuk, `width > 0` memberi garis tepi.
fn svg(frag: &str, width: f32, filled: bool) -> String {
    let fill = if filled { "#ffffff" } else { "none" };
    let stroke = if width > 0.0 { "#ffffff" } else { "none" };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="{fill}" stroke="{stroke}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round">{frag}</svg>"##
    )
}

/// Gaya Fill: badan padat, detail dilubangi, garis lepas sedikit lebih tebal.
fn solid(art: &Art, sw: f32, px: u32) -> Vec<u8> {
    let mut mask = vec![0u8; (px * px) as usize];
    if !art.body.is_empty() {
        mask = rasterize_mask(&svg(art.body, sw, true), px);
        if !art.detail.is_empty() {
            let hole = rasterize_mask(&svg(art.detail, sw + 0.25, false), px);
            for (m, h) in mask.iter_mut().zip(hole) {
                *m = (u16::from(*m) * u16::from(255 - h) / 255) as u8;
            }
        }
    }
    // Ikon tanpa badan (panah, tanda tambah) cukup ditebalkan.
    let extra = if art.body.is_empty() { format!("{}{}", art.detail, art.free) } else { art.free.to_string() };
    if !extra.is_empty() {
        let lines = rasterize_mask(&svg(&extra, sw + 0.6, false), px);
        for (m, l) in mask.iter_mut().zip(lines) {
            *m = (*m).max(l);
        }
    }
    mask
}

fn rasterize_mask(svg: &str, size: u32) -> Vec<u8> {
    let opt = Options::default();
    let tree = Tree::from_data(svg.as_bytes(), &opt).expect("valid MINI OS icon SVG");
    let mut pixmap = Pixmap::new(size, size).expect("pixmap");
    let sx = size as f32 / tree.size().width();
    let sy = size as f32 / tree.size().height();
    resvg::render(&tree, Transform::from_scale(sx, sy), &mut pixmap.as_mut());
    pixmap.data().chunks_exact(4).map(|px| px[3]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::{SpeedMode, TurnstileState};
    use crate::tokens::{FluentAccent, ThemeMode, UiConfig, UiTokens};

    #[test]
    fn all_icons_parse_and_rasterize() {
        let cache = MiniIconCache::new(IconMode::Duotone, StrokeWeight::Regular150);
        assert!(MiniIcon::ALL.len() >= 54);
        assert_eq!(cache.sizes.len(), 3);
    }

    #[test]
    fn fluent_tokens_resolve_dark_and_light() {
        for accent in FluentAccent::ALL {
            let dark = UiTokens::from_config(UiConfig {
                theme: ThemeMode::Dark,
                accent,
                ..UiConfig::default()
            });
            let light = UiTokens::from_config(UiConfig {
                theme: ThemeMode::Light,
                accent,
                ..UiConfig::default()
            });
            assert_ne!(dark.base_bg, light.base_bg);
            assert_ne!(dark.fg, light.fg);
        }
    }

    #[test]
    fn turnstile_progresses_and_staggers() {
        let mut ts = TurnstileState::default();
        ts.start_enter();
        assert!(ts.active);
        assert_eq!(ts.tile_factor(0), 0.0);
        for _ in 0..20 {
            ts.step(0.016, SpeedMode::Normal);
        }
        assert!(ts.progress >= 1.0);
        assert!(!ts.active);
        assert!((ts.tile_factor(5) - 1.0).abs() < 0.001);
    }
}
