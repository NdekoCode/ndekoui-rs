#![allow(dead_code, reason = "an item uses only some of the helpers")]

use ndekoui_gpui::labels::focus_handle_of;
use ndekoui_gpui::motion::focus_after_draw;

#[allow(unused_imports, reason = "an item uses only some of the helpers")]
pub use ndekoui_gpui::motion::{named_place, reveal_in, scroll_to_start, use_named_scroll};

/// The element is found by the name it was given with `name_focus`.
pub fn focus_on(id: &str) {
    let id = id.to_string();
    focus_after_draw(move || focus_handle_of(&id));
}
