use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftIcon, ArrowRightIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};

const FIRST_PAGE: i32 = 1;

const TOTAL_PAGES: i32 = 10;

/// Ghost pills whose arrow leans towards the page they open.
#[component]
pub fn Pagination02() -> Element {
    let mut current_page = use_signal(|| FIRST_PAGE);
    let is_first_page = current_page() == FIRST_PAGE;
    let is_last_page = current_page() == TOTAL_PAGES;
    let go_to_previous_page = move |_| {
        current_page.with_mut(|current| {
            let previous_page = *current - 1;
            *current = FIRST_PAGE.max(previous_page);
        });
    };
    let go_to_next_page = move |_| {
        current_page.with_mut(|current| {
            let next_page = *current + 1;
            *current = TOTAL_PAGES.min(next_page);
        });
    };
    rsx! {
        Pagination {
            PaginationContent { class: "w-full justify-between gap-3",
                PaginationItem {
                    Button {
                        variant: ButtonVariant::Ghost,
                        class: "rounded-full ps-2.5",
                        disabled: is_first_page,
                        onclick: go_to_previous_page,
                        ArrowLeftIcon { class: "opacity-60 transition-transform duration-150 group-hover/button:-translate-x-0.5" }
                        "Previous"
                    }
                }
                PaginationItem {
                    Button {
                        variant: ButtonVariant::Ghost,
                        class: "rounded-full pe-2.5",
                        disabled: is_last_page,
                        onclick: go_to_next_page,
                        "Next"
                        ArrowRightIcon { class: "opacity-60 transition-transform duration-150 group-hover/button:translate-x-0.5" }
                    }
                }
            }
        }
    }
}
