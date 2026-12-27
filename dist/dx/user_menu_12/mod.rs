use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronsUpDownIcon;
use ndekoui_dioxus::position::Align;

use crate::components::auth_card::{clock_of, use_countdown};
use crate::components::button::{Button, ButtonVariant};
use crate::components::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::components::segments::{Segment, Segments};
use crate::components::switch::Switch;
use crate::components::user_menu_12::parts::face::{FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Presence {
    Online,
    Away,
    Hidden,
}

impl Presence {
    fn parse(value: &str) -> Self {
        match value {
            "away" => Self::Away,
            "hidden" => Self::Hidden,
            _ => Self::Online,
        }
    }

    fn value(self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Away => "away",
            Self::Hidden => "hidden",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Away => "Away",
            Self::Hidden => "Shown as offline",
        }
    }

    fn dot(self) -> &'static str {
        match self {
            Self::Online => "bg-success",
            Self::Away => "bg-warning",
            Self::Hidden => "bg-muted-foreground/60",
        }
    }
}

fn presence_segments() -> Vec<Segment> {
    vec![
        Segment::new("online", "Online"),
        Segment::new("away", "Away"),
        Segment::new("hidden", "Hidden"),
    ]
}

fn length_segments() -> Vec<Segment> {
    vec![
        Segment::new("25", "25 min"),
        Segment::new("50", "50 min"),
        Segment::new("90", "90 min"),
    ]
}

fn seconds_of(length: &str) -> u32 {
    let minutes: u32 = length.parse().unwrap_or(25);
    minutes * 60
}

fn hint_of(presence: Presence, seconds_left: u32) -> String {
    if seconds_left > 0 {
        let clock = clock_of(seconds_left);
        return format!("Focusing, {clock} left");
    }
    presence.label().to_string()
}

fn dot_of(presence: Presence, is_focusing: bool) -> &'static str {
    if is_focusing {
        return "bg-info";
    }
    presence.dot()
}

const FACE_DOT: &str = "ring-card absolute -right-0.5 -bottom-0.5 size-2.5 rounded-full ring-2 transition-colors duration-150";

const SECTION: &str = "flex flex-col gap-2";

const HEADING: &str = "text-muted-foreground text-xs font-medium";

#[component]
pub fn UserMenu12() -> Element {
    let mut presence = use_signal(|| Presence::Online);
    let mut length = use_signal(|| "25".to_string());
    let mut is_muted = use_signal(|| true);
    let mut seconds_left = use_countdown();
    let is_focusing = seconds_left() > 0;
    let hint = hint_of(presence(), seconds_left());
    let face_dot = cn(&[FACE_DOT, dot_of(presence(), is_focusing)]);
    rsx! {
        FaceStage {
            Popover {
                PopoverTrigger { class: FACE_TRIGGER,
                    Face { name: "Tove Amsel", hint,
                        span { class: face_dot }
                    }
                    ChevronsUpDownIcon { class: FACE_CHEVRON }
                }
                PopoverContent { align: Align::Start, class: "flex w-72 flex-col gap-4 p-3",
                    div { class: SECTION,
                        p { class: HEADING, "Presence" }
                        Segments {
                            label: "Presence",
                            value: presence().value(),
                            segments: presence_segments(),
                            class: "w-full",
                            item_class: "flex-1",
                            on_value_change: move |value: String| presence.set(Presence::parse(&value)),
                        }
                    }
                    div { class: SECTION,
                        p { class: HEADING, "Focus" }
                        if is_focusing {
                            div { class: "bg-info/10 flex items-center justify-between gap-3 rounded-lg p-3",
                                span { class: "text-info-foreground text-lg font-semibold tabular-nums", "{clock_of(seconds_left())}" }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    onclick: move |_| seconds_left.set(0),
                                    "End focus"
                                }
                            }
                        } else {
                            Segments {
                                label: "Length of the focus",
                                value: length(),
                                segments: length_segments(),
                                class: "w-full",
                                item_class: "flex-1",
                                on_value_change: move |value: String| length.set(value),
                            }
                            Button {
                                class: "w-full",
                                onclick: move |_| seconds_left.set(seconds_of(&length())),
                                "Start focus"
                            }
                        }
                    }
                    label { class: "flex items-center justify-between gap-3 text-[13px]",
                        "Hold notifications while I focus"
                        Switch { checked: is_muted(), on_checked_change: move |next: bool| is_muted.set(next) }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
