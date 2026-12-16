use std::{
    cell::{Cell, RefCell},
    ffi::{CStr, c_char, c_void},
    ptr::{NonNull, null},
};

use block2::RcBlock;
use objc2::{MainThreadMarker, MainThreadOnly, Message, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSFont, NSMenu, NSMenuItem, NSStatusBar,
    NSStatusBarButton, NSVariableStatusItemLength,
};
use objc2_foundation::{NSString, NSTimer};
use sysinfo::{Components, System};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingService(main_port: u32, matching: *mut c_void) -> u32;
    fn IORegistryEntryCreateCFProperty(
        entry: u32,
        key: *const c_void,
        alloc: *const c_void,
        options: u32,
    ) -> *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFStringCreateWithCString(
        alloc: *const c_void,
        s: *const c_char,
        encoding: u32,
    ) -> *const c_void;
    fn CFDictionaryGetValue(dict: *const c_void, key: *const c_void) -> *const c_void;
    fn CFNumberGetValue(number: *const c_void, kind: isize, out: *mut c_void) -> bool;
    fn CFRelease(cf: *const c_void);
}

/// GPU busy %, read from IOAccelerator's PerformanceStatistics (same data `ioreg` shows).
fn gpu_usage(service: u32) -> Option<f32> {
    unsafe {
        let cf = |s: &CStr| CFStringCreateWithCString(null(), s.as_ptr(), 0x0800_0100); // kCFStringEncodingUTF8
        let (stats_key, util_key) = (cf(c"PerformanceStatistics"), cf(c"Device Utilization %"));
        let stats = IORegistryEntryCreateCFProperty(service, stats_key, null(), 0);
        let mut out = None;
        if !stats.is_null() {
            let n = CFDictionaryGetValue(stats, util_key);
            let mut v = 0i64;
            if !n.is_null()
                && CFNumberGetValue(
                    n,
                    4, /* kCFNumberSInt64Type */
                    &mut v as *mut i64 as *mut c_void,
                )
            {
                out = Some(v as f32);
            }
            CFRelease(stats);
        }
        CFRelease(stats_key);
        CFRelease(util_key);
        out
    }
}

/// Two digits padded with FIGURE SPACE (digit-wide), so the item doesn't jitter; "--" if unknown.
fn pad(n: Option<f32>) -> String {
    n.map_or("--".into(), |n| {
        format!("{:>2}", n.round() as i64).replace(' ', "\u{2007}")
    })
}

fn loading_spinner(button: &NSStatusBarButton) -> Retained<NSTimer> {
    const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
    let button = button.retain();
    let frame = Cell::new(0);
    let spin = RcBlock::new(move |_: NonNull<NSTimer>| {
        let n = frame.get();
        frame.set((n + 1) % FRAMES.len());
        let title = format!("{} {}", FRAMES[n], env!("CARGO_PKG_NAME"));
        button.setTitle(&NSString::from_str(&title));
    });
    let timer = unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(0.1, true, &spin) };
    timer.fire(); // frame 0 now, not 0.1 s in
    timer
}

fn main() {
    let mtm = MainThreadMarker::new().expect("must run on main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory); // no Dock icon

    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    let button = item.button(mtm).expect("status item has a button");
    button.setFont(Some(&NSFont::monospacedDigitSystemFontOfSize_weight(
        12.0, 0.0,
    )));
    let loading = loading_spinner(&button);

    let menu = NSMenu::new(mtm);
    let quit = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str("Salir"),
            Some(sel!(terminate:)),
            &NSString::from_str("q"),
        )
    };
    menu.addItem(&quit);
    item.setMenu(Some(&menu));

    let mut sys = System::new().expect("sysinfo init");
    sys.refresh_cpu_usage(); // baseline: first tick, 2s later, gets a real delta
    let sensors = Components::new_with_refreshed_list().ok();
    let gpu =
        unsafe { IOServiceGetMatchingService(0, IOServiceMatching(c"IOAccelerator".as_ptr())) };

    let state = RefCell::new((sys, sensors, Some(loading)));
    let tick = RcBlock::new(move |_: NonNull<NSTimer>| {
        let (sys, sensors, loading) = &mut *state.borrow_mut();
        if let Some(t) = loading.take() {
            t.invalidate();
        }
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        let cpu = sys.global_cpu_usage();
        let ram = sys.used_memory() as f32 * 100.0 / sys.total_memory() as f32;
        // CPU die sensors only; tdev/tcal are bogus or constants on Apple Silicon.
        let temp = sensors
            .iter_mut()
            .flat_map(|c| c.iter_mut())
            .filter(|c| c.label().contains("tdie"))
            .filter_map(|c| {
                c.refresh();
                c.temperature()
            })
            .reduce(f32::max);
        let title = format!(
            "CPU {}% {}°C | RAM {}% | GPU {}%",
            pad(Some(cpu)),
            pad(temp),
            pad(Some(ram)),
            pad(gpu_usage(gpu))
        );
        button.setTitle(&NSString::from_str(&title));
    });
    unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(2.0, true, &tick) };

    app.run();
}
