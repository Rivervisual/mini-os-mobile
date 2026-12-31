//! Design Tokens Fluent 2 Tiles (Dark & Light, 5 Official Windows 11 Accents, Mica/Acrylic/Solid).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluentAccent {
    Blue,
    Teal,
    Orchid,
    Rust,
    Forest,
}

impl FluentAccent {
    pub const ALL: [FluentAccent; 5] = [
        FluentAccent::Blue,
        FluentAccent::Teal,
        FluentAccent::Orchid,
        FluentAccent::Rust,
        FluentAccent::Forest,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Blue => "Blue",
            Self::Teal => "Teal",
            Self::Orchid => "Orchid",
            Self::Rust => "Rust",
            Self::Forest => "Forest",
        }
    }

    pub fn swatch_rgb(self) -> u32 {
        match self {
            Self::Blue => 0x0078D4,
            Self::Teal => 0x038387,
            Self::Orchid => 0x8764B8,
            Self::Rust => 0xCA5010,
            Self::Forest => 0x107C10,
        }
    }

    pub fn resolve(self, theme: ThemeMode) -> (u32, u32, u32, u8) {
        // (accent, accent_solid, accent_soft_rgb, accent_soft_alpha)
        match (theme, self) {
            (ThemeMode::Light, Self::Blue) => (0x0078D4, 0x0078D4, 0x0078D4, 31),
            (ThemeMode::Dark, Self::Blue) => (0x60CDFF, 0x0078D4, 0x60CDFF, 41),
            (ThemeMode::Light, Self::Teal) => (0x038387, 0x038387, 0x038387, 31),
            (ThemeMode::Dark, Self::Teal) => (0x4CC2B7, 0x038387, 0x4CC2B7, 41),
            (ThemeMode::Light, Self::Orchid) => (0x8764B8, 0x8764B8, 0x8764B8, 31),
            (ThemeMode::Dark, Self::Orchid) => (0xC29DF1, 0x8764B8, 0xC29DF1, 41),
            (ThemeMode::Light, Self::Rust) => (0xCA5010, 0xCA5010, 0xCA5010, 31),
            (ThemeMode::Dark, Self::Rust) => (0xF78A4F, 0xCA5010, 0xF78A4F, 41),
            (ThemeMode::Light, Self::Forest) => (0x107C10, 0x107C10, 0x107C10, 31),
            (ThemeMode::Dark, Self::Forest) => (0x6CCB5F, 0x107C10, 0x6CCB5F, 41),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallpaperStyle {
    Bloom,
    Sunrise,
    Slate,
}

impl WallpaperStyle {
    pub const ALL: [WallpaperStyle; 3] = [Self::Bloom, Self::Sunrise, Self::Slate];

    pub fn label(self) -> &'static str {
        match self {
            Self::Bloom => "Bloom",
            Self::Sunrise => "Sunrise",
            Self::Slate => "Slate",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Bloom => Self::Sunrise,
            Self::Sunrise => Self::Slate,
            Self::Slate => Self::Bloom,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileStyle {
    Mica,
    Solid,
}

impl TileStyle {
    pub fn toggle(self) -> Self {
        match self {
            Self::Mica => Self::Solid,
            Self::Solid => Self::Mica,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mica => "Mica",
            Self::Solid => "Solid",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiConfig {
    pub theme: ThemeMode,
    pub accent: FluentAccent,
    pub wallpaper: WallpaperStyle,
    pub tile_style: TileStyle,
    /// Rona aksen pilihan sendiri (0..360); menggantikan `accent` bila ada.
    pub custom_hue: Option<i32>,
    /// Mode baca: teks redup dan garis dipertegas.
    pub high_contrast: bool,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            accent: FluentAccent::Blue,
            custom_hue: None,
            high_contrast: false,
            wallpaper: WallpaperStyle::Bloom,
            tile_style: TileStyle::Mica,
        }
    }
}

/// Token warna ter-resolve untuk satu frame render.
#[derive(Debug, Clone, Copy)]
pub struct UiTokens {
    pub theme: ThemeMode,
    pub tile_style: TileStyle,
    pub base_bg: u32,
    pub mica_tile: u32,
    pub mica_alpha: u8,
    pub mica_hover: u32,
    pub card_bg: u32,
    pub card_alpha: u8,
    pub card_solid: u32,
    pub ctrl_bg: u32,
    pub ctrl_alpha: u8,
    pub ctrl_hover: u32,
    pub acrylic_bg: u32,
    pub acrylic_alpha: u8,
    pub stroke: u32,
    pub stroke_alpha: u8,
    pub stroke_top: u32,
    pub stroke_top_alpha: u8,
    pub divider: u32,
    pub divider_alpha: u8,
    pub fg: u32,
    pub fg_sec: u32,
    pub fg_ter: u32,
    pub accent: u32,
    pub accent_solid: u32,
    pub accent_soft: u32,
    pub accent_soft_alpha: u8,
    pub on_accent: u32,
}

impl UiTokens {
    pub fn from_config(cfg: UiConfig) -> Self {
        let (accent, accent_solid, accent_soft, accent_soft_alpha) =
            cfg.accent.resolve(cfg.theme);
        let (accent, accent_solid, accent_soft) = match cfg.custom_hue {
            Some(hue) => {
                let c = crate::components::hue_color(hue);
                // Di tema terang digelapkan agar teks putih di atasnya terbaca.
                let c = if cfg.theme == ThemeMode::Light { (c >> 1) & 0x7F7F7F | 0x101010 } else { c };
                (c, c, c)
            }
            None => (accent, accent_solid, accent_soft),
        };
        let mut tokens = match cfg.theme {
            ThemeMode::Dark => Self {
                theme: cfg.theme,
                tile_style: cfg.tile_style,
                base_bg: 0x16171B,
                mica_tile: 0x22242A,
                mica_alpha: 190,
                mica_hover: 0x2E313A,
                card_bg: 0xFFFFFF,
                card_alpha: 15,
                card_solid: 0x212227,
                ctrl_bg: 0xFFFFFF,
                ctrl_alpha: 21,
                ctrl_hover: 0x363842,
                acrylic_bg: 0x1A1C22,
                acrylic_alpha: 222,
                stroke: 0xFFFFFF,
                stroke_alpha: 24,
                stroke_top: 0xFFFFFF,
                stroke_top_alpha: 44,
                divider: 0xFFFFFF,
                divider_alpha: 24,
                fg: 0xFFFFFF,
                fg_sec: 0xB8BCC6,
                fg_ter: 0x7A7F8B,
                accent,
                accent_solid,
                accent_soft,
                accent_soft_alpha,
                on_accent: 0x071018,
            },
            ThemeMode::Light => Self {
                theme: cfg.theme,
                tile_style: cfg.tile_style,
                base_bg: 0xF3F4F6,
                mica_tile: 0xFFFFFF,
                mica_alpha: 202,
                mica_hover: 0xFFFFFF,
                card_bg: 0xFFFFFF,
                card_alpha: 212,
                card_solid: 0xFFFFFF,
                ctrl_bg: 0x000000,
                ctrl_alpha: 14,
                ctrl_hover: 0xE2E5EB,
                acrylic_bg: 0xF8F9FB,
                acrylic_alpha: 228,
                stroke: 0x000000,
                stroke_alpha: 20,
                stroke_top: 0xFFFFFF,
                stroke_top_alpha: 235,
                divider: 0x000000,
                divider_alpha: 20,
                fg: 0x1A1A1A,
                fg_sec: 0x5B5F68,
                fg_ter: 0x8A8E98,
                accent,
                accent_solid,
                accent_soft,
                accent_soft_alpha,
                on_accent: 0xFFFFFF,
            },
        };
        if cfg.high_contrast {
            let dark = cfg.theme == ThemeMode::Dark;
            (tokens.fg_sec, tokens.fg_ter) = if dark { (0xE6E8EE, 0xC4C8D2) } else { (0x26282D, 0x3F424A) };
            (tokens.stroke_alpha, tokens.divider_alpha) = (90, 90);
        }
        tokens
    }

    pub fn tile_surface(&self) -> (u32, u8, u32) {
        match self.tile_style {
            TileStyle::Mica => (self.mica_tile, self.mica_alpha, self.fg),
            TileStyle::Solid => (self.accent_solid, 255, 0xFFFFFF),
        }
    }
}

pub struct Radius;

impl Radius {
    pub const TILE: i32 = 14;
    pub const CONTROL: i32 = 9;
    pub const MINI: i32 = 6;
    pub const PILL: i32 = 999;
}

pub struct Space;

impl Space {
    pub const SCREEN_PAD: i32 = 20;
    pub const TILE_GAP: i32 = 12;
    pub const TILE_PAD: i32 = 16;
    pub const CTRL_GAP: i32 = 10;
}
