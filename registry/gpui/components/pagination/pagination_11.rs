use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationLink,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const FIRST_PAGE: i32 = 1;

const TOTAL_PAGES: i32 = 10;

#[derive(Clone)]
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

fn page_option_item_label(row: &PageOption) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

fn page_options_item_labels() -> Vec<ItemLabel> {
    PAGE_OPTIONS.iter().map(page_option_item_label).collect()
}

pub struct Pagination11 {
    key: Key,
}

component!(Pagination11);
ndekoui_gpui::default_new!(Pagination11);

#[allow(dead_code)]
impl Pagination11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pagination11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_page = use_signal(window, cx, || FIRST_PAGE);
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
        let show_page = move |page: i32| {
            let target = clamp_page(page);
            current_page.set(target);
        };
        let go_to_page = {
            let show_page = show_page.clone();
            move |_: ClickEvent, page: i32| {
                prevent_default();
                show_page(page);
            }
        };
        let select_page = move |page: i32| show_page(page);
        Pagination::new().child(
            PaginationContent::new()
                .child(
                    PaginationItem::new().child(
                        PaginationLink::new()
                            .look(Look::new().rounded_full())
                            .href(href)
                            .aria_label("Go to first page")
                            .is_disabled(is_first_page)
                            .on_click({
                                let go_to_page = go_to_page.clone();
                                move |event: ClickEvent| go_to_page(event, FIRST_PAGE)
                            })
                            .child(ChevronFirstIcon::new()),
                    ),
                )
                .child(
                    PaginationItem::new().child(
                        PaginationLink::new()
                            .look(Look::new().rounded_full())
                            .href(href_2)
                            .aria_label("Go to previous page")
                            .is_disabled(is_first_page)
                            .on_click({
                                let go_to_page = go_to_page.clone();
                                move |event: ClickEvent| go_to_page(event, previous_page)
                            })
                            .child(ChevronLeftIcon::new()),
                    ),
                )
                .child(
                    PaginationItem::new().child(
                        Select::new()
                            .items(items)
                            .value(value)
                            .on_value_change(move |value: Option<String>| {
                                let Some(value) = value else {
                                    return;
                                };
                                if let Ok(page) = value.parse::<i32>() {
                                    select_page(page)
                                }
                            })
                            .child(
                                SelectTrigger::new()
                                    .look(Look::new().w_fit().whitespace_nowrap().tabular())
                                    .aria_label("Select page")
                                    .child(SelectValue::new()),
                            )
                            .child(SelectContent::new().children(PAGE_OPTIONS.iter().map(
                                |option| {
                                    SelectItem::new()
                                        .key(option.value)
                                        .look(Look::new().tabular())
                                        .value(option.value.to_string())
                                        .child(option.label)
                                },
                            ))),
                    ),
                )
                .child(
                    PaginationItem::new().child(
                        PaginationLink::new()
                            .look(Look::new().rounded_full())
                            .href(href_3)
                            .aria_label("Go to next page")
                            .is_disabled(is_last_page)
                            .on_click({
                                let go_to_page = go_to_page.clone();
                                move |event: ClickEvent| go_to_page(event, next_page)
                            })
                            .child(ChevronRightIcon::new()),
                    ),
                )
                .child(
                    PaginationItem::new().child(
                        PaginationLink::new()
                            .look(Look::new().rounded_full())
                            .href(href_4)
                            .aria_label("Go to last page")
                            .is_disabled(is_last_page)
                            .on_click(move |event: ClickEvent| go_to_page(event, TOTAL_PAGES))
                            .child(ChevronLastIcon::new()),
                    ),
                ),
        )
    }
}
