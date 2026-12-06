use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mood {
    Angry,
    Sad,
    Neutral,
    Happy,
    Laughing,
}

struct MoodItem {
    value: Mood,
    label: &'static str,
}

const MOODS: &[MoodItem] = &[
    MoodItem {
        value: Mood::Angry,
        label: "Angry",
    },
    MoodItem {
        value: Mood::Sad,
        label: "Sad",
    },
    MoodItem {
        value: Mood::Neutral,
        label: "Neutral",
    },
    MoodItem {
        value: Mood::Happy,
        label: "Happy",
    },
    MoodItem {
        value: Mood::Laughing,
        label: "Laughing",
    },
];

const MOOD_OPTION: &str = concat!(
    "relative flex size-9 cursor-pointer items-center justify-center rounded-full bg-card text-muted-foreground shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow,color] duration-150 ",
    "has-data-checked:text-primary-ink has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45 ",
    "has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

fn mood_text(mood: Mood) -> &'static str {
    match mood {
        Mood::Angry => "angry",
        Mood::Sad => "sad",
        Mood::Neutral => "neutral",
        Mood::Happy => "happy",
        Mood::Laughing => "laughing",
    }
}

/// The two round eyes most faces share.
fn round_eyes() -> Element {
    rsx! {
        circle {
            "cx": "9",
            "cy": "10",
            "r": "1",
            "fill": "currentColor",
            "stroke": "none",
        }
        circle {
            "cx": "15",
            "cy": "10",
            "r": "1",
            "fill": "currentColor",
            "stroke": "none",
        }
    }
}

/// The eyes and the mouth of the face for `mood`.
fn face_features(mood: Mood) -> Element {
    match mood {
        Mood::Angry => rsx! {
            path { "d": "M7.75 7.75 10.25 9M16.25 7.75 13.75 9" }
            {round_eyes()}
            path { "d": "M8.75 16.5c1.75-1.6 4.75-1.6 6.5 0" }
        },
        Mood::Sad => rsx! {
            {round_eyes()}
            path { "d": "M8.75 16.25c1.75-1.75 4.75-1.75 6.5 0" }
        },
        Mood::Neutral => rsx! {
            {round_eyes()}
            path { "d": "M9 15.25h6" }
        },
        Mood::Happy => rsx! {
            {round_eyes()}
            path { "d": "M8.5 14.25c1.75 2 5.25 2 7 0" }
        },
        Mood::Laughing => rsx! {
            path { "d": "M7.75 10.25c.6-.8 1.9-.8 2.5 0M13.75 10.25c.6-.8 1.9-.8 2.5 0" }
            path { "d": "M8 13.5h8a4 4 0 0 1-8 0Z" }
        },
    }
}

#[component]
fn MoodFace(mood: Mood) -> Element {
    rsx! {
        svg {
            width: "20",
            height: "20",
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            circle { "cx": "12", "cy": "12", "r": "9.25" }
            {face_features(mood)}
        }
    }
}

/// Five round faces, from angry to laughing.
#[component]
pub fn Radio17() -> Element {
    let caption_id = use_id();
    rsx! {
        div { class: "flex flex-col gap-3",
            span {
                id: "{caption_id}",
                class: "text-foreground text-[13px] leading-none font-medium",
                "How did it go?"
            }
            RadioGroup {
                default_value: "neutral",
                aria_labelledby: "{caption_id}",
                class: "flex gap-1.5",
                for mood in MOODS.iter() {
                    label { key: "{mood_text(mood.value)}", class: MOOD_OPTION,
                        RadioGroupItem { value: mood_text(mood.value), class: "sr-only" }
                        MoodFace { mood: mood.value }
                        span { class: "sr-only", "{mood.label}" }
                    }
                }
            }
        }
    }
}
