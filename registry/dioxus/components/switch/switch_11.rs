use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{MoonIcon, SunIcon};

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
pub fn Switch11() -> Element {
    let mut is_dark = use_signal(|| false);
    let light_tone = side_tone_of(!is_dark());
    let dark_tone = side_tone_of(is_dark());
    let class = cn(&[SIDE_ICON, light_tone]);
    let checked = is_dark();
    let class_2 = cn(&[SIDE_ICON, dark_tone]);
    let choose_light = move |_| is_dark.set(false);
    let choose_dark = move |_| is_dark.set(true);
    rsx! {
        div { class: "inline-flex items-center gap-2",
            span { aria_hidden: "true", class, onclick: choose_light, SunIcon {
            } }
            Switch {
                checked,
                on_checked_change: move |value: bool| is_dark.set(value),
                aria_label: "Dark mode",
            }
            span { aria_hidden: "true", class: class_2, onclick: choose_dark, MoonIcon {
            } }
        }
    }
}
