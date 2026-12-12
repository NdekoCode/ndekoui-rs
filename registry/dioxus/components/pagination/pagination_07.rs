use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
};

const FIRST_PAGE: i64 = 1;

const TOTAL_PAGES: i64 = 10;

const PAGES_TO_DISPLAY: i64 = 5;

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const CURRENT_PILL: &str = "bg-card hairline-ring ring-foreground/12 dark:bg-foreground/[0.04] dark:ring-foreground/15 absolute inset-0 rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

const LINK: &str = "rounded-full";

fn travel_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    TRAVEL_TRANSITION
}

fn aria_current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

fn clamp_page(page: i64) -> i64 {
    let at_least_first = page.max(FIRST_PAGE);
    at_least_first.min(TOTAL_PAGES)
}

fn href_of(page: i64) -> String {
    format!("#/page/{page}")
}

/// The pill behind the current page, travelling to the next current page
/// as a `layoutId` does.
#[component]
fn CurrentPill(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            class: CURRENT_PILL,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

/// Round page links with first and last page buttons, the current page on
/// a pill that slides from page to page.
#[component]
pub fn Pagination07() -> Element {
    let current_pill = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_transition = travel_transition_of(should_reduce_motion());
    let mut current_page = use_signal(|| FIRST_PAGE);
    let current = current_page();
    let window = use_pagination(current, TOTAL_PAGES, PAGES_TO_DISPLAY);
    let previous_page = current - 1;
    let next_page = current + 1;
    let is_first_page = current == FIRST_PAGE;
    let is_last_page = current == TOTAL_PAGES;
    let mut go_to_page = move |event: MouseEvent, page: i64| {
        event.prevent_default();
        let target = clamp_page(page);
        current_page.set(target);
    };
    rsx! {
        Pagination {
            PaginationContent {
                PaginationItem {
                    PaginationLink {
                        href: href_of(FIRST_PAGE),
                        aria_label: "Go to first page",
                        is_disabled: is_first_page,
                        onclick: move |event| go_to_page(event, FIRST_PAGE),
                        class: LINK,
                        ChevronFirstIcon {}
                    }
                }
                PaginationItem {
                    PaginationLink {
                        href: href_of(previous_page),
                        aria_label: "Go to previous page",
                        is_disabled: is_first_page,
                        onclick: move |event| go_to_page(event, previous_page),
                        class: LINK,
                        ChevronLeftIcon {}
                    }
                }
                if window.show_left_ellipsis {
                    PaginationItem { PaginationEllipsis {} }
                }
                for page in window.pages.iter().copied() {
                    PaginationItem { key: "{page}",
                        PaginationLink {
                            href: href_of(page),
                            aria_current: aria_current_of(page == current),
                            onclick: move |event| go_to_page(event, page),
                            class: LINK,
                            if page == current {
                                CurrentPill {
                                    travel: current_pill,
                                    transition: travel_transition,
                                }
                            }
                            span { class: "relative", "{page}" }
                        }
                    }
                }
                if window.show_right_ellipsis {
                    PaginationItem { PaginationEllipsis {} }
                }
                PaginationItem {
                    PaginationLink {
                        href: href_of(next_page),
                        aria_label: "Go to next page",
                        is_disabled: is_last_page,
                        onclick: move |event| go_to_page(event, next_page),
                        class: LINK,
                        ChevronRightIcon {}
                    }
                }
                PaginationItem {
                    PaginationLink {
                        href: href_of(TOTAL_PAGES),
                        aria_label: "Go to last page",
                        is_disabled: is_last_page,
                        onclick: move |event| go_to_page(event, TOTAL_PAGES),
                        class: LINK,
                        ChevronLastIcon {}
                    }
                }
            }
        }
    }
}
