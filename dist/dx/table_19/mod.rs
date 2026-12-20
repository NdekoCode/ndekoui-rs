use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::motion_number::MotionNumber;
use crate::components::use_pagination::use_pagination;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem,
};
use crate::components::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use self::parts::account_table::AccountsTable;
use self::parts::accounts::{
    AccountColumn, INITIAL_SORTING, all_accounts, next_sorting, page_count_of, page_of,
    resized_page_index, sorted_accounts,
};

const FIRST_PAGE_SIZE: usize = 5;

const PAGES_TO_DISPLAY: i64 = 5;

struct PageSize {
    value: usize,
    label: &'static str,
}

const PAGE_SIZES: [PageSize; 4] = [
    PageSize {
        value: 5,
        label: "5 / page",
    },
    PageSize {
        value: 10,
        label: "10 / page",
    },
    PageSize {
        value: 25,
        label: "25 / page",
    },
    PageSize {
        value: 50,
        label: "50 / page",
    },
];

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const CURRENT_PILL: &str = "bg-card hairline-ring ring-foreground/12 dark:bg-foreground/[0.04] dark:ring-foreground/15 absolute inset-0 rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

const PAGE_BUTTON: &str = "rounded-full tabular-nums aria-[current=page]:hover:bg-transparent";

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

/// The page index of page number `page`, counted from 1.
fn index_of(page: i64) -> usize {
    let index = page - 1;
    usize::try_from(index).unwrap_or(0)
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

/// Accounts read a page at a time: sortable columns, numbered pages under
/// a travelling pill, a rolling page count and a rows per page select.
#[component]
pub fn Table19() -> Element {
    let current_pill = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_transition = travel_transition_of(should_reduce_motion());
    let mut sorting = use_signal(|| INITIAL_SORTING);
    let mut page_index = use_signal(|| 0_usize);
    let mut page_size = use_signal(|| FIRST_PAGE_SIZE);
    let selected: Signal<Vec<&'static str>> = use_signal(Vec::new);
    let accounts = all_accounts();
    let row_count = accounts.len();
    let sorted = sorted_accounts(&accounts, sorting());
    let index = page_index();
    let size = page_size();
    let page = page_of(&sorted, index, size);
    let page_count = page_count_of(row_count, size);
    let pages_before = index as i64;
    let current_page = pages_before + 1;
    let total_pages = page_count as i64;
    let window = use_pagination(current_page, total_pages, PAGES_TO_DISPLAY);
    let cannot_go_back = index == 0;
    let cannot_go_forward = index + 1 >= page_count;
    let page_value = current_page as f64;
    let total_value = total_pages as f64;
    // A new sorting goes back to the first page.
    let sort = move |column: AccountColumn| {
        sorting.with_mut(|current| *current = next_sorting(*current, column));
        page_index.set(0);
    };
    // A new page size keeps the top row of the page in view.
    let change_page_size = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        let Ok(new_size) = value.parse::<usize>() else {
            return;
        };
        let new_size = new_size.max(1);
        page_index.set(resized_page_index(index, size, new_size));
        page_size.set(new_size);
    };
    let items = page_sizes_item_labels();
    let size_value = Some(size.to_string());
    rsx! {
        div { class: "flex w-full flex-col gap-4",
            AccountsTable {
                sorting: sorting(),
                on_sort: sort,
                page,
                selected,
            }
            div { class: "flex items-center justify-between gap-3 max-sm:flex-col",
                p {
                    aria_live: "polite",
                    class: "text-muted-foreground flex-1 text-[13px] whitespace-nowrap tabular-nums",
                    span { class: "sr-only", "Page {current_page} of {total_pages}" }
                    span {
                        aria_hidden: "true",
                        class: "inline-flex items-baseline",
                        "Page\u{a0}"
                        MotionNumber { value: page_value, class: "text-foreground" }
                        "\u{a0}of\u{a0}"
                        MotionNumber { value: total_value, class: "text-foreground" }
                    }
                }
                Pagination { class: "grow",
                    PaginationContent {
                        PaginationItem {
                            Button {
                                size: ButtonSize::Icon,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| page_index.set(index.saturating_sub(1)),
                                disabled: cannot_go_back,
                                aria_label: "Go to previous page",
                                ChevronLeftIcon {}
                            }
                        }
                        if window.show_left_ellipsis {
                            PaginationItem { PaginationEllipsis {} }
                        }
                        for page_number in window.pages.iter().copied() {
                            PaginationItem { key: "{page_number}",
                                Button {
                                    size: ButtonSize::Icon,
                                    variant: ButtonVariant::Ghost,
                                    onclick: move |_| page_index.set(index_of(page_number)),
                                    aria_current: aria_current_of(page_number == current_page),
                                    class: PAGE_BUTTON,
                                    if page_number == current_page {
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
                            Button {
                                size: ButtonSize::Icon,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| page_index.set(index + 1),
                                disabled: cannot_go_forward,
                                aria_label: "Go to next page",
                                ChevronRightIcon {}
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
                            aria_label: "Rows per page",
                            class: "w-fit whitespace-nowrap tabular-nums",
                            SelectValue {}
                        }
                        SelectContent {
                            for option in PAGE_SIZES.iter() {
                                SelectItem {
                                    key: "{option.value}",
                                    value: option.value.to_string(),
                                    "{option.label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
