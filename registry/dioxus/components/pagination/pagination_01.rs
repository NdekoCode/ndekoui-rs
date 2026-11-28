use dioxus::prelude::*;

use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationNext, PaginationPrevious,
};

const FIRST_PAGE: i32 = 1;

const TOTAL_PAGES: i32 = 10;

fn clamp_page(page: i32) -> i32 {
    let at_least_first = FIRST_PAGE.max(page);
    TOTAL_PAGES.min(at_least_first)
}

fn href_of(page: i32) -> String {
    format!("#/page/{page}")
}

/// Two ghost pills at both ends that step through the pages.
#[component]
pub fn Pagination01() -> Element {
    let mut current_page = use_signal(|| FIRST_PAGE);
    let previous_page = current_page() - 1;
    let next_page = current_page() + 1;
    let is_first_page = current_page() == FIRST_PAGE;
    let is_last_page = current_page() == TOTAL_PAGES;
    let href = href_of(previous_page);
    let href_2 = href_of(next_page);
    let mut go_to_page = move |event: Event<MouseData>, page: i32| {
        event.prevent_default();
        let target = clamp_page(page);
        current_page.set(target);
    };
    rsx! {
        Pagination {
            PaginationContent { class: "w-full justify-between gap-3",
                PaginationItem {
                    PaginationPrevious {
                        href,
                        is_disabled: is_first_page,
                        onclick: move |event: Event<MouseData>| go_to_page(event, previous_page),
                        class: "rounded-full",
                    }
                }
                PaginationItem {
                    PaginationNext {
                        href: href_2,
                        is_disabled: is_last_page,
                        onclick: move |event: Event<MouseData>| go_to_page(event, next_page),
                        class: "rounded-full",
                    }
                }
            }
        }
    }
}
