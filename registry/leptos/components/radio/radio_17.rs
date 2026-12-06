use leptos::prelude::*;
use ndekoui_leptos::use_id;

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
fn round_eyes() -> impl IntoView {
    view! {
        <circle cx="9" cy="10" r="1" fill="currentColor" stroke="none" />
        <circle cx="15" cy="10" r="1" fill="currentColor" stroke="none" />
    }
}

/// The eyes and the mouth of the face for `mood`.
fn face_features(mood: Mood) -> AnyView {
    match mood {
        Mood::Angry => view! {
            <path d="M7.75 7.75 10.25 9M16.25 7.75 13.75 9" />
            {round_eyes()}
            <path d="M8.75 16.5c1.75-1.6 4.75-1.6 6.5 0" />
        }
        .into_any(),
        Mood::Sad => view! {
            {round_eyes()}
            <path d="M8.75 16.25c1.75-1.75 4.75-1.75 6.5 0" />
        }
        .into_any(),
        Mood::Neutral => view! {
            {round_eyes()}
            <path d="M9 15.25h6" />
        }
        .into_any(),
        Mood::Happy => view! {
            {round_eyes()}
            <path d="M8.5 14.25c1.75 2 5.25 2 7 0" />
        }
        .into_any(),
        Mood::Laughing => view! {
            <path d="M7.75 10.25c.6-.8 1.9-.8 2.5 0M13.75 10.25c.6-.8 1.9-.8 2.5 0" />
            <path d="M8 13.5h8a4 4 0 0 1-8 0Z" />
        }
        .into_any(),
    }
}

fn mood_of(mood: &'static MoodItem) -> impl IntoView + use<> {
    let value = mood_text(mood.value);
    let mood_2 = mood.value;
    view! {
        <label class=MOOD_OPTION>
            <RadioGroupItem value=value class="sr-only" />
            <MoodFace mood=mood_2 />
            <span class="sr-only">{mood.label}</span>
        </label>
    }
}

#[component]
fn MoodFace(mood: Mood) -> impl IntoView {
    view! {
        <svg
            width=20
            height=20
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            <circle cx="12" cy="12" r="9.25" />
            {face_features(mood)}
        </svg>
    }
}

/// Five round faces, from angry to laughing.
#[component]
pub fn Radio17() -> impl IntoView {
    let caption_id = use_id();
    let moods = move || {
        let moods = MOODS.iter().map(mood_of);
        moods.collect_view()
    };
    view! {
        <div class="flex flex-col gap-3">
            <span
                id=caption_id.clone()
                class="text-foreground text-[13px] leading-none font-medium"
            >
                "How did it go?"
            </span>
            <RadioGroup
                default_value="neutral"
                attr:aria-labelledby=caption_id.clone()
                class="flex gap-1.5"
            >
                {moods}
            </RadioGroup>
        </div>
    }
}
