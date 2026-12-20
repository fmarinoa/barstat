use std::{
    cell::{Cell, RefCell},
    ptr::NonNull,
};

use block2::RcBlock;
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{NSObject, NSObjectProtocol, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSEvent, NSEventModifierFlags, NSFont, NSMenu, NSMenuDelegate, NSMenuItem, NSMenuItemBadge,
};
use objc2_foundation::{NSString, NSTimer};

use super::{FRAMES, TRACE, every};
use crate::sources::{Gpu, Processes, Ranking};

/// Rows built per section; ⌥-click on the status item shows all of them.
const MAX: usize = 10;
/// Rows shown per section (CPU, RAM, GPU) on a plain click.
const SHOWN: [usize; 3] = [5, 5, 3];
/// Longer names are cut so the width doesn't follow whichever process is on top.
const NAME_MAX: usize = 28;
/// Fixed menu width (pt): fits a `NAME_MAX` name + badge at the menu font. Raise both together.
const WIDTH: f64 = 330.0;

/// Top processes per CPU/RAM/GPU, name left and value as a right badge, + "Salir".
/// Keep the returned delegate alive: the menu only holds it weakly.
pub fn build(mtm: MainThreadMarker, gpu: Gpu) -> (Retained<NSMenu>, Retained<MenuDelegate>) {
    let menu = NSMenu::new(mtm);
    menu.setAutoenablesItems(false); // rows have no action; keep them readable, not greyed out
    let size = NSFont::menuFontOfSize(0.0).pointSize();
    let font = NSFont::monospacedDigitSystemFontOfSize_weight(size, 0.0);
    unsafe { menu.setFont(Some(&font)) };
    menu.setMinimumWidth(WIDTH);
    let (mut rows, mut headers) = (vec![], vec![]);
    for title in ["CPU", "RAM", "GPU"] {
        let header = NSMenuItem::new(mtm);
        header.setTitle(&NSString::from_str(title));
        header.setEnabled(false);
        menu.addItem(&header);
        headers.push(header);
        for _ in 0..MAX {
            let row = NSMenuItem::new(mtm);
            row.setHidden(true);
            menu.addItem(&row);
            rows.push(row);
        }
        menu.addItem(&NSMenuItem::separatorItem(mtm));
    }
    let delegate: Retained<MenuDelegate> = {
        let top = Top {
            rows,
            headers,
            gpu,
            timer: RefCell::default(),
        };
        unsafe { msg_send![super(MenuDelegate::alloc(mtm).set_ivars(top)), init] }
    };
    menu.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    let quit = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str("Salir"),
            Some(sel!(terminate:)),
            &NSString::from_str("q"),
        )
    };
    menu.addItem(&quit);
    if *TRACE {
        // open -> refresh -> close without a click
        let _: () = unsafe { msg_send![&*delegate, menuWillOpen: &*menu] };
        let (d, m) = (delegate.clone(), menu.clone());
        let close = RcBlock::new(move |_: NonNull<NSTimer>| {
            let _: () = unsafe { msg_send![&*d, menuDidClose: &*m] };
        });
        unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(5.0, false, &close) };
    }
    (menu, delegate)
}

/// Biggest first, at most `n`, rounded to `decimals`, dropping values that round to 0:
/// `(name, "value+unit")`.
pub fn top(mut items: Ranking, n: usize, unit: &str, decimals: usize) -> Vec<(String, String)> {
    items.sort_by(|a, b| b.0.total_cmp(&a.0));
    let k = 10f32.powi(decimals as i32);
    let rounded = items
        .into_iter()
        .map(|(v, name)| ((v * k).round() / k, name));
    let busy = rounded.filter(|(v, _)| *v > 0.0);
    busy.take(n)
        .map(|(v, name)| (clip(&name, NAME_MAX), format!("{v:.decimals$}{unit}")))
        .collect()
}

/// At most `max` chars, the last one "…" when cut.
pub fn clip(name: &str, max: usize) -> String {
    match name.char_indices().nth(max - 1) {
        Some((i, _)) if name[i..].chars().nth(1).is_some() => format!("{}…", &name[..i]),
        _ => name.to_owned(),
    }
}

fn badge(text: &str) -> Retained<NSMenuItemBadge> {
    NSMenuItemBadge::initWithString(NSMenuItemBadge::alloc(), &NSString::from_str(text))
}

/// Rows past the top are hidden, so idle processes take no space.
fn fill(rows: &[Retained<NSMenuItem>], items: Ranking, n: usize, unit: &str, decimals: usize) {
    let top = top(items, n, unit, decimals);
    for (i, row) in rows.iter().enumerate() {
        let Some((name, value)) = top.get(i) else {
            row.setHidden(true);
            continue;
        };
        if *TRACE {
            eprintln!("  {name}  {value}");
        }
        row.setTitle(&NSString::from_str(name));
        row.setBadge(Some(&badge(value)));
        row.setHidden(false);
    }
}

/// Ticks every 0.1 s (spinner frames until CPU/GPU have a delta), samples every 10th tick.
fn top_processes(top: &Top, shown: [usize; 3]) -> Retained<NSTimer> {
    let (rows, headers, gpu) = (top.rows.clone(), top.headers.clone(), top.gpu);
    let procs = RefCell::new(Processes::new(gpu));
    let tick = Cell::new(0usize);
    let refresh = RcBlock::new(move |_: NonNull<NSTimer>| {
        let n = tick.get();
        tick.set(n + 1);
        if n.is_multiple_of(10) {
            let mut procs = procs.borrow_mut();
            let [cpu, ram, gpu] = procs.sample();
            let (used, total) = procs.ram_gb();
            let ram_title = format!("RAM ({used:.1}/{total:.0} GB)");
            let (busy, cores) = procs.cores();
            let cpu_title = if cpu.is_empty() {
                "CPU".to_owned() // no delta yet, like the rows
            } else {
                format!("CPU ({busy:.1}/{cores} núcleos)")
            };
            if *TRACE {
                eprintln!("{cpu_title} | {ram_title}");
            }
            headers[0].setTitle(&NSString::from_str(&cpu_title));
            headers[1].setTitle(&NSString::from_str(&ram_title));
            fill(&rows[..MAX], cpu, shown[0], "%", 1);
            fill(&rows[MAX..2 * MAX], ram, shown[1], " MB", 0);
            fill(&rows[2 * MAX..], gpu, shown[2], "%", 0);
        }
        if n < 10 {
            // no CPU/GPU delta until the 2nd sample: one spinner row each meanwhile
            let frame = NSString::from_str(&FRAMES[n].to_string());
            for r in [&rows[0], &rows[2 * MAX]] {
                r.setTitle(&frame);
                r.setBadge(None);
                r.setHidden(false);
            }
        }
    });
    let timer = every(0.1, &refresh);
    timer.fire(); // RAM now; CPU/GPU spin until the second sample
    timer
}

pub struct Top {
    rows: Vec<Retained<NSMenuItem>>,
    /// CPU, RAM, GPU section titles.
    headers: Vec<Retained<NSMenuItem>>,
    gpu: Gpu,
    timer: RefCell<Option<Retained<NSTimer>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Top]
    pub struct MenuDelegate;

    unsafe impl NSObjectProtocol for MenuDelegate {}

    unsafe impl NSMenuDelegate for MenuDelegate {
        #[unsafe(method(menuWillOpen:))]
        fn menu_will_open(&self, _menu: &NSMenu) {
            if *TRACE {
                eprintln!("menu: open");
            }
            let top = self.ivars();
            let all = NSEvent::modifierFlags_class().contains(NSEventModifierFlags::Option);
            let shown = if all { [MAX; 3] } else { SHOWN };
            let old = top.timer.replace(Some(top_processes(top, shown)));
            if let Some(t) = old {
                t.invalidate(); // a second open without close would leak a running timer
            }
        }

        #[unsafe(method(menuDidClose:))]
        fn menu_did_close(&self, _menu: &NSMenu) {
            if *TRACE {
                eprintln!("menu: closed");
            }
            if let Some(t) = self.ivars().timer.take() {
                t.invalidate(); // drops the block and its `Processes`
            }
        }
    }
);
