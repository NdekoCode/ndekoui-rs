use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;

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

#[derive(Clone)]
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

fn rows_per_page_entry_item_label(row: &RowsPerPageEntry) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

fn rows_per_page_item_labels() -> Vec<ItemLabel> {
    ROWS_PER_PAGE
        .iter()
        .map(rows_per_page_entry_item_label)
        .collect()
}

pub struct Pagination10 {
    key: Key,
}

component!(Pagination10);
ndekoui_gpui::default_new!(Pagination10);

#[allow(dead_code)]
impl Pagination10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pagination10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rows_per_page = use_signal(window, cx, || 25);
        let page = use_signal(window, cx, || FIRST_PAGE);
        let id = use_id(window, cx);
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
        let show_page = {
            let total_pages = total_pages.clone();
            move |target: i32| {
                let at_least_first = FIRST_PAGE.max(target);
                let next_current = (total_pages as i32).min(at_least_first);
                page.set(next_current);
            }
        };
        let go_to_page = {
            let show_page = show_page.clone();
            move |_: ClickEvent, target: i32| {
                prevent_default();
                show_page(target);
            }
        };
        let change_rows_per_page = move |rows: i32| {
            rows_per_page.set(rows);
            show_page(FIRST_PAGE);
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_x_8()
                    .gap_y_3(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        Label::new()
                            .look(Look::new().whitespace_nowrap())
                            .r#for(id.clone())
                            .child("Rows per page"),
                    )
                    .child(
                        Select::new()
                            .items(items)
                            .value(value)
                            .on_value_change(move |value: Option<String>| {
                                let Some(value) = value else {
                                    return;
                                };
                                if let Ok(rows) = value.parse::<i32>() {
                                    change_rows_per_page(rows)
                                }
                            })
                            .child(
                                SelectTrigger::new()
                                    .look(Look::new().w_fit().whitespace_nowrap())
                                    .id(id)
                                    .child(SelectValue::new()),
                            )
                            .child(SelectContent::new().children(ROWS_PER_PAGE.iter().map(
                                |option| {
                                    SelectItem::new()
                                        .key(option.value)
                                        .value(option.value.to_string())
                                        .child(option.label)
                                },
                            ))),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_grow_1()
                            .justify_end()
                            .text_size(px(13.0))
                            .whitespace_nowrap()
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!("Rows {range_label} of {TOTAL_ROWS}")),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline())
                            .data("aria-hidden", true)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .flex()
                                            .items_baseline(),
                                    )
                                    .child(MotionNumber::new().value(number_value))
                                    .child("-")
                                    .child(MotionNumber::new().value(number_value_2)),
                            )
                            .child("\u{a0}of\u{a0}")
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().foreground))
                                    .child(TOTAL_ROWS.to_string()),
                            ),
                    ),
            )
            .child(
                Pagination::new().look(Look::new().mx_0().w_auto()).child(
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
                                    .on_click(move |event: ClickEvent| {
                                        go_to_page(event, total_pages as i32)
                                    })
                                    .child(ChevronLastIcon::new()),
                            ),
                        ),
                ),
            )
    }
}
