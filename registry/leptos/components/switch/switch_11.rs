use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MoonIcon, SunIcon};

use crate::components::ui::switch::Switch;

const SIDE_ICON: &str = "flex cursor-pointer transition-colors duration-150";

fn side_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-foreground";
    }
    "text-muted-foreground"
}

/// A sun and a moon on each side of a dark mode switch.
#[component]
pub fn Switch11() -> impl IntoView {
    let is_dark = RwSignal::new(false);
    let light_tone = move || side_tone_of(!is_dark.get());
    let dark_tone = move || side_tone_of(is_dark.get());
    let checked = Signal::derive(move || is_dark.get());
    let choose_light = move |_| is_dark.set(false);
    let choose_dark = move |_| is_dark.set(true);
    view! {
        <div class="inline-flex items-center gap-2">
            <span
                aria-hidden="true"
                class=move || cn(&[SIDE_ICON, light_tone()])
                on:click=choose_light
            >
                <SunIcon />
            </span>
            <Switch
                checked=checked
                on_checked_change=move |value: bool| is_dark.set(value)
                attr:aria-label="Dark mode"
            />
            <span
                aria-hidden="true"
                class=move || cn(&[SIDE_ICON, dark_tone()])
                on:click=choose_dark
            >
                <MoonIcon />
            </span>
        </div>
    }
}
