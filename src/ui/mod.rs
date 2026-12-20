//! Presentation layer: AppKit only. Reads data through `crate::sources`, no FFI or sysinfo here.

use std::{ptr::NonNull, sync::LazyLock};

use block2::DynBlock;
use objc2::rc::Retained;
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};

pub mod menu;
pub mod status;

/// `BARSTAT_TRACE=1`: title and menu rows to stderr, menu opened 5 s at startup (AGENTS.md).
static TRACE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("BARSTAT_TRACE").is_some());

const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

/// Integer right-aligned to `width` with FIGURE SPACE (digit-wide), so columns don't jitter.
pub fn figure(n: f32, width: usize) -> String {
    format!("{:>width$}", n.round() as i64).replace(' ', "\u{2007}")
}

/// Repeating timer in common modes: a default-mode one stalls while a menu is open
/// (the run loop is in event-tracking mode then), freezing the title and spinner.
fn every(secs: f64, block: &DynBlock<dyn Fn(NonNull<NSTimer>)>) -> Retained<NSTimer> {
    let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(secs, true, block) };
    unsafe { NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
    timer
}
