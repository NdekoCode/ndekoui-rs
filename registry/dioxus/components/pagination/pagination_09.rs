use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const FIRST_PAGE: i64 = 1;

const TOTAL_RESULTS: i64 = 100;

const PAGES_TO_DISPLAY: i64 = 5;

const FIRST_PAGE_SIZE: i64 = 10;

struct PageSize {
    value: i64,
    label: &'static str,
}

const PAGE_SIZES: [PageSize; 4] = [
    PageSize {
        value: 10,
        label: "10 / page",
    },
    PageSize {
        value: 20,
        label: "20 / page",
    },
    PageSize {
        value: 50,
        label: "50 / page",
    },
    PageSize {
        value: 100,
        label: "100 / page",
    },
];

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

fn href_of(page: i64) -> String {
    format!("#/page/{page}")
}

/// How many pages the results fill at `page_size` a page, the last one
/// maybe partly.
fn total_pages_of(page_size: i64) -> i64 {
    let whole_pages = TOTAL_RESULTS / page_size;
    let has_rest = TOTAL_RESULTS % page_size > 0;
    if has_rest {
        return whole_pages + 1;
    }
    whole_pages
}

/// The label the trigger shows for one row's value.
fn page_size_item_label(row: &PageSize) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

/// The labels the trigger shows for the values of `PAGE_SIZES`.
fn page_sizes_item_labels() -> Vec<ItemLabel> {
    PAGE_SIZES.iter().map(page_size_item_label).collect()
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

/// Page links between a rolling page count and a page size select; a new
/// page size goes back to the first page.
#[component]
pub fn Pagination09() -> Element {
    let mut page_size = use_signal(|| FIRST_PAGE_SIZE);
    let mut page = use_signal(|| FIRST_PAGE);
    let current_pill = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_transition = travel_transition_of(should_reduce_motion());
    let current = page();
    let total_pages = total_pages_of(page_size());
    let window = use_pagination(current, total_pages, PAGES_TO_DISPLAY);
    let previous_page = current - 1;
    let next_page = current + 1;
    let is_first_page = current == FIRST_PAGE;
    let is_last_page = current == total_pages;
    let page_value = current as f64;
    let total_value = total_pages as f64;
    let mut show_page = move |target: i64| {
        let at_least_first = target.max(FIRST_PAGE);
        let next_current = at_least_first.min(total_pages);
        page.set(next_current);
    };
    let mut go_to_page = move |event: MouseEvent, target: i64| {
        event.prevent_default();
        show_page(target);
    };
    let change_page_size = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        let Ok(size) = value.parse::<i64>() else {
            return;
        };
        page_size.set(size);
        show_page(FIRST_PAGE);
    };
    let items = page_sizes_item_labels();
    let size_value = Some(page_size().to_string());
    rsx! {
        div { class: "flex flex-wrap items-center justify-between gap-3",
            p {
                class: "text-muted-foreground flex-1 text-[13px] whitespace-nowrap tabular-nums",
                aria_live: "polite",
                span { class: "sr-only", "Page {current} of {total_pages}" }
                span { class: "inline-flex items-baseline", aria_hidden: "true",
                    "Page\u{a0}"
                    MotionNumber { value: page_value, class: "text-foreground" }
                    "\u{a0}of\u{a0}"
                    MotionNumber { value: total_value, class: "text-foreground" }
                }
            }
            div { class: "grow max-sm:order-first max-sm:basis-full",
                Pagination {
                    PaginationContent {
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
                        for page_number in window.pages.iter().copied() {
                            PaginationItem { key: "{page_number}",
                                PaginationLink {
                                    href: href_of(page_number),
                                    aria_current: aria_current_of(page_number == current),
                                    onclick: move |event| go_to_page(event, page_number),
                                    class: LINK,
                                    if page_number == current {
                                        CurrentPill {
                                            travel: current_pill,
                                            transition: travel_transition,
                                        }
                                    }
                                    span { class: "relative", "{page_number}" }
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
                    }
                }
            }
            div { class: "flex flex-1 justify-end",
                Select {
                    items,
                    value: size_value,
                    on_value_change: change_page_size,
                    SelectTrigger {
                        aria_label: "Results per page",
                        class: "w-fit whitespace-nowrap",
                        SelectValue {}
                    }
                    SelectContent {
                        for size in PAGE_SIZES.iter() {
                            SelectItem { key: "{size.value}", value: "{size.value}", "{size.label}" }
                        }
                    }
                }
            }
        }
    }
}
