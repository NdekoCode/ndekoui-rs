//! The pages a pagination shows, as ndekoui's `usePagination`: a window of
//! page numbers around the current page, with an ellipsis on the side where
//! pages are left out.

#![allow(dead_code, reason = "a project calls it where it draws one")]

use ndekoui_dioxus::pagination::page_window;

pub use ndekoui_dioxus::pagination::PageWindow;

/// The window of `pagination_items_to_display` pages around `current_page`
/// among `total_pages`. A plain computation, so a component calls it on
/// each render, as ndekoui does. Pages count from 1.
pub fn use_pagination(
    current_page: i64,
    total_pages: i64,
    pagination_items_to_display: i64,
) -> PageWindow {
    page_window(current_page, total_pages, pagination_items_to_display)
}
