use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::time_picker::{HourCycle, TimePicker, time_text_of};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-xl flex-col gap-5 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const HOUR_CELL: &str = "h-5 min-w-0 flex-1 rounded-xs transition-colors duration-150";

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

fn hour_tone_of(comfort: Comfort) -> &'static str {
    match comfort {
        Comfort::Working => "bg-success/45",
        Comfort::Early => "bg-warning/30",
        Comfort::Asleep => "bg-foreground/[0.07]",
    }
}

fn picked_tone_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "outline-foreground outline-2 outline-offset-1";
    }
    ""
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

#[component]
pub fn TimePicker04() -> Element {
    let mut time = use_signal(|| Some(FIRST_TIME));
    let mut cycle_name = use_signal(|| "24".to_string());
    let cycle = cycle_of(&cycle_name.read());
    let current = time().unwrap_or(FIRST_TIME);
    let picked_hour = current / 60;
    rsx! {
        section { aria_label: "Meeting across time zones", class: CARD,
            div { class: "flex flex-wrap items-end justify-between gap-3",
                TimePicker {
                    class: "w-44",
                    label: "Meeting time in Brussels",
                    value: time(),
                    hour_cycle: cycle,
                    minute_step: 15,
                    on_value_change: move |next: Option<u16>| time.set(next),
                }
                Segments {
                    label: "Clock",
                    value: cycle_name(),
                    segments: cycles(),
                    on_value_change: move |next: String| cycle_name.set(next),
                }
            }
            ul { class: "flex flex-col gap-4",
                for person in PEOPLE {
                    li { key: "{person.name}", class: "flex flex-col gap-2",
                        div { class: "flex items-center gap-2.5",
                            Avatar { seed: person.name, class: "size-7 shrink-0" }
                            div { class: "min-w-0 flex-1",
                                p { class: "truncate text-[13px] font-medium", "{person.name}" }
                                p { class: "text-muted-foreground truncate text-xs", "{person.city}, {day_note_of(current, person)}" }
                            }
                            Badge { variant: comfort_tone_of(comfort_of(local_of(current, person))),
                                "{comfort_label_of(comfort_of(local_of(current, person)))}"
                            }
                            span { class: "w-16 text-right text-[13px] font-medium tabular-nums",
                                "{time_text_of(local_of(current, person) as u16, cycle)}"
                            }
                        }
                        div { "aria-hidden": "true", class: "flex gap-0.5",
                            for hour in 0..24_u16 {
                                span {
                                    key: "{hour}",
                                    class: cn(&[
                                        HOUR_CELL,
                                        hour_tone_of(comfort_of(local_of(hour * 60, person))),
                                        picked_tone_of(hour == picked_hour),
                                    ]),
                                }
                            }
                        }
                    }
                }
            }
            p { "aria-live": "polite", class: "text-muted-foreground text-xs", "{summary_of(current)}" }
        }
    }
}
