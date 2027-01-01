use gpui::prelude::*;
use gpui::{App, WindowOptions};
use gpui_base::Root;
use ndekoui_gpui::theme::Theme;
use ndekoui_gpui_gallery::components::blocks::pricing::pricing_01::Pricing01;

fn open(cx: &mut App) {
    gpui_base::init(cx);
    cx.set_global(Theme::light());
    let opened = cx.open_window(WindowOptions::default(), |window, cx| {
        let view = cx.new(|_| Pricing01::default());
        cx.new(|cx| Root::new(view, window, cx))
    });
    opened.detach_and_log_err(cx);
    cx.activate(true);
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    gpui_platform::application().run(open);
}

#[cfg(target_family = "wasm")]
fn main() {
    gpui_platform::web_init();
    gpui_platform::single_threaded_web().run(open);
}
