#![allow(dead_code, reason = "a project calls it where it draws one")]

use ndekoui_dioxus::pagination::page_window;

pub use ndekoui_dioxus::pagination::PageWindow;

pub fn use_pagination(
    current_page: i64,
    total_pages: i64,
    pagination_items_to_display: i64,
) -> PageWindow {
    page_window(current_page, total_pages, pagination_items_to_display)
}
