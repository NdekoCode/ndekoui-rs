//! The pagination's demo, as `app/kit/_demos/navigation-live.tsx` draws it
//! in ndekoui.

use dioxus::prelude::*;

use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
    PaginationNext, PaginationPrevious,
};

const FIRST_PAGE: i64 = 1;
const INITIAL_PAGE: i64 = 4;
const TOTAL_PAGES: i64 = 12;
const PAGES_TO_DISPLAY: i64 = 5;

/// `page`, kept between the first and the last page.
fn clamp_page(page: i64) -> i64 {
    let at_least_first = page.max(FIRST_PAGE);
    at_least_first.min(TOTAL_PAGES)
}

fn href_of(page: i64) -> String {
    format!("#/page/{page}")
}

/// Twelve pages, five shown at once around the current one.
#[component]
pub fn PaginationDemo() -> Element {
    let mut current_page = use_signal(|| INITIAL_PAGE);
    let page_now = current_page();
    let window = use_pagination(page_now, TOTAL_PAGES, PAGES_TO_DISPLAY);
    let previous_page = page_now - 1;
    let next_page = page_now + 1;
    let is_first_page = page_now == FIRST_PAGE;
    let is_last_page = page_now == TOTAL_PAGES;

    let mut go_to_page = move |event: MouseEvent, page: i64| {
        event.prevent_default();
        let target = clamp_page(page);
        current_page.set(target);
    };

    rsx! {
        Pagination {
            PaginationContent { class: "flex-wrap justify-center",
                PaginationItem {
                    PaginationPrevious {
                        href: href_of(previous_page),
                        is_disabled: is_first_page,
                        onclick: move |event| go_to_page(event, previous_page),
                    }
                }
                if window.show_left_ellipsis {
                    PaginationItem { PaginationEllipsis {} }
                }
                for page in window.pages {
                    PaginationItem { key: "{page}",
                        PaginationLink {
                            href: href_of(page),
                            is_active: page == page_now,
                            onclick: move |event| go_to_page(event, page),
                            "{page}"
                        }
                    }
                }
                if window.show_right_ellipsis {
                    PaginationItem { PaginationEllipsis {} }
                }
                PaginationItem {
                    PaginationNext {
                        href: href_of(next_page),
                        is_disabled: is_last_page,
                        onclick: move |event| go_to_page(event, next_page),
                    }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        PaginationDemo {}
    }
}
