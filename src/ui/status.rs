use std::{
    cell::{Cell, RefCell},
    ptr::NonNull,
};

use block2::RcBlock;
use objc2::{Message, rc::Retained};
use objc2_app_kit::{NSFont, NSStatusBarButton};
use objc2_foundation::{NSString, NSTimer};

use super::{FRAMES, TRACE, every, figure};
use crate::sources::{CpuRam, Gpu, Temp};

/// Spinner until the first sample, then `CPU 5% 44°C | RAM 62% | GPU 5%` every 2 s.
pub fn start(button: &NSStatusBarButton, gpu: Gpu) {
    button.setFont(Some(&NSFont::monospacedDigitSystemFontOfSize_weight(
        12.0, 0.0,
    )));
    let loading = loading_spinner(button);
    let button = button.retain();
    let state = RefCell::new((CpuRam::new(), Temp::new(), Some(loading)));
    let tick = RcBlock::new(move |_: NonNull<NSTimer>| {
        let (cpu_ram, temp, loading) = &mut *state.borrow_mut();
        if let Some(t) = loading.take() {
            t.invalidate();
        }
        let (cpu, ram) = cpu_ram.sample();
        let title = format!(
            "CPU {}% {}°C | RAM {}% | GPU {}%",
            pad(Some(cpu)),
            pad(temp.sample()),
            pad(Some(ram)),
            pad(gpu.usage())
        );
        if *TRACE {
            eprintln!("{title}");
        }
        button.setTitle(&NSString::from_str(&title));
    });
    every(2.0, &tick);
}

/// Two digits padded, so the status item doesn't jitter; "--" if unknown.
pub fn pad(n: Option<f32>) -> String {
    n.map_or("--".into(), |n| figure(n, 2))
}

fn loading_spinner(button: &NSStatusBarButton) -> Retained<NSTimer> {
    let button = button.retain();
    let frame = Cell::new(0);
    let spin = RcBlock::new(move |_: NonNull<NSTimer>| {
        let n = frame.get();
        frame.set((n + 1) % FRAMES.len());
        let title = format!("{} {}", FRAMES[n], env!("CARGO_PKG_NAME"));
        button.setTitle(&NSString::from_str(&title));
    });
    let timer = every(0.1, &spin);
    timer.fire(); // frame 0 now, not 0.1 s in
    timer
}
