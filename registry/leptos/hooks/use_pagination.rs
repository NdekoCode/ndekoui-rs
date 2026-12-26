#![allow(dead_code, reason = "a project calls it where it draws one")]

use leptos::prelude::*;
use ndekoui_leptos::pagination::page_window;

pub use ndekoui_leptos::pagination::PageWindow;

pub fn use_pagination(
    current_page: impl Into<Signal<i64>>,
    total_pages: impl Into<Signal<i64>>,
    pagination_items_to_display: impl Into<Signal<i64>>,
) -> Memo<PageWindow> {
    let current_page = current_page.into();
    let total_pages = total_pages.into();
    let pagination_items_to_display = pagination_items_to_display.into();
    Memo::new(move |_| {
        let current = current_page.get();
        let total = total_pages.get();
        let items_to_display = pagination_items_to_display.get();
        page_window(current, total, items_to_display)
    })
}
