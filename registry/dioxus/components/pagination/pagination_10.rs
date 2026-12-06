use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_dioxus::use_id;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::label::Label;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationLink,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const FIRST_PAGE: i32 = 1;

const TOTAL_ROWS: i32 = 100;

struct RowsPerPageEntry {
    value: i32,
    label: &'static str,
}

const ROWS_PER_PAGE: [RowsPerPageEntry; 4] = [
    RowsPerPageEntry {
        value: 10,
        label: "10",
    },
    RowsPerPageEntry {
        value: 25,
        label: "25",
    },
    RowsPerPageEntry {
        value: 50,
        label: "50",
    },
    RowsPerPageEntry {
        value: 100,
        label: "100",
    },
];

fn href_of(page: i32) -> String {
    format!("#/page/{page}")
}

fn range_of(page: i32, rows_per_page: i32) -> Range {
    let pages_before = page - 1;
    let rows_before = pages_before * rows_per_page;
    let first_row = rows_before + 1;
    let last_row_of_page = page * rows_per_page;
    let last_row = TOTAL_ROWS.min(last_row_of_page);
    Range {
        first_row,
        last_row,
    }
}

#[derive(Clone, Copy)]
struct Range {
    first_row: i32,
    last_row: i32,
}

/// The label the trigger shows for one row's value.
fn rows_per_page_entry_item_label(row: &RowsPerPageEntry) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

/// The labels the trigger shows for the values of `ROWS_PER_PAGE`.
fn rows_per_page_item_labels() -> Vec<ItemLabel> {
    ROWS_PER_PAGE
        .iter()
        .map(rows_per_page_entry_item_label)
        .collect()
}

/// Rows per page, the visible row range and arrows to the first and last page.
#[component]
pub fn Pagination10() -> Element {
    let mut rows_per_page = use_signal(|| 25);
    let mut page = use_signal(|| FIRST_PAGE);
    let id = use_id();
    let total_pages = (f64::from(TOTAL_ROWS) / f64::from(rows_per_page())).ceil();
    let range = range_of(page(), rows_per_page());
    let range_label = format!("{}-{}", range.first_row, range.last_row);
    let previous_page = page() - 1;
    let next_page = page() + 1;
    let is_first_page = page() == FIRST_PAGE;
    let is_last_page = f64::from(page()) == total_pages;
    let items = rows_per_page_item_labels();
    let value = Some(rows_per_page().to_string());
    let number_value = f64::from(range.first_row);
    let number_value_2 = f64::from(range.last_row);
    let href = href_of(FIRST_PAGE);
    let href_2 = href_of(previous_page);
    let href_3 = href_of(next_page);
    let href_4 = href_of(total_pages as i32);
    let mut show_page = move |target: i32| {
        let at_least_first = FIRST_PAGE.max(target);
        let next_current = (total_pages as i32).min(at_least_first);
        page.set(next_current);
    };
    let mut go_to_page = move |event: Event<MouseData>, target: i32| {
        event.prevent_default();
        show_page(target);
    };
    let mut change_rows_per_page = move |rows: i32| {
        rows_per_page.set(rows);
        show_page(FIRST_PAGE);
    };
    rsx! {
        div { class: "flex flex-wrap items-center justify-between gap-x-8 gap-y-3",
            div { class: "flex items-center gap-3",
                Label { r#for: "{id}", class: "whitespace-nowrap", "Rows per page" }
                Select {
                    items,
                    value,
                    on_value_change: move |value: Option<String>| {
                        let Some(value) = value else {
                            return;
                        };
                        if let Ok(rows) = value.parse::<i32>() {
                            change_rows_per_page(rows)
                        }
                    },
                    SelectTrigger { id: "{id}", class: "w-fit whitespace-nowrap", SelectValue {
                    } }
                    SelectContent {
                        for option in ROWS_PER_PAGE.iter() {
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
                class: "text-muted-foreground flex grow justify-end text-[13px] whitespace-nowrap tabular-nums",
                aria_live: "polite",
                span { class: "sr-only",
                    "Rows "
                    "{range_label}"
                    " of "
                    "{TOTAL_ROWS}"
                }
                span { class: "inline-flex items-baseline", aria_hidden: "true",
                    span { class: "text-foreground inline-flex items-baseline",
                        MotionNumber { value: number_value }
                        "-"
                        MotionNumber { value: number_value_2 }
                    }
                    " of "
                    span { class: "text-foreground", "{TOTAL_ROWS}" }
                }
            }
            Pagination { class: "mx-0 w-auto",
                PaginationContent {
                    PaginationItem {
                        PaginationLink {
                            href,
                            aria_label: "Go to first page",
                            is_disabled: is_first_page,
                            onclick: move |event: Event<MouseData>| go_to_page(event, FIRST_PAGE),
                            class: "rounded-full",
                            ChevronFirstIcon {
                            }
                        }
                    }
                    PaginationItem {
                        PaginationLink {
                            href: href_2,
                            aria_label: "Go to previous page",
                            is_disabled: is_first_page,
                            onclick: move |event: Event<MouseData>| go_to_page(event, previous_page),
                            class: "rounded-full",
                            ChevronLeftIcon {
                            }
                        }
                    }
                    PaginationItem {
                        PaginationLink {
                            href: href_3,
                            aria_label: "Go to next page",
                            is_disabled: is_last_page,
                            onclick: move |event: Event<MouseData>| go_to_page(event, next_page),
                            class: "rounded-full",
                            ChevronRightIcon {
                            }
                        }
                    }
                    PaginationItem {
                        PaginationLink {
                            href: href_4,
                            aria_label: "Go to last page",
                            is_disabled: is_last_page,
                            onclick: move |event: Event<MouseData>| go_to_page(event, total_pages as i32),
                            class: "rounded-full",
                            ChevronLastIcon {
                            }
                        }
                    }
                }
            }
        }
    }
}
