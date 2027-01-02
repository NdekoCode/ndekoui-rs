use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
};

const FIRST_PAGE: i64 = 1;

const TOTAL_PAGES: i64 = 10;

const PAGES_TO_DISPLAY: i64 = 5;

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

fn clamp_page(page: i64) -> i64 {
    let at_least_first = page.max(FIRST_PAGE);
    at_least_first.min(TOTAL_PAGES)
}

fn href_of(page: i64) -> String {
    format!("#/page/{page}")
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

pub struct Pagination07 {
    key: Key,
}

component!(Pagination07);
ndekoui_gpui::default_new!(Pagination07);

#[allow(dead_code)]
impl Pagination07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pagination07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_pill = use_travel_group(window, cx);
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
                .child(
                    PaginationItem::new().child(
                        PaginationLink::new()
                            .look(link_look())
                            .href(href_of(FIRST_PAGE))
                            .aria_label("Go to first page")
                            .is_disabled(is_first_page)
                            .on_click({
                                let go_to_page = go_to_page.clone();
                                move |event| go_to_page(event, FIRST_PAGE)
                            })
                            .child(ChevronFirstIcon::new()),
                    ),
                )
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
                    parent.child(PaginationItem::new().child(PaginationEllipsis::new()))
                })
                .children(page_window.pages.iter().copied().map(|page| {
                    PaginationItem::new().key(page.to_string()).child(
                        PaginationLink::new()
                            .look(link_look())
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
                                parent.child(CurrentPill::new(current_pill, travel_transition))
                            })
                            .child(div().look(Look::new().relative()).child(page.to_string())),
                    )
                }))
                .when(page_window.show_right_ellipsis, |parent| {
                    parent.child(PaginationItem::new().child(PaginationEllipsis::new()))
                })
                .child(
                    PaginationItem::new().child(
                        PaginationLink::new()
                            .look(link_look())
                            .href(href_of(next_page))
                            .aria_label("Go to next page")
                            .is_disabled(is_last_page)
                            .on_click({
                                let go_to_page = go_to_page.clone();
                                move |event| go_to_page(event, next_page)
                            })
                            .child(ChevronRightIcon::new()),
                    ),
                )
                .child(
                    PaginationItem::new().child(
                        PaginationLink::new()
                            .look(link_look())
                            .href(href_of(TOTAL_PAGES))
                            .aria_label("Go to last page")
                            .is_disabled(is_last_page)
                            .on_click(move |event| go_to_page(event, TOTAL_PAGES))
                            .child(ChevronLastIcon::new()),
                    ),
                ),
        )
    }
}
