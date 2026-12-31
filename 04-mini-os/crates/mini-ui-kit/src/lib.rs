//! MINI OS Fluent 2 Tiles — Reusable Design System & Component Library.
//!
//! Digunakan bersama oleh `os-ui` (MINI OS Shell & seluruh aplikasi) maupun target
//! preview/embedded tanpa duplikasi token, ikon, animasi, atau layout.

pub mod components;
mod icon_art;
pub mod icons;
pub mod motion;
pub mod painter;
pub mod tokens;
pub mod typography;

pub use icons::{IconMode, MiniIcon, MiniIconCache, StrokeWeight};
pub use motion::{Scroller, SpeedMode, Spring, TurnstileState};
pub use painter::UiPainter;
pub use tokens::{
    FluentAccent, Radius, Space, ThemeMode, TileStyle, UiConfig, UiTokens, WallpaperStyle,
};
pub use typography::{MiniFont, TypeScale};
