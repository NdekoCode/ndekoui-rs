use leptos::prelude::*;
use ndekoui_leptos::icons::{
    BookOpenIcon, CloudIcon, CoffeeIcon, LeafIcon, MonitorIcon, MoonIcon, MotionIcon, RouteIcon,
    SmileIcon, SunIcon,
};

use super::model::{HabitKind, Mood};

#[component]
pub fn HabitGlyph(kind: HabitKind) -> impl IntoView {
    match kind {
        HabitKind::Water => view! { <CoffeeIcon /> }.into_any(),
        HabitKind::Walk => view! { <RouteIcon /> }.into_any(),
        HabitKind::Read => view! { <BookOpenIcon /> }.into_any(),
        HabitKind::Stretch => view! { <MotionIcon /> }.into_any(),
        HabitKind::Screens => view! { <MonitorIcon /> }.into_any(),
    }
}

#[component]
pub fn MoodGlyph(mood: Mood) -> impl IntoView {
    match mood {
        Mood::Bright => view! { <SunIcon /> }.into_any(),
        Mood::Good => view! { <SmileIcon /> }.into_any(),
        Mood::Calm => view! { <LeafIcon /> }.into_any(),
        Mood::Low => view! { <CloudIcon /> }.into_any(),
        Mood::Tired => view! { <MoonIcon /> }.into_any(),
    }
}
