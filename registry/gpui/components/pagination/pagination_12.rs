use gpui::ClickEvent;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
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
    Look::new().rounded_full().max_sm(|look| look.size_8())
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

fn leading_integer_of(text: &str) -> Option<i64> {
    let trimmed = text.trim_start();
    let unsigned = trimmed.trim_start_matches(['+', '-']);
    let sign_length = trimmed.len() - unsigned.len();
    let digit_count = unsigned.chars().take_while(char::is_ascii_digit).count();
    let end = sign_length + digit_count;
    trimmed[..end].parse().ok()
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

pub struct Pagination12 {
    key: Key,
}

component!(Pagination12);
ndekoui_gpui::default_new!(Pagination12);

#[allow(dead_code)]
impl Pagination12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pagination12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_pill = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let travel_transition = travel_transition_of(should_reduce_motion());
        let id = use_id(window, cx);
        let current_page = use_signal(window, cx, || FIRST_PAGE);
        let typed_page = use_signal(window, cx, || FIRST_PAGE.to_string());
        let current = current_page();
        let page_window = use_pagination(current, TOTAL_PAGES, PAGES_TO_DISPLAY);
        let previous_page = current - 1;
        let next_page = current + 1;
        let is_first_page = current == FIRST_PAGE;
        let is_last_page = current == TOTAL_PAGES;
        let show_page = {
            let typed_page = typed_page.clone();
            move |page: i64| {
                let target = clamp_page(page);
                current_page.set(target);
                typed_page.set(target.to_string());
            }
        };
        let go_to_page = {
            let show_page = show_page.clone();
            move |_: ClickEvent, page: i64| {
                prevent_default();
                show_page(page);
            }
        };
        let commit_typed_page = {
            let current = current.clone();
            let typed_page = typed_page.clone();
            move || {
                let typed = typed_page();
                let Some(requested_page) = leading_integer_of(&typed) else {
                    typed_page.set(current.to_string());
                    return;
                };
                show_page(requested_page);
            }
        };
        let go_to_typed_page = {
            let commit_typed_page = commit_typed_page.clone();
            move |_: FormEvent| {
                prevent_default();
                commit_typed_page();
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap_x_4()
                    .gap_y_3()
                    .sm(|look| look.justify_between()),
            )
            .child(
                Pagination::new().look(Look::new().mx_0().w_auto()).child(
                    PaginationContent::new()
                        .look(Look::new().max_sm(|look| look.gap_0p5()))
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
                                        parent.child(CurrentPill::new(
                                            current_pill,
                                            travel_transition,
                                        ))
                                    })
                                    .child(
                                        div().look(Look::new().relative()).child(page.to_string()),
                                    ),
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
                                    .on_click(move |event| go_to_page(event, next_page))
                                    .child(ChevronRightIcon::new()),
                            ),
                        ),
                ),
            )
            .child(control::form(
                go_to_typed_page,
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        Label::new()
                            .look(Look::new().whitespace_nowrap())
                            .r#for(id.clone())
                            .child("Go to page"),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().w(rems(3.5)).text_center().tabular())
                            .id(id)
                            .value(typed_page())
                            .on_value_change(move |value: String| typed_page.set(value))
                            .on_blur(move |_| commit_typed_page()),
                    ),
            ))
    }
}
