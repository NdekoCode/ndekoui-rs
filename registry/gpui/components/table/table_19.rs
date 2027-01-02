use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::parts::account_table::AccountsTable;
use super::parts::accounts::{
    AccountColumn, INITIAL_SORTING, all_accounts, next_sorting, page_count_of, page_of,
    resized_page_index, sorted_accounts,
};

const FIRST_PAGE_SIZE: usize = 5;

const PAGES_TO_DISPLAY: i64 = 5;

#[derive(Clone)]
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

fn current_pill_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .absolute()
        .inset_0()
        .rounded_full()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn page_button_look() -> Look {
    Look::new()
        .rounded_full()
        .tabular()
        .when_data("aria-current=page", |look| {
            look.hover(|look| look.bg(transparent_black()))
        })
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

fn index_of(page: i64) -> usize {
    let index = page - 1;
    usize::try_from(index).unwrap_or(0)
}

fn page_size_item_label(row: &PageSize) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

fn page_sizes_item_labels() -> Vec<ItemLabel> {
    PAGE_SIZES.iter().map(page_size_item_label).collect()
}

struct CurrentPill {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(CurrentPill);

impl CurrentPill {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for CurrentPill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div().look(current_pill_look()).carried(mark)
    }
}

pub struct Table19 {
    key: Key,
}

component!(Table19);
ndekoui_gpui::default_new!(Table19);

#[allow(dead_code)]
impl Table19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_pill = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let travel_transition = travel_transition_of(should_reduce_motion());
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
        let pages_before = index as i64;
        let current_page = pages_before + 1;
        let total_pages = page_count as i64;
        let page_window = use_pagination(current_page, total_pages, PAGES_TO_DISPLAY);
        let cannot_go_back = index == 0;
        let cannot_go_forward = index + 1 >= page_count;
        let page_value = current_page as f64;
        let total_value = total_pages as f64;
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
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .max_sm(|look| look.flex_col()),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_1()
                                    .text_size(px(13.0))
                                    .whitespace_nowrap()
                                    .tabular(),
                            )
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(format!("Page {current_page} of {total_pages}")),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_baseline())
                                    .data("aria-hidden", true)
                                    .child("Page\u{a0}")
                                    .child(
                                        MotionNumber::new()
                                            .look(Look::new().text_color(theme().foreground))
                                            .value(page_value),
                                    )
                                    .child("\u{a0}of\u{a0}")
                                    .child(
                                        MotionNumber::new()
                                            .look(Look::new().text_color(theme().foreground))
                                            .value(total_value),
                                    ),
                            ),
                    )
                    .child(
                        Pagination::new().look(Look::new().flex_grow_1()).child(
                            PaginationContent::new()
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
                                .when(page_window.show_left_ellipsis, |parent| {
                                    parent.child(
                                        PaginationItem::new().child(PaginationEllipsis::new()),
                                    )
                                })
                                .children(page_window.pages.iter().copied().map(|page_number| {
                                    PaginationItem::new().key(page_number.to_string()).child(
                                        Button::new()
                                            .look(page_button_look())
                                            .size(ButtonSize::Icon)
                                            .variant(ButtonVariant::Ghost)
                                            .on_click({
                                                let page_index = page_index.clone();
                                                let page_number = page_number.clone();
                                                move |_| page_index.set(index_of(page_number))
                                            })
                                            .when_some(
                                                aria_current_of(page_number == current_page),
                                                |parent, text| parent.aria_current(text),
                                            )
                                            .when(page_number == current_page, |parent| {
                                                parent.child(CurrentPill::new(
                                                    current_pill,
                                                    travel_transition,
                                                ))
                                            })
                                            .child(
                                                div()
                                                    .look(Look::new().relative())
                                                    .child(page_number.to_string()),
                                            ),
                                    )
                                }))
                                .when(page_window.show_right_ellipsis, |parent| {
                                    parent.child(
                                        PaginationItem::new().child(PaginationEllipsis::new()),
                                    )
                                })
                                .child(
                                    PaginationItem::new().child(
                                        Button::new()
                                            .size(ButtonSize::Icon)
                                            .variant(ButtonVariant::Outline)
                                            .on_click(move |_| page_index.set(index + 1))
                                            .disabled(cannot_go_forward)
                                            .aria_label("Go to next page")
                                            .child(ChevronRightIcon::new()),
                                    ),
                                ),
                        ),
                    )
                    .child(
                        div().look(Look::new().flex().flex_1().justify_end()).child(
                            Select::new()
                                .items(items)
                                .value(size_value)
                                .on_value_change(change_page_size)
                                .child(
                                    SelectTrigger::new()
                                        .look(Look::new().w_fit().whitespace_nowrap().tabular())
                                        .aria_label("Rows per page")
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
                    ),
            )
    }
}
