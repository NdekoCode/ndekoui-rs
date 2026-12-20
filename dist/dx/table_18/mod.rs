use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_dioxus::use_id;

use crate::components::motion_number::MotionNumber;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::label::Label;
use crate::components::pagination::{Pagination, PaginationContent, PaginationItem};
use crate::components::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use self::parts::account_table::AccountsTable;
use self::parts::accounts::{
    AccountColumn, INITIAL_SORTING, all_accounts, next_sorting, page_count_of, page_of, range_of,
    resized_page_index, sorted_accounts,
};

const FIRST_PAGE_SIZE: usize = 5;

struct PageSize {
    value: usize,
    label: &'static str,
}

const PAGE_SIZES: [PageSize; 4] = [
    PageSize {
        value: 5,
        label: "5",
    },
    PageSize {
        value: 10,
        label: "10",
    },
    PageSize {
        value: 25,
        label: "25",
    },
    PageSize {
        value: 50,
        label: "50",
    },
];

/// The label the trigger shows for one row's value.
fn page_size_item_label(row: &PageSize) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

/// The labels the trigger shows for the values of `PAGE_SIZES`.
fn page_sizes_item_labels() -> Vec<ItemLabel> {
    PAGE_SIZES.iter().map(page_size_item_label).collect()
}

/// Accounts read a page at a time: sortable columns, a rows per page
/// select, the rows on show and arrows to the first, previous, next and
/// last page.
#[component]
pub fn Table18() -> Element {
    let page_size_id = use_id();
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
    let range = range_of(index, size, row_count);
    let first_row = range.first_row;
    let last_row = range.last_row;
    let first_value = first_row as f64;
    let last_value = last_row as f64;
    let cannot_go_back = index == 0;
    let cannot_go_forward = index + 1 >= page_count;
    let last_index = page_count.saturating_sub(1);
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
            div { class: "flex flex-wrap items-center justify-between gap-x-8 gap-y-3",
                div { class: "flex items-center gap-3",
                    Label { r#for: "{page_size_id}", class: "max-sm:sr-only", "Rows per page" }
                    Select {
                        items,
                        value: size_value,
                        on_value_change: change_page_size,
                        SelectTrigger { id: "{page_size_id}", class: "w-fit tabular-nums", SelectValue {} }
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
                p {
                    aria_live: "polite",
                    class: "text-muted-foreground flex grow justify-end text-[13px] whitespace-nowrap tabular-nums",
                    span { class: "sr-only", "Showing rows {first_row} to {last_row} of {row_count}" }
                    span {
                        aria_hidden: "true",
                        class: "inline-flex items-baseline",
                        span { class: "text-foreground inline-flex items-baseline",
                            MotionNumber { value: first_value }
                            "–"
                            MotionNumber { value: last_value }
                        }
                        "\u{a0}of\u{a0}"
                        span { class: "text-foreground", "{row_count}" }
                    }
                }
                Pagination { class: "mx-0 w-auto",
                    PaginationContent {
                        PaginationItem {
                            Button {
                                size: ButtonSize::Icon,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| page_index.set(0),
                                disabled: cannot_go_back,
                                aria_label: "Go to first page",
                                ChevronFirstIcon {}
                            }
                        }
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
                        PaginationItem {
                            Button {
                                size: ButtonSize::Icon,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| page_index.set(last_index),
                                disabled: cannot_go_forward,
                                aria_label: "Go to last page",
                                ChevronLastIcon {}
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
