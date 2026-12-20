//! Wiring only: app, status item, menu. Data lives in `sources`, AppKit in `ui`.

use barstat::{sources, ui};
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSStatusBar, NSVariableStatusItemLength,
};

fn main() {
    let mtm = MainThreadMarker::new().expect("must run on main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory); // no Dock icon

    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    let button = item.button(mtm).expect("status item has a button");
    let gpu = sources::Gpu::new();
    ui::status::start(&button, gpu);
    let (menu, _delegate) = ui::menu::build(mtm, gpu); // `_delegate` lives until app.run() ends
    item.setMenu(Some(&menu));

    app.run();
}
