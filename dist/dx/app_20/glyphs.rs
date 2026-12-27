use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    BookOpenIcon, CloudIcon, CoffeeIcon, LeafIcon, MonitorIcon, MoonIcon, MotionIcon, RouteIcon,
    SmileIcon, SunIcon,
};

use super::model::{HabitKind, Mood};

#[component]
pub fn HabitGlyph(kind: HabitKind) -> Element {
    match kind {
        HabitKind::Water => rsx! {
            CoffeeIcon {}
        },
        HabitKind::Walk => rsx! {
            RouteIcon {}
        },
        HabitKind::Read => rsx! {
            BookOpenIcon {}
        },
        HabitKind::Stretch => rsx! {
            MotionIcon {}
        },
        HabitKind::Screens => rsx! {
            MonitorIcon {}
        },
    }
}

#[component]
pub fn MoodGlyph(mood: Mood) -> Element {
    match mood {
        Mood::Bright => rsx! {
            SunIcon {}
        },
        Mood::Good => rsx! {
            SmileIcon {}
        },
        Mood::Calm => rsx! {
            LeafIcon {}
        },
        Mood::Low => rsx! {
            CloudIcon {}
        },
        Mood::Tired => rsx! {
            MoonIcon {}
        },
    }
}
