use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::switch::Switch;

const SIDE_LABEL: &str = "cursor-pointer text-[13px] font-medium transition-colors duration-150";

fn side_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-foreground";
    }
    "text-muted-foreground"
}

/// Off and On on each side, the current one in full ink.
#[component]
pub fn Switch09() -> Element {
    let mut is_on = use_signal(|| false);
    let off_tone = side_tone_of(!is_on());
    let on_tone = side_tone_of(is_on());
    let class = cn(&[SIDE_LABEL, off_tone]);
    let checked = is_on();
    let class_2 = cn(&[SIDE_LABEL, on_tone]);
    let turn_off = move |_| is_on.set(false);
    let turn_on = move |_| is_on.set(true);
    rsx! {
        div { class: "inline-flex items-center gap-2",
            span { aria_hidden: "true", class, onclick: turn_off, "Off" }
            Switch {
                checked,
                on_checked_change: move |value: bool| is_on.set(value),
                aria_label: "Email notifications",
            }
            span { aria_hidden: "true", class: class_2, onclick: turn_on, "On" }
        }
    }
}
