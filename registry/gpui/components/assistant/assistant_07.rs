use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CalendarCheckIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::panel::{PanelCard, enter_look, hint_look, pick_look, well_look};

const FIRST: usize = 540;

const LAST: usize = 1_020;

const NOW: usize = 585;

const STEP: usize = 30;

const PIXELS_PER_HOUR: usize = 44;

const MOST_SLOTS: usize = 4;

#[derive(Clone)]
struct Event {
    title: &'static str,
    from: usize,
    to: usize,
}

static EVENTS: [Event; 4] = [
    Event {
        title: "Team review",
        from: 540,
        to: 600,
    },
    Event {
        title: "Call with Halden Prints",
        from: 660,
        to: 705,
    },
    Event {
        title: "Lunch",
        from: 750,
        to: 810,
    },
    Event {
        title: "Workshop visit",
        from: 900,
        to: 990,
    },
];

const LENGTHS: [(&str, &str); 3] = [("30", "30 min"), ("45", "45 min"), ("60", "1 hour")];

const MOMENTS: [(&str, &str); 3] = [
    ("any", "Any time"),
    ("morning", "Morning"),
    ("afternoon", "Afternoon"),
];

fn is_free(from: usize, to: usize) -> bool {
    let mut events = EVENTS.iter();
    events.all(|event| to <= event.from || from >= event.to)
}

fn is_in_moment(from: usize, moment: &str) -> bool {
    match moment {
        "morning" => from < 720,
        "afternoon" => from >= 720,
        _ => true,
    }
}

fn slots_of(length: usize, moment: &str) -> Vec<usize> {
    let mut slots: Vec<usize> = Vec::new();
    let mut from = FIRST;
    while from + length <= LAST {
        let is_ahead = from >= NOW;
        let is_open = is_free(from, from + length);
        let is_fresh = slots.last().is_none_or(|last| from >= last + length + STEP);
        if is_ahead && is_open && is_fresh && is_in_moment(from, moment) {
            slots.push(from);
        }
        from += STEP;
    }
    slots.truncate(MOST_SLOTS);
    slots
}

fn clock_of(minute: usize) -> String {
    let hours = minute / 60;
    let minutes = minute % 60;
    format!("{hours:02}:{minutes:02}")
}

fn range_of(from: usize, length: usize) -> String {
    let start = clock_of(from);
    let end = clock_of(from + length);
    format!("{start} to {end}")
}

fn reason_of(from: usize, length: usize) -> &'static str {
    let to = from + length;
    let has_rest_before = is_free(from.saturating_sub(STEP), to);
    let has_rest_after = is_free(from, to + STEP);
    match (has_rest_before, has_rest_after) {
        (true, true) => "Half an hour free on both sides",
        (true, false) => "Free before, a meeting soon after",
        (false, true) => "Right after a meeting, free later",
        (false, false) => "Fits between two meetings",
    }
}

fn length_of(value: &str) -> usize {
    value.parse().unwrap_or(STEP)
}

fn segments_of(options: [(&'static str, &'static str); 3]) -> Vec<Segment> {
    let segments = options.into_iter();
    segments
        .map(|(value, label)| Segment::new(value, label))
        .collect()
}

fn pixels_of(minutes: usize) -> usize {
    minutes * PIXELS_PER_HOUR / 60
}

fn place_of(from: usize, to: usize) -> Look {
    let top = pixels_of(from - FIRST);
    let height = pixels_of(to - from) - 2;
    Look::new().top(px(top as f32)).h(px(height as f32))
}

fn hour_place_of(hour: usize) -> Look {
    let top = pixels_of(hour * 60 - FIRST);
    Look::new().top(px(top as f32))
}

fn event_look_of(event: &Event) -> Look {
    if event.to <= NOW {
        return Look::new()
            .bg(theme().foreground.opacity(0.05))
            .text_color(theme().muted_foreground)
            .absolute()
            .left_0()
            .right_0()
            .overflow_hidden()
            .rounded(theme().radius_md)
            .px_2()
            .py_0p5()
            .text_xs()
            .line_height(rems(1.0));
    }
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .absolute()
        .left_0()
        .right_0()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .px_2()
        .py_0p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn slot_look_of(is_picked: bool) -> Look {
    let base = Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_0p5()
        .px_3()
        .py_2p5();
    if is_picked {
        return cn([
            pick_look(),
            base,
            Look::new().bg(theme().primary.opacity(0.1)),
        ]);
    }
    cn([
        pick_look(),
        base,
        Look::new()
            .bg(theme().foreground.opacity(0.03))
            .hover(|look| look.bg(theme().foreground.opacity(0.06))),
    ])
}

fn preview_look_of(is_booked: bool) -> Look {
    let base = Look::new()
        .absolute()
        .left_0()
        .right_0()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .px_2()
        .py_0p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::SIZE | Moves::COLORS, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition());
    if is_booked {
        return cn([
            enter_look(),
            base,
            Look::new()
                .bg(theme().primary)
                .text_color(theme().primary_foreground),
        ]);
    }
    cn([
        enter_look(),
        base,
        Look::new()
            .bg(theme().primary.opacity(0.15))
            .text_color(theme().foreground),
    ])
}

pub struct Assistant07 {
    key: Key,
}

component!(Assistant07);
ndekoui_gpui::default_new!(Assistant07);

#[allow(dead_code)]
impl Assistant07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let length = use_signal(window, cx, || "45".to_string());
        let moment = use_signal(window, cx, || "any".to_string());
        let picked = use_signal(window, cx, || None::<usize>);
        let is_booked = use_signal(window, cx, || false);
        let minutes = length_of(&length.read());
        let slots = slots_of(minutes, &moment.read());
        let chosen = picked();
        let booked = is_booked();

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("A moment with Jonas")
            .hint("Thursday. The times come from the gaps in both calendars.")
            .note("Fictional calendar.")
            .child(
                div()
                    .look(Look::new().grid().gap_5().sm(|look| look.grid_cols(2)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .map(|parent| {
                                if booked {
                                    return parent
                                        .child(
                                            div()
                                                .look(
                                                    cn([
                                                        well_look(),
                                                        enter_look(),
                                                        Look::new()
                                                            .flex()
                                                            .flex_col()
                                                            .items_start()
                                                            .gap_3()
                                                            .p_4()
                                                            .text_size(px(13.0)),
                                                    ]),
                                                )
                                                .role(Role::Status)
                                                .child(
                                                    CalendarCheckIcon::new()
                                                        .look(
                                                            Look::new().text_color(theme().success_foreground).size_5(),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .child(
                                                            format!(
                                                                "Booked, {}. Jonas gets the invitation.", range_of(chosen
                                                                .unwrap_or(FIRST), minutes)
                                                            ),
                                                        ),
                                                )
                                                .child(
                                                    Button::new()
                                                        .variant(ButtonVariant::Outline)
                                                        .on_click(move |_| is_booked.set(false))
                                                        .child(UndoIcon::new())
                                                        .child("Take it back"),
                                                ),
                                        );
                                }
                                parent
                                    .child(
                                        Segments::new()
                                            .value(length())
                                            .segments(segments_of(LENGTHS))
                                            .label("Length of the meeting")
                                            .on_value_change({
                                                let picked = picked.clone();
                                                move |next: String| {
                                                    length.set(next);
                                                    picked.set(None);
                                                }
                                            }),
                                    )
                                    .child(
                                        Segments::new()
                                            .value(moment())
                                            .segments(segments_of(MOMENTS))
                                            .label("Part of the day")
                                            .on_value_change({
                                                let picked = picked.clone();
                                                move |next: String| {
                                                    moment.set(next);
                                                    picked.set(None);
                                                }
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1p5())
                                            .when(
                                                slots.is_empty(),
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(theme().muted_foreground)
                                                                        .py_6()
                                                                        .text_center()
                                                                        .text_size(px(13.0)),
                                                                )
                                                                .child("No gap is long enough. Try a shorter meeting."),
                                                        )
                                                },
                                            )
                                            .children(
                                                slots
                                                    .iter()
                                                    .copied()
                                                    .map(|from| {
                                                        html::button()
                                                            .key(format!("{from}-{minutes}"))
                                                            .look(slot_look_of(chosen == Some(from)))
                                                            .aria_pressed(chosen == Some(from))
                                                            .on_click({
                                                                let from = from.clone();
                                                                let picked = picked.clone();
                                                                move |_| picked.set(Some(from))
                                                            })
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_size(px(13.0))
                                                                            .font_weight(FontWeight::MEDIUM)
                                                                            .tabular(),
                                                                    )
                                                                    .child(range_of(from, minutes)),
                                                            )
                                                            .child(
                                                                div().look(hint_look()).child(reason_of(from, minutes)),
                                                            )
                                                    }),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .disabled(chosen.is_none())
                                            .on_click(move |_| is_booked.set(true))
                                            .child("Book this time"),
                                    )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                cn([
                                    Look::new().relative().ml_11().mt_2().mb_2(),
                                    Look::new().h(px(pixels_of(LAST - FIRST) as f32)),
                                ]),
                            )
                            .children(
                                (9..=17)
                                    .map(|hour| {
                                        div()
                                            .id(hour)
                                            .look(
                                                cn([
                                                    Look::new()
                                                        .bg(theme().foreground.opacity(0.07))
                                                        .absolute()
                                                        .left_0()
                                                        .right_0()
                                                        .h_px(),
                                                    hour_place_of(hour),
                                                ]),
                                            )
                                            .data("aria-hidden", true)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .absolute()
                                                            .left_neg_11()
                                                            .translate_y(relative(-0.5))
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child(clock_of(hour * 60)),
                                            )
                                    }),
                            )
                            .children(
                                EVENTS
                                    .iter()
                                    .map(|event| {
                                        div()
                                            .id(event.title)
                                            .look(
                                                cn([event_look_of(event), place_of(event.from, event.to)]),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().block().truncate())
                                                    .child(event.title),
                                            )
                                    }),
                            )
                            .when_some(
                                chosen,
                                |parent, from| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    cn([
                                                        preview_look_of(booked),
                                                        place_of(from, from + minutes),
                                                    ]),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().block().truncate())
                                                        .child("With Jonas"),
                                                ),
                                        )
                                },
                            )
                            .child(
                                div()
                                    .look(
                                        cn([
                                            Look::new()
                                                .bg(theme().destructive)
                                                .pointer_events_none()
                                                .absolute()
                                                .left_0()
                                                .right_0()
                                                .h_px(),
                                            Look::new().top(px(pixels_of(NOW - FIRST) as f32)),
                                        ]),
                                    )
                                    .data("aria-hidden", true)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().destructive)
                                                    .absolute()
                                                    .left_neg_1()
                                                    .size_2()
                                                    .translate_y(px(-3.5))
                                                    .rounded_full(),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
