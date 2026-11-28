use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationLink,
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

/// The current page and the total sit between two arrows at both ends.
#[component]
pub fn Pagination03() -> Element {
    let mut page = use_signal(|| FIRST_PAGE);
    let previous_page = page() - 1;
    let next_page = page() + 1;
    let is_first_page = page() == FIRST_PAGE;
    let is_last_page = page() == TOTAL_PAGES;
    let href = href_of(previous_page);
    let page_value = f64::from(page());
    let href_2 = href_of(next_page);
    let mut go_to_page = move |event: Event<MouseData>, target: i32| {
        event.prevent_default();
        let next_current = clamp_page(target);
        page.set(next_current);
    };
    rsx! {
        Pagination {
            PaginationContent { class: "w-full justify-between",
                PaginationItem {
                    PaginationLink {
                        href,
                        aria_label: "Go to previous page",
                        is_disabled: is_first_page,
                        onclick: move |event: Event<MouseData>| go_to_page(event, previous_page),
                        class: "rounded-full",
                        ChevronLeftIcon {
                        }
                    }
                }
                PaginationItem {
                    p {
                        class: "text-muted-foreground text-[13px] tabular-nums",
                        aria_live: "polite",
                        span { class: "sr-only",
                            "Page "
                            "{page()}"
                            " of "
                            "{TOTAL_PAGES}"
                        }
                        span {
                            class: "inline-flex items-baseline",
                            aria_hidden: "true",
                            "Page "
                            MotionNumber { value: page_value, class: "text-foreground" }
                            " of "
                            span { class: "text-foreground", "{TOTAL_PAGES}" }
                        }
                    }
                }
                PaginationItem {
                    PaginationLink {
                        href: href_2,
                        aria_label: "Go to next page",
                        is_disabled: is_last_page,
                        onclick: move |event: Event<MouseData>| go_to_page(event, next_page),
                        class: "rounded-full",
                        ChevronRightIcon {
                        }
                    }
                }
            }
        }
    }
}
