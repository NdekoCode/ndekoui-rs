use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon, EllipsisIcon};
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};

const FIRST_PAGE: i64 = 1;

const TOTAL_PAGES: i64 = 10;

const PAGES_TO_DISPLAY: i64 = 5;

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

fn segment_look() -> Look {
    Look::new()
        .rounded_none()
        .tabular()
        .focus_visible(|look| look.z(10))
}

fn current_fill_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .absolute()
        .inset_0()
        .dark(|look| look.bg(theme().foreground.opacity(0.1)))
}

fn edge_segment_look() -> Look {
    Look::new().when_data("disabled", |look| {
        look.text_color(theme().foreground.opacity(0.3))
            .opacity(1.0)
    })
}

fn ellipsis_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .rounded_none()
}

fn ellipsis_segment_looks() -> Look {
    let variants = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    cn([variants, ellipsis_look()])
}

fn edge_looks(side: Look) -> Look {
    cn([segment_look(), edge_segment_look(), side])
}

struct EllipsisSegment {
    key: Key,
}

component!(EllipsisSegment);

impl EllipsisSegment {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EllipsisSegment {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        PaginationItem::new().child(
            div()
                .look(ellipsis_segment_looks())
                .data("aria-hidden", true)
                .child(EllipsisIcon::new()),
        )
    }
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

fn clamp_page(page: i64) -> i64 {
    let at_least_first = page.max(FIRST_PAGE);
    at_least_first.min(TOTAL_PAGES)
}

fn href_of(page: i64) -> String {
    format!("#/page/{page}")
}

struct CurrentFill {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(CurrentFill);

impl CurrentFill {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for CurrentFill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div().look(current_fill_look()).carried(mark)
    }
}

pub struct Pagination08 {
    key: Key,
}

component!(Pagination08);
ndekoui_gpui::default_new!(Pagination08);

#[allow(dead_code)]
impl Pagination08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pagination08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_fill = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let travel_transition = travel_transition_of(should_reduce_motion());
        let current_page = use_signal(window, cx, || FIRST_PAGE);
        let current = current_page();
        let page_window = use_pagination(current, TOTAL_PAGES, PAGES_TO_DISPLAY);
        let previous_page = current - 1;
        let next_page = current + 1;
        let is_first_page = current == FIRST_PAGE;
        let is_last_page = current == TOTAL_PAGES;
        let go_to_page = move |_: ClickEvent, page: i64| {
            prevent_default();
            let target = clamp_page(page);
            current_page.set(target);
        };
        Pagination::new().child(
            PaginationContent::new()
                .look(
                    Look::new()
                        .gap_0()
                        .children_look(|look| look.not_first(|look| look.ml_neg_px())),
                )
                .child(
                    PaginationItem::new().child(
                        Button::new()
                            .look(edge_looks(Look::new().rounded_l_full()))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Icon)
                            .disabled(is_first_page)
                            .href(href_of(previous_page))
                            .aria_label("Go to previous page")
                            .on_click({
                                let go_to_page = go_to_page.clone();
                                move |event| go_to_page(event, previous_page)
                            })
                            .child(ChevronLeftIcon::new()),
                    ),
                )
                .when(page_window.show_left_ellipsis, |parent| {
                    parent.child(EllipsisSegment::new())
                })
                .children(page_window.pages.iter().copied().map(|page| {
                    PaginationItem::new().key(page.to_string()).child(
                        Button::new()
                            .look(segment_look())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Icon)
                            .href(href_of(page))
                            .when_some(aria_current_of(page == current), |parent, text| {
                                parent.aria_current(text)
                            })
                            .on_click({
                                let go_to_page = go_to_page.clone();
                                let page = page.clone();
                                move |event| go_to_page(event, page)
                            })
                            .when(page == current, |parent| {
                                parent.child(CurrentFill::new(current_fill, travel_transition))
                            })
                            .child(div().look(Look::new().relative()).child(page.to_string())),
                    )
                }))
                .when(page_window.show_right_ellipsis, |parent| {
                    parent.child(EllipsisSegment::new())
                })
                .child(
                    PaginationItem::new().child(
                        Button::new()
                            .look(edge_looks(Look::new().rounded_r_full()))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Icon)
                            .disabled(is_last_page)
                            .href(href_of(next_page))
                            .aria_label("Go to next page")
                            .on_click(move |event| go_to_page(event, next_page))
                            .child(ChevronRightIcon::new()),
                    ),
                ),
        )
    }
}
