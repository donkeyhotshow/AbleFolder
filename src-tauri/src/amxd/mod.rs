//! AMXD (Max for Live device) scanner and catalog.
//!
//! .amxd format: 32-byte binary header, last 4 bytes = JSON length (u32 LE),
//! then JSON body (Max patcher), then optional binary footer.
//! Scan paths from settings key `amxd_scan_paths` (JSON array of dir paths).

mod parser;
mod scanner;
pub mod tracker_server;

pub use scanner::{scan_amxd_library, AmxdScanResult};
