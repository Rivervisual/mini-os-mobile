//! Inspektor & scanner memori lokal untuk debugging proses di dalam DockDroid.
//!
//! Default **read-only** (`process_vm_readv`): aman untuk inspeksi layout memori,
//! hunting memory leak, dan debugging aplikasi/game buatan sendiri.

pub mod maps;
pub mod reader;
pub mod scanner;

pub use maps::{parse_maps, MapRegion};
pub use reader::{read_process_mem, MemReader};
pub use scanner::{narrow_scan, scan_chunk, ValueType};
