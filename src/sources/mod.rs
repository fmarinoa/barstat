//! Data layer: samples the system. No AppKit here.

mod cpu_ram;
mod ffi;
mod gpu;
pub mod processes;
mod temp;

pub use cpu_ram::CpuRam;
pub use gpu::Gpu;
pub use processes::{Processes, Ranking};
pub use temp::Temp;
