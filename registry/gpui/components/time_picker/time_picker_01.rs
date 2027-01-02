use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::switch::Switch;
use crate::components::ui::time_picker::{HourCycle, TimePicker};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(36.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn row_look() -> Look {
    Look::new()
        .grid()
        .min_h(rems(3.5))
        .grid_columns(&[Track::Fr(1.0), Track::Auto])
        .items_center()
        .gap_x_3()
        .gap_y_2()
        .sm(|look| look.grid_columns(&[Track::Rem(7.0), Track::Rem(2.5), Track::Fr(1.0)]))
}

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

const HOUR: u16 = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Opening {
    is_open: bool,
    from: Option<u16>,
    to: Option<u16>,
}

const WEEKDAY: Opening = Opening {
    is_open: true,
    from: Some(9 * HOUR),
    to: Some(18 * HOUR),
};

const CLOSED: Opening = Opening {
    is_open: false,
    from: Some(10 * HOUR),
    to: Some(16 * HOUR),
};

fn first_week() -> Vec<Opening> {
    vec![CLOSED, WEEKDAY, WEEKDAY, WEEKDAY, WEEKDAY, WEEKDAY, CLOSED]
}

fn error_of(opening: Opening) -> Option<&'static str> {
    let from = opening.from?;
    let to = opening.to?;
    let is_backwards = to <= from;
    is_backwards.then_some("Closes before it opens")
}

fn minutes_of(opening: Opening) -> u16 {
    let is_wrong = error_of(opening).is_some();
    if !opening.is_open || is_wrong {
        return 0;
    }
    let from = opening.from.unwrap_or_default();
    let to = opening.to.unwrap_or(from);
    to.saturating_sub(from)
}

fn total_text_of(week: &[Opening]) -> String {
    let minutes: u16 = week.iter().map(|opening| minutes_of(*opening)).sum();
    let hours = minutes / HOUR;
    let rest = minutes % HOUR;
    if rest == 0 {
        return format!("Open {hours} hours a week");
    }
    format!("Open {hours} h {rest} a week")
}

fn has_problem(week: &[Opening]) -> bool {
    let mut open = week.iter().filter(|opening| opening.is_open);
    open.any(|opening| error_of(*opening).is_some())
}

fn copy_first_open(week: &mut [Opening]) {
    let Some(model) = week.iter().find(|opening| opening.is_open).copied() else {
        return;
    };
    for opening in week.iter_mut().filter(|opening| opening.is_open) {
        *opening = model;
    }
}

pub struct TimePicker01 {
    key: Key,
}

component!(TimePicker01);
ndekoui_gpui::default_new!(TimePicker01);

#[allow(dead_code)]
impl TimePicker01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TimePicker01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let week = use_signal(window, cx, first_week);
        let saved = use_signal(window, cx, first_week);
        let total = total_text_of(&week.read());
        let is_changed = *week.read() != *saved.read();
        let is_blocked = !is_changed || has_problem(&week.read());
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Opening hours")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Opening hours"),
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
                                    .child(total),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let week = week.clone();
                                move |_| copy_first_open(&mut week.write())
                            })
                            .child("Same hours every open day"),
                    ),
            )
            .child(
                div().look(Look::new().flex().flex_col()).children(
                    week.cloned()
                        .into_iter()
                        .enumerate()
                        .map(|(index, opening)| {
                            div()
                                .id(DAYS[index])
                                .look(row_look())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(DAYS[index]),
                                )
                                .child(
                                    Switch::new()
                                        .aria_label(format!("Open on {}", DAYS[index]))
                                        .checked(opening.is_open)
                                        .on_checked_change({
                                            let index = index.clone();
                                            let week = week.clone();
                                            move |next: bool| week.write()[index].is_open = next
                                        }),
                                )
                                .map(|parent| {
                                    if opening.is_open {
                                        return parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .col_span(2)
                                                        .grid()
                                                        .grid_cols(2)
                                                        .gap_2()
                                                        .pb_2()
                                                        .transition(
                                                            Moves::OPACITY,
                                                            200,
                                                            Curve::Default,
                                                        )
                                                        .sm(|look| look.col_span(1))
                                                        .starting(|look| look.opacity(0.0)),
                                                )
                                                .child(
                                                    TimePicker::new()
                                                        .label("Opens")
                                                        .when_some(opening.from, |parent, value| {
                                                            parent.value(value)
                                                        })
                                                        .hour_cycle(HourCycle::TwentyFour)
                                                        .minute_step(15)
                                                        .on_value_change({
                                                            let index = index.clone();
                                                            let week = week.clone();
                                                            move |next: Option<u16>| {
                                                                week.write()[index].from = next
                                                            }
                                                        }),
                                                )
                                                .child(
                                                    TimePicker::new()
                                                        .label("Closes")
                                                        .when_some(opening.to, |parent, value| {
                                                            parent.value(value)
                                                        })
                                                        .hour_cycle(HourCycle::TwentyFour)
                                                        .minute_step(15)
                                                        .when_some(
                                                            error_of(opening).map(str::to_string),
                                                            |parent, error| parent.error(error),
                                                        )
                                                        .on_value_change({
                                                            let week = week.clone();
                                                            move |next: Option<u16>| {
                                                                week.write()[index].to = next
                                                            }
                                                        }),
                                                ),
                                        );
                                    }
                                    parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .col_span(2)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .max_sm(|look| look.pb_4())
                                                    .sm(|look| look.col_span(1)),
                                            )
                                            .child("Closed"),
                                    )
                                })
                        }),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().justify_end().gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .disabled(!is_changed)
                            .on_click({
                                let saved = saved.clone();
                                let week = week.clone();
                                move |_| week.set(saved.cloned())
                            })
                            .child("Discard"),
                    )
                    .child(
                        Button::new()
                            .disabled(is_blocked)
                            .on_click(move |_| saved.set(week.cloned()))
                            .child("Save the hours"),
                    ),
            )
    }
}
