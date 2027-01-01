//! The scroll of the page. A window of GPUI does not scroll: the root of the application says
//! which box does.

use std::cell::Cell;

use gpui::{App, Window};

use crate::motion::{ScrollContainer, use_scroll_container};
use crate::state::use_drop;

const SMOOTH: &str = "smooth";

thread_local! {
    static PAGE: Cell<Option<ScrollContainer>> = const { Cell::new(None) };
}

/// The scroll box of the whole page, which `scroll_window_to` moves.
#[track_caller]
pub fn use_page_scroll(window: &mut Window, cx: &mut App) -> ScrollContainer {
    let container = use_scroll_container(window, cx);
    PAGE.set(Some(container));
    use_drop(window, cx, move || {
        let is_ours = PAGE.get() == Some(container);
        if is_ours {
            PAGE.set(None);
        }
    });
    container
}

pub fn scroll_window_to(top: f64, behavior: &str) {
    let Some(page) = PAGE.get() else {
        return;
    };
    let is_smooth = behavior == SMOOTH;
    if is_smooth {
        page.glide_to_top(top);
        return;
    }
    page.scroll_to_top(top);
}
