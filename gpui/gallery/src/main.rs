//! Shows one item: in a window with `cargo run -- <item>`, in a browser with `?item=<item>`.

use ndekoui_gpui_gallery::stage::{Request, open, page_named};

fn show(request: Request) -> impl FnOnce(&mut gpui::App) {
    move |cx| {
        let Some(page) = page_named(&request.item) else {
            eprintln!("No item is named {:?}.", request.item);
            return;
        };
        open(page, &request, cx);
    }
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    let item = std::env::args().nth(1).unwrap_or_default();
    let request = Request::read(&format!("item={item}"));
    gpui_platform::application().run(show(request));
}

#[cfg(target_family = "wasm")]
fn main() {
    let window = web_sys::window().expect("a page has a window");
    let query = window.location().search().unwrap_or_default();
    gpui_platform::web_init();
    gpui_platform::single_threaded_web().run(show(Request::read(&query)));
}
