use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::time_picker::{HourCycle, TimePicker, time_text_of};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(36.0))
        .flex_col()
        .gap_5()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn hour_cell_look() -> Look {
    Look::new()
        .h_5()
        .min_w_0()
        .flex_1()
        .rounded_xs()
        .transition(Moves::COLORS, 150, Curve::Default)
}

const DAY: i32 = 24 * 60;

const FIRST_TIME: u16 = 15 * 60;

const WORK: std::ops::Range<i32> = 9 * 60..18 * 60;

const AWAKE: std::ops::Range<i32> = 7 * 60..22 * 60;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Person {
    name: &'static str,
    city: &'static str,
    offset: i32,
}

const PEOPLE: [Person; 4] = [
    Person {
        name: "Anouk Verel",
        city: "Brussels",
        offset: 0,
    },
    Person {
        name: "Chidi Amara",
        city: "Lagos",
        offset: -60,
    },
    Person {
        name: "Mei Tanabe",
        city: "Osaka",
        offset: 420,
    },
    Person {
        name: "Rosa Quintal",
        city: "Sao Paulo",
        offset: -300,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Comfort {
    Working,
    Early,
    Asleep,
}

fn cycles() -> Vec<Segment> {
    vec![
        Segment::new("24", "24 hours"),
        Segment::new("12", "12 hours"),
    ]
}

fn cycle_of(value: &str) -> HourCycle {
    match value {
        "12" => HourCycle::Twelve,
        _ => HourCycle::TwentyFour,
    }
}

fn local_of(time: u16, person: Person) -> i32 {
    (i32::from(time) + person.offset).rem_euclid(DAY)
}

fn day_note_of(time: u16, person: Person) -> &'static str {
    let shifted = i32::from(time) + person.offset;
    if shifted < 0 {
        return "the day before";
    }
    if shifted >= DAY {
        return "the next day";
    }
    "same day"
}

fn comfort_of(local: i32) -> Comfort {
    if WORK.contains(&local) {
        return Comfort::Working;
    }
    if AWAKE.contains(&local) {
        return Comfort::Early;
    }
    Comfort::Asleep
}

fn comfort_label_of(comfort: Comfort) -> &'static str {
    match comfort {
        Comfort::Working => "At work",
        Comfort::Early => "Outside work",
        Comfort::Asleep => "Asleep",
    }
}

fn comfort_tone_of(comfort: Comfort) -> BadgeVariant {
    match comfort {
        Comfort::Working => BadgeVariant::Success,
        Comfort::Early => BadgeVariant::Warning,
        Comfort::Asleep => BadgeVariant::Destructive,
    }
}

fn hour_tone_of(comfort: Comfort) -> Look {
    match comfort {
        Comfort::Working => Look::new().bg(theme().success.opacity(0.45)),
        Comfort::Early => Look::new().bg(theme().warning.opacity(0.3)),
        Comfort::Asleep => Look::new().bg(theme().foreground.opacity(0.07)),
    }
}

fn picked_tone_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new()
            .outline(px(2.0), theme().foreground)
            .outline_offset(px(1.0));
    }
    Look::new()
}

fn summary_of(time: u16) -> String {
    let locals = PEOPLE.into_iter().map(|person| local_of(time, person));
    let asleep = locals.filter(|local| comfort_of(*local) == Comfort::Asleep);
    match asleep.count() {
        0 => "Everybody is awake at this time.".to_string(),
        1 => "1 person would be asleep.".to_string(),
        count => format!("{count} people would be asleep."),
    }
}

pub struct TimePicker04 {
    key: Key,
}

component!(TimePicker04);
ndekoui_gpui::default_new!(TimePicker04);

#[allow(dead_code)]
impl TimePicker04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TimePicker04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let time = use_signal(window, cx, || Some(FIRST_TIME));
        let cycle_name = use_signal(window, cx, || "24".to_string());
        let cycle = cycle_of(&cycle_name.read());
        let current = time().unwrap_or(FIRST_TIME);
        let picked_hour = current / 60;
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Meeting across time zones")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_end()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        TimePicker::new()
                            .look(Look::new().w(rems(11.0)))
                            .label("Meeting time in Brussels")
                            .when_some(time(), |parent, value| parent.value(value))
                            .hour_cycle(cycle)
                            .minute_step(15)
                            .on_value_change(move |next: Option<u16>| time.set(next)),
                    )
                    .child(
                        Segments::new()
                            .label("Clock")
                            .value(cycle_name())
                            .segments(cycles())
                            .on_value_change(move |next: String| cycle_name.set(next)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .role(Role::List)
                    .children(PEOPLE.into_iter().map(|person| {
                        div()
                            .id(person.name)
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2p5())
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_7().flex_shrink_0())
                                            .seed(person.name),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(person.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .truncate()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(format!(
                                                        "{}, {}",
                                                        person.city,
                                                        day_note_of(current, person)
                                                    )),
                                            ),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(comfort_tone_of(comfort_of(local_of(
                                                current, person,
                                            ))))
                                            .child(comfort_label_of(comfort_of(local_of(
                                                current, person,
                                            )))),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .w_16()
                                                    .text_right()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(time_text_of(
                                                local_of(current, person) as u16,
                                                cycle,
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().gap_0p5())
                                    .data("aria-hidden", true)
                                    .children((0..24_u16).map(|hour| {
                                        div().id(usize::from(hour)).look(cn([
                                            hour_cell_look(),
                                            hour_tone_of(comfort_of(local_of(hour * 60, person))),
                                            picked_tone_of(hour == picked_hour),
                                        ]))
                                    })),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(summary_of(current)),
            )
    }
}
