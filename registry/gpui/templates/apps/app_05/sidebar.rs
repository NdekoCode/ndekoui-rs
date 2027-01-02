use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CalendarCheckIcon, ChevronLeftIcon, ChevronRightIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::data::{CALENDARS, NOW, TODAY};
use super::dates::{date_of, long_date_of, month_cells, month_title_of};
use super::dom::focus_later;
use super::model::time_span_of;
use super::store::{Store, act};
use super::time_grid::calendar_dot_of;

fn cell_look() -> Look {
    Look::new()
        .relative()
        .aspect_square()
        .cursor_pointer()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const INITIALS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

fn cell_tone_of(is_chosen: bool, is_today: bool, is_outside: bool) -> Look {
    match (is_chosen, is_today, is_outside) {
        (true, _, _) => Look::new()
            .bg(theme().primary)
            .text_color(theme().primary_foreground)
            .font_weight(FontWeight::MEDIUM),
        (false, true, _) => Look::new()
            .bg(theme().primary.opacity(0.1))
            .text_color(theme().primary_ink)
            .font_weight(FontWeight::MEDIUM),
        (false, false, true) => Look::new()
            .text_color(theme().muted_foreground)
            .hover(|look| look.bg(theme().foreground.opacity(0.04))),
        (false, false, false) => {
            Look::new().hover(|look| look.bg(theme().foreground.opacity(0.05)))
        }
    }
}

fn show_day(store: Store, day: i32) {
    act(store, |agenda| agenda.go_to(day));
    focus_later("[data-sheet-open=\"calendars\"]");
}

pub fn start_event(store: Store) {
    act(store, |agenda| agenda.start_new());
    focus_later("[data-event-title]");
}

struct MiniMonth {
    key: Key,
    store: Store,
}

component!(MiniMonth);

impl MiniMonth {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for MiniMonth {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let agenda = store.read();
        let month = agenda.month;
        let shown_month = date_of(month).month;
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .role(Role::Region)
            .aria_label("Pick a day")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .pl_1p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(month_title_of(month)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Previous month")
                                    .on_click({
                                        let store = store.clone();
                                        move |_| act(store, |agenda| agenda.step_month(false))
                                    })
                                    .child(ChevronLeftIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Next month")
                                    .on_click({
                                        let store = store.clone();
                                        move |_| act(store, |agenda| agenda.step_month(true))
                                    })
                                    .child(ChevronRightIcon::new()),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(7).gap_px())
                    .children(INITIALS.iter().enumerate().map(|(index, initial)| {
                        div()
                            .id(format!("head-{index}"))
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .h_6()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .data("aria-hidden", true)
                            .child(*initial)
                    }))
                    .children(month_cells(month).into_iter().map(|day| {
                        html::button()
                            .key(day)
                            .look(cn([
                                cell_look(),
                                cell_tone_of(
                                    day == agenda.day,
                                    day == TODAY,
                                    date_of(day).month != shown_month,
                                ),
                            ]))
                            .aria_label(long_date_of(day))
                            .aria_pressed(day == agenda.day)
                            .on_click({
                                let day = day.clone();
                                let store = store.clone();
                                move |_| show_day(store, day)
                            })
                            .child(date_of(day).day.to_string())
                            .when(agenda.has_events_on(day), |parent| {
                                parent.child(
                                    div().look(
                                        Look::new()
                                            .absolute()
                                            .bottom_1()
                                            .size_1()
                                            .rounded_full()
                                            .using(|look, vars| look.bg(vars.current()))
                                            .opacity(0.5),
                                    ),
                                )
                            })
                    })),
            )
    }
}

struct Calendars {
    key: Key,
    store: Store,
}

component!(Calendars);

impl Calendars {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Calendars {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let agenda = store.read();
        div()
            .look(Look::new().flex().flex_col().gap_1())
            .role(Role::Region)
            .aria_label("Calendars")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Calendars"),
            )
            .children(CALENDARS.iter().enumerate().map(|(index, calendar)| {
                html::label()
                    .key(calendar.name)
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .cursor_pointer()
                            .items_center()
                            .gap_2p5()
                            .rounded(theme().radius_md)
                            .px_1p5()
                            .text_size(px(13.0))
                            .transition(Moves::COLORS, 150, Curve::Default)
                            .hover(|look| look.bg(theme().foreground.opacity(0.04))),
                    )
                    .child(
                        Checkbox::new()
                            .checked(agenda.shown[index])
                            .aria_label(format!("Show {}", calendar.name))
                            .on_checked_change({
                                let index = index.clone();
                                let store = store.clone();
                                move |_: bool| act(store, |agenda| agenda.toggle_calendar(index))
                            }),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().size_2().flex_shrink_0().rounded_full(),
                                calendar_dot_of(index),
                            ]))
                            .data("aria-hidden", true),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(calendar.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(agenda.count_in(index).to_string()),
                    )
            }))
    }
}

struct UpNext {
    key: Key,
    store: Store,
}

component!(UpNext);

impl UpNext {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for UpNext {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let today = store.read().events_on(TODAY);
        let left: Vec<_> = today.into_iter().filter(|event| event.end > NOW).collect();
        let count = count_of(left.len(), "event", None);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_1()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(format!("Left today, {count}")),
            )
            .map(|parent| {
                if let Some(event) = left.first() {
                    return parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(event.title.clone()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(time_span_of(event)),
                        );
                }
                parent.child(
                    div()
                        .look(Look::new().text_size(px(13.0)))
                        .child("Nothing more. The rest of the day is yours."),
                )
            })
    }
}

pub struct Sidebar {
    key: Key,
    store: Store,
}

component!(Sidebar);

#[allow(dead_code)]
impl Sidebar {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .gap_5()
                    .overflow_y_scroll(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .px_1p5(),
                    )
                    .child(
                        CalendarCheckIcon::new().look(
                            Look::new()
                                .text_color(theme().primary_ink)
                                .size(rems(1.125)),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Daybook"),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full().flex_shrink_0())
                    .on_click({
                        let store = store.clone();
                        move |_| start_event(store)
                    })
                    .child(PlusIcon::new())
                    .child("New event"),
            )
            .child(MiniMonth::new(store))
            .child(Calendars::new(store))
            .child(UpNext::new(store))
    }
}
