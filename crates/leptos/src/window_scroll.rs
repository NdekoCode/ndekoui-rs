use web_sys::{ScrollBehavior, ScrollToOptions};

fn scroll_behavior_of(behavior: &str) -> ScrollBehavior {
    match behavior {
        "smooth" => ScrollBehavior::Smooth,
        "instant" => ScrollBehavior::Instant,
        _ => ScrollBehavior::Auto,
    }
}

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
