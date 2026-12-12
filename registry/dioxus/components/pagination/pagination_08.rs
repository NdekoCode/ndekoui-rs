use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon, EllipsisIcon};
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};

const FIRST_PAGE: i64 = 1;

const TOTAL_PAGES: i64 = 10;

const PAGES_TO_DISPLAY: i64 = 5;

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const SEGMENT: &str = "rounded-none tabular-nums focus-visible:z-10";

const CURRENT_FILL: &str = "bg-foreground/[0.06] dark:bg-foreground/10 absolute inset-0";

const EDGE_SEGMENT: &str = "data-disabled:text-foreground/30 data-disabled:opacity-100";

const ELLIPSIS_LOOK: &str = "text-muted-foreground pointer-events-none rounded-none";

fn ellipsis_segment_classes() -> String {
    let variants = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    cn(&[&variants, ELLIPSIS_LOOK])
}

/// A segment at one end of the bar, rounded on `side`.
fn edge_classes(side: &str) -> String {
    cn(&[SEGMENT, EDGE_SEGMENT, side])
}

#[component]
fn EllipsisSegment() -> Element {
    rsx! {
        PaginationItem {
            span { aria_hidden: "true", class: ellipsis_segment_classes(), EllipsisIcon {} }
        }
    }
}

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

/// The fill behind the current page, travelling to the next current page
/// as a `layoutId` does.
#[component]
fn CurrentFill(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            class: CURRENT_FILL,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

/// Page links joined into one outlined bar, the current page's fill
/// sliding from page to page.
#[component]
pub fn Pagination08() -> Element {
    let current_fill = use_travel_group();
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
            PaginationContent { class: "gap-0 -space-x-px",
                PaginationItem {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        disabled: is_first_page,
                        href: href_of(previous_page),
                        aria_label: "Go to previous page",
                        onclick: move |event| go_to_page(event, previous_page),
                        class: edge_classes("rounded-s-full"),
                        ChevronLeftIcon {}
                    }
                }
                if window.show_left_ellipsis {
                    EllipsisSegment {}
                }
                for page in window.pages.iter().copied() {
                    PaginationItem { key: "{page}",
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Icon,
                            href: href_of(page),
                            aria_current: aria_current_of(page == current),
                            onclick: move |event| go_to_page(event, page),
                            class: SEGMENT,
                            if page == current {
                                CurrentFill {
                                    travel: current_fill,
                                    transition: travel_transition,
                                }
                            }
                            span { class: "relative", "{page}" }
                        }
                    }
                }
                if window.show_right_ellipsis {
                    EllipsisSegment {}
                }
                PaginationItem {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        disabled: is_last_page,
                        href: href_of(next_page),
                        aria_label: "Go to next page",
                        onclick: move |event| go_to_page(event, next_page),
                        class: edge_classes("rounded-e-full"),
                        ChevronRightIcon {}
                    }
                }
            }
        }
    }
}
