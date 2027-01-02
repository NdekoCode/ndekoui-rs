use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::time_picker::{HourCycle, TimePicker, time_text_of};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(32.0))
        .flex_col()
        .gap_5()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .relative()
        .h(rems(3.5))
        .overflow_hidden()
        .rounded(theme().radius_lg)
}

fn block_look() -> Look {
    Look::new()
        .absolute()
        .top_1()
        .bottom_1()
        .flex()
        .items_center()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::SIZE | Moves::COLORS, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .max_sm(|look| look.justify_center())
        .sm(|look| look.px_2())
}

const HOUR: u16 = 60;

const DAY_START: u16 = 8 * HOUR;

const DAY_END: u16 = 20 * HOUR;

const MARKS: [u16; 5] = [8, 11, 14, 17, 20];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Booking {
    name: &'static str,
    from: u16,
    to: u16,
}

const BOOKINGS: [Booking; 3] = [
    Booking {
        name: "Choir",
        from: 9 * HOUR,
        to: 11 * HOUR,
    },
    Booking {
        name: "Pottery",
        from: 13 * HOUR,
        to: 15 * HOUR,
    },
    Booking {
        name: "Board",
        from: 18 * HOUR,
        to: 20 * HOUR,
    },
];

fn lengths() -> Vec<Segment> {
    vec![
        Segment::new("30", "30 min"),
        Segment::new("60", "1 hour"),
        Segment::new("90", "1 h 30"),
        Segment::new("120", "2 hours"),
    ]
}

fn clash_of(from: u16, to: u16) -> Option<Booking> {
    let mut bookings = BOOKINGS.into_iter();
    bookings.find(|booking| from < booking.to && to > booking.from)
}

fn problem_of(from: u16, to: u16) -> Option<String> {
    if to > DAY_END {
        return Some("The hall closes at 20:00.".to_string());
    }
    let booking = clash_of(from, to)?;
    let until = time_text_of(booking.to, HourCycle::TwentyFour);
    Some(format!("{} has the hall until {until}.", booking.name))
}

fn next_free_of(length: u16) -> Option<u16> {
    let mut starts = (DAY_START..DAY_END).step_by(15);
    starts.find(|start| problem_of(*start, start + length).is_none())
}

fn block_style_of(from: u16, to: u16) -> Look {
    let whole = f64::from(DAY_END - DAY_START);
    let left = f64::from(from.saturating_sub(DAY_START)) / whole * 100.0;
    let width = f64::from(to - from) / whole * 100.0;
    Look::new()
        .left(relative(left as f32 / 100.0))
        .w(relative(width as f32 / 100.0))
}

fn tone_of(has_problem: bool) -> Look {
    if has_problem {
        return Look::new()
            .bg(mix(theme().destructive, theme().card, 0.14))
            .text_color(theme().destructive_ink);
    }
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
}

fn span_text_of(from: u16, to: u16) -> String {
    let start = time_text_of(from, HourCycle::TwentyFour);
    let end = time_text_of(to, HourCycle::TwentyFour);
    format!("{start} to {end}")
}

fn title_of(is_booked: bool) -> &'static str {
    if is_booked {
        return "The hall is yours";
    }
    "Book the village hall"
}

pub struct TimePicker02 {
    key: Key,
}

component!(TimePicker02);
ndekoui_gpui::default_new!(TimePicker02);

#[allow(dead_code)]
impl TimePicker02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TimePicker02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let start = use_signal(window, cx, || Some(14 * HOUR));
        let length = use_signal(window, cx, || "60".to_string());
        let is_booked = use_signal(window, cx, || false);
        let minutes: u16 = length.read().parse().unwrap_or(HOUR);
        let from = start().unwrap_or(DAY_START);
        let to = from + minutes;
        let problem = problem_of(from, to);
        let has_problem = problem.is_some();
        let problem_text = problem.unwrap_or_default();
        let is_blocked = has_problem || start().is_none();
        let free = next_free_of(minutes);
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Hall booking")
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
                            .child(title_of(is_booked())),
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
                            .child(format!("Thursday 14 May, {}", span_text_of(from, to))),
                    ),
            )
            .child(
                div()
                    .child(
                        div()
                            .look(track_look())
                            .data("aria-hidden", true)
                            .children(BOOKINGS.into_iter().map(|booking| {
                                div()
                                    .id(booking.name)
                                    .look(cn([
                                        cn([
                                            block_look(),
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.09))
                                                .text_color(theme().foreground.opacity(0.75)),
                                        ]),
                                        block_style_of(booking.from, booking.to),
                                    ]))
                                    .child(div().look(Look::new().truncate()).child(booking.name))
                            }))
                            .child(
                                div()
                                    .look(cn([
                                        cn([block_look(), tone_of(has_problem)]),
                                        block_style_of(from, to),
                                    ]))
                                    .child(div().look(Look::new().truncate()).child("You")),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_1()
                                    .flex()
                                    .justify_between()
                                    .text_size(px(11.0))
                                    .tabular(),
                            )
                            .data("aria-hidden", true)
                            .children(MARKS.into_iter().map(|mark| {
                                div().id(mark.to_string()).child(format!("{mark}:00"))
                            })),
                    ),
            )
            .map(|parent| {
                if is_booked() {
                    return parent.child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| is_booked.set(false))
                            .child("Change the time"),
                    );
                }
                parent
                    .child(
                        div()
                            .look(
                                Look::new().grid().gap_4().sm(|look| {
                                    look.grid_columns(&[Track::Rem(9.0), Track::Fr(1.0)])
                                }),
                            )
                            .child(
                                TimePicker::new()
                                    .label("Starts at")
                                    .when_some(start(), |parent, value| parent.value(value))
                                    .hour_cycle(HourCycle::TwentyFour)
                                    .minute_step(15)
                                    .min(DAY_START)
                                    .max(DAY_END - 30)
                                    .on_value_change({
                                        let start = start.clone();
                                        move |next: Option<u16>| start.set(next)
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("For how long"),
                                    )
                                    .child(
                                        Segments::new()
                                            .label("For how long")
                                            .value(length())
                                            .segments(lengths())
                                            .on_value_change(move |next: String| length.set(next)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().destructive_ink)
                                            .min_w_40()
                                            .flex_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(problem_text),
                            )
                            .when(has_problem, |parent| {
                                parent.child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .disabled(free.is_none())
                                        .on_click(move |_| start.set(free))
                                        .child("Take the next free time"),
                                )
                            })
                            .child(
                                Button::new()
                                    .disabled(is_blocked)
                                    .on_click(move |_| is_booked.set(true))
                                    .child("Book the hall"),
                            ),
                    )
            })
    }
}
