use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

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

#[derive(Clone)]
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

fn link_look() -> Look {
    Look::new().rounded_full()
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

fn href_of(page: i64) -> String {
    format!("#/page/{page}")
}

fn total_pages_of(page_size: i64) -> i64 {
    let whole_pages = TOTAL_RESULTS / page_size;
    let has_rest = TOTAL_RESULTS % page_size > 0;
    if has_rest {
        return whole_pages + 1;
    }
    whole_pages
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

pub struct Pagination09 {
    key: Key,
}

component!(Pagination09);
ndekoui_gpui::default_new!(Pagination09);

#[allow(dead_code)]
impl Pagination09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pagination09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let page_size = use_signal(window, cx, || FIRST_PAGE_SIZE);
        let page = use_signal(window, cx, || FIRST_PAGE);
        let current_pill = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let travel_transition = travel_transition_of(should_reduce_motion());
        let current = page();
        let total_pages = total_pages_of(page_size());
        let page_window = use_pagination(current, total_pages, PAGES_TO_DISPLAY);
        let previous_page = current - 1;
        let next_page = current + 1;
        let is_first_page = current == FIRST_PAGE;
        let is_last_page = current == total_pages;
        let page_value = current as f64;
        let total_value = total_pages as f64;
        let show_page = {
            let total_pages = total_pages.clone();
            move |target: i64| {
                let at_least_first = target.max(FIRST_PAGE);
                let next_current = at_least_first.min(total_pages);
                page.set(next_current);
            }
        };
        let go_to_page = {
            let show_page = show_page.clone();
            move |_: ClickEvent, target: i64| {
                prevent_default();
                show_page(target);
            }
        };
        let change_page_size = {
            let page_size = page_size.clone();
            move |value: Option<String>| {
                let Some(value) = value else {
                    return;
                };
                let Ok(size) = value.parse::<i64>() else {
                    return;
                };
                page_size.set(size);
                show_page(FIRST_PAGE);
            }
        };
        let items = page_sizes_item_labels();
        let size_value = Some(page_size().to_string());
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_3(),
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
                            .child(format!("Page {current} of {total_pages}")),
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
                div()
                    .look(
                        Look::new()
                            .flex_grow_1()
                            .max_sm(|look| look.order(-9999).flex_basis(relative(1.0))),
                    )
                    .child(
                        Pagination::new().child(
                            PaginationContent::new()
                                .child(
                                    PaginationItem::new().child(
                                        PaginationLink::new()
                                            .look(link_look())
                                            .href(href_of(previous_page))
                                            .aria_label("Go to previous page")
                                            .is_disabled(is_first_page)
                                            .on_click({
                                                let go_to_page = go_to_page.clone();
                                                move |event| go_to_page(event, previous_page)
                                            })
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
                                        PaginationLink::new()
                                            .look(link_look())
                                            .href(href_of(page_number))
                                            .when_some(
                                                aria_current_of(page_number == current),
                                                |parent, text| parent.aria_current(text),
                                            )
                                            .on_click({
                                                let go_to_page = go_to_page.clone();
                                                let page_number = page_number.clone();
                                                move |event| go_to_page(event, page_number)
                                            })
                                            .when(page_number == current, |parent| {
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
                                        PaginationLink::new()
                                            .look(link_look())
                                            .href(href_of(next_page))
                                            .aria_label("Go to next page")
                                            .is_disabled(is_last_page)
                                            .on_click(move |event| go_to_page(event, next_page))
                                            .child(ChevronRightIcon::new()),
                                    ),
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
                                .look(Look::new().w_fit().whitespace_nowrap())
                                .aria_label("Results per page")
                                .child(SelectValue::new()),
                        )
                        .child(SelectContent::new().children(PAGE_SIZES.iter().map(|size| {
                            SelectItem::new()
                                .key(size.value.to_string())
                                .value(size.value.to_string())
                                .child(size.label)
                        }))),
                ),
            )
    }
}
