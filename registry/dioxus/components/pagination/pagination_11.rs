use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};

use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationLink,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const FIRST_PAGE: i32 = 1;

const TOTAL_PAGES: i32 = 10;

struct PageOption {
    value: i32,
    label: &'static str,
}

const PAGE_OPTIONS: [PageOption; 10] = [
    PageOption {
        value: 1,
        label: "Page 1",
    },
    PageOption {
        value: 2,
        label: "Page 2",
    },
    PageOption {
        value: 3,
        label: "Page 3",
    },
    PageOption {
        value: 4,
        label: "Page 4",
    },
    PageOption {
        value: 5,
        label: "Page 5",
    },
    PageOption {
        value: 6,
        label: "Page 6",
    },
    PageOption {
        value: 7,
        label: "Page 7",
    },
    PageOption {
        value: 8,
        label: "Page 8",
    },
    PageOption {
        value: 9,
        label: "Page 9",
    },
    PageOption {
        value: 10,
        label: "Page 10",
    },
];

fn clamp_page(page: i32) -> i32 {
    let at_least_first = FIRST_PAGE.max(page);
    TOTAL_PAGES.min(at_least_first)
}

fn href_of(page: i32) -> String {
    format!("#/page/{page}")
}

/// The label the trigger shows for one row's value.
fn page_option_item_label(row: &PageOption) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

/// The labels the trigger shows for the values of `PAGE_OPTIONS`.
fn page_options_item_labels() -> Vec<ItemLabel> {
    PAGE_OPTIONS.iter().map(page_option_item_label).collect()
}

/// A select of every page between the arrows.
#[component]
pub fn Pagination11() -> Element {
    let mut current_page = use_signal(|| FIRST_PAGE);
    let previous_page = current_page() - 1;
    let next_page = current_page() + 1;
    let is_first_page = current_page() == FIRST_PAGE;
    let is_last_page = current_page() == TOTAL_PAGES;
    let href = href_of(FIRST_PAGE);
    let href_2 = href_of(previous_page);
    let items = page_options_item_labels();
    let value = Some(current_page().to_string());
    let href_3 = href_of(next_page);
    let href_4 = href_of(TOTAL_PAGES);
    let mut show_page = move |page: i32| {
        let target = clamp_page(page);
        current_page.set(target);
    };
    let mut go_to_page = move |event: Event<MouseData>, page: i32| {
        event.prevent_default();
        show_page(page);
    };
    let mut select_page = move |page: i32| show_page(page);
    rsx! {
        Pagination {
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
                    Select {
                        items,
                        value,
                        on_value_change: move |value: Option<String>| {
                            let Some(value) = value else {
                                return;
                            };
                            if let Ok(page) = value.parse::<i32>() {
                                select_page(page)
                            }
                        },
                        SelectTrigger {
                            aria_label: "Select page",
                            class: "w-fit whitespace-nowrap tabular-nums",
                            SelectValue {
                            }
                        }
                        SelectContent {
                            for option in PAGE_OPTIONS.iter() {
                                SelectItem {
                                    key: "{option.value}",
                                    value: option.value.to_string(),
                                    class: "tabular-nums",
                                    "{option.label}"
                                }
                            }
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
                        onclick: move |event: Event<MouseData>| go_to_page(event, TOTAL_PAGES),
                        class: "rounded-full",
                        ChevronLastIcon {
                        }
                    }
                }
            }
        }
    }
}
