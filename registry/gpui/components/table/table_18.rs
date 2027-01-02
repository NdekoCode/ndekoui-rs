use ndekoui_gpui::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::parts::account_table::AccountsTable;
use super::parts::accounts::{
    AccountColumn, INITIAL_SORTING, all_accounts, next_sorting, page_count_of, page_of, range_of,
    resized_page_index, sorted_accounts,
};

const FIRST_PAGE_SIZE: usize = 5;

#[derive(Clone)]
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

fn page_size_item_label(row: &PageSize) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

fn page_sizes_item_labels() -> Vec<ItemLabel> {
    PAGE_SIZES.iter().map(page_size_item_label).collect()
}

pub struct Table18 {
    key: Key,
}

component!(Table18);
ndekoui_gpui::default_new!(Table18);

#[allow(dead_code)]
impl Table18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let page_size_id = use_id(window, cx);
        let sorting = use_signal(window, cx, || INITIAL_SORTING);
        let page_index = use_signal(window, cx, || 0_usize);
        let page_size = use_signal(window, cx, || FIRST_PAGE_SIZE);
        let selected: Signal<Vec<&'static str>> = use_signal(window, cx, Vec::new);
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
        let sort = {
            let page_index = page_index.clone();
            let sorting = sorting.clone();
            move |column: AccountColumn| {
                sorting.with_mut(|current| *current = next_sorting(*current, column));
                page_index.set(0);
            }
        };
        let change_page_size = {
            let index = index.clone();
            let page_index = page_index.clone();
            let size = size.clone();
            move |value: Option<String>| {
                let Some(value) = value else {
                    return;
                };
                let Ok(new_size) = value.parse::<usize>() else {
                    return;
                };
                let new_size = new_size.max(1);
                page_index.set(resized_page_index(index, size, new_size));
                page_size.set(new_size);
            }
        };
        let items = page_sizes_item_labels();
        let size_value = Some(size.to_string());
        div()
            .look(Look::new().flex().w_full().flex_col().gap_4())
            .child(AccountsTable::new(sorting(), page, selected).on_sort(sort))
            .child(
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
                                    .look(Look::new().max_sm(|look| look.sr_only()))
                                    .r#for(page_size_id.clone())
                                    .child("Rows per page"),
                            )
                            .child(
                                Select::new()
                                    .items(items)
                                    .value(size_value)
                                    .on_value_change(change_page_size)
                                    .child(
                                        SelectTrigger::new()
                                            .look(Look::new().w_fit().tabular())
                                            .id(page_size_id)
                                            .child(SelectValue::new()),
                                    )
                                    .child(SelectContent::new().children(PAGE_SIZES.iter().map(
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
                            .child(div().look(Look::new().sr_only()).child(format!(
                                "Showing rows {first_row} to {last_row} of {row_count}"
                            )))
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
                                            .child(MotionNumber::new().value(first_value))
                                            .child("–")
                                            .child(MotionNumber::new().value(last_value)),
                                    )
                                    .child("\u{a0}of\u{a0}")
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().foreground))
                                            .child(row_count.to_string()),
                                    ),
                            ),
                    )
                    .child(
                        Pagination::new().look(Look::new().mx_0().w_auto()).child(
                            PaginationContent::new()
                                .child(
                                    PaginationItem::new().child(
                                        Button::new()
                                            .size(ButtonSize::Icon)
                                            .variant(ButtonVariant::Outline)
                                            .on_click({
                                                let page_index = page_index.clone();
                                                move |_| page_index.set(0)
                                            })
                                            .disabled(cannot_go_back)
                                            .aria_label("Go to first page")
                                            .child(ChevronFirstIcon::new()),
                                    ),
                                )
                                .child(
                                    PaginationItem::new().child(
                                        Button::new()
                                            .size(ButtonSize::Icon)
                                            .variant(ButtonVariant::Outline)
                                            .on_click({
                                                let index = index.clone();
                                                let page_index = page_index.clone();
                                                move |_| page_index.set(index.saturating_sub(1))
                                            })
                                            .disabled(cannot_go_back)
                                            .aria_label("Go to previous page")
                                            .child(ChevronLeftIcon::new()),
                                    ),
                                )
                                .child(
                                    PaginationItem::new().child(
                                        Button::new()
                                            .size(ButtonSize::Icon)
                                            .variant(ButtonVariant::Outline)
                                            .on_click({
                                                let page_index = page_index.clone();
                                                move |_| page_index.set(index + 1)
                                            })
                                            .disabled(cannot_go_forward)
                                            .aria_label("Go to next page")
                                            .child(ChevronRightIcon::new()),
                                    ),
                                )
                                .child(
                                    PaginationItem::new().child(
                                        Button::new()
                                            .size(ButtonSize::Icon)
                                            .variant(ButtonVariant::Outline)
                                            .on_click(move |_| page_index.set(last_index))
                                            .disabled(cannot_go_forward)
                                            .aria_label("Go to last page")
                                            .child(ChevronLastIcon::new()),
                                    ),
                                ),
                        ),
                    ),
            )
    }
}
