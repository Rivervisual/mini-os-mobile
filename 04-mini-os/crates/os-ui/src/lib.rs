//! Shell Fluent 2 Tiles (`mini::MiniOs`) untuk Mi8937 Rust OS.
//! Dapat dijalankan di `/dev/fb0` (QEMU / Redmi 3S) maupun Win32 Preview (60 FPS).

pub mod android;
pub mod apps;
pub mod canvas;
pub mod mini;

#[derive(Debug, Clone, Copy)]
pub enum PointerEvent {
    Down { x: i32, y: i32 },
    Move { x: i32, y: i32 },
    Up { x: i32, y: i32 },
    Hover { x: i32, y: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemAction {
    None,
    Reboot,
    Poweroff,
}
