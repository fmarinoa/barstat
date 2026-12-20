//! `sources` samples the system, `ui` shows it, `main.rs` wires them.
//! A lib only so `tests/` can reach the pure helpers; the product is the binary.

// `new()` does I/O (sysinfo, IOKit): a `Default` would hide that.
#![allow(clippy::new_without_default)]

pub mod sources;
pub mod ui;
