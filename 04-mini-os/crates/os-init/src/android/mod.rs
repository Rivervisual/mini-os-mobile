//! Semua yang khusus Android (DockDroid) di loop layar.

mod input;
mod session;

pub use input::AndroidInput;
pub use session::{handle_requests, snapshot, Frames, Session, View};
