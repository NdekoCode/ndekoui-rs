//! The window's scroll position, set as `window.scrollTo({ top, behavior })`
//! sets it.

use web_sys::{ScrollBehavior, ScrollToOptions};

/// The `ScrollBehavior` a text names: `"smooth"` and `"instant"`, else
/// the browser's `"auto"`.
fn scroll_behavior_of(behavior: &str) -> ScrollBehavior {
    match behavior {
        "smooth" => ScrollBehavior::Smooth,
        "instant" => ScrollBehavior::Instant,
        _ => ScrollBehavior::Auto,
    }
}

/// Scrolls the window to `top` pixels from the top of the page, as
/// `window.scrollTo({ top, behavior })`. `behavior` is a `ScrollBehavior`
/// text: `"smooth"`, `"instant"` or `"auto"`. Call it from an event
/// handler: it does nothing where there is no window.
pub fn scroll_window_to(top: f64, behavior: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let options = ScrollToOptions::new();
    options.set_top(top);
    let scroll_behavior = scroll_behavior_of(behavior);
    options.set_behavior(scroll_behavior);
    window.scroll_to_with_scroll_to_options(&options);
}
