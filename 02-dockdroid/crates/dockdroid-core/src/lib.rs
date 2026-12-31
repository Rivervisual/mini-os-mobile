//! Logika murni DockDroid (tanpa syscall): konfigurasi, protokol, kebijakan daya.
pub mod config;
pub mod policy;
pub mod protocol;

pub use config::Config;
pub use policy::{Action, Policy};
pub use protocol::FocusEvent;
