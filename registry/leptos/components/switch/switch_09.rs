use leptos::prelude::*;
use ndekoui_leptos::cn;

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
pub fn Switch09() -> impl IntoView {
    let is_on = RwSignal::new(false);
    let off_tone = move || side_tone_of(!is_on.get());
    let on_tone = move || side_tone_of(is_on.get());
    let checked = Signal::derive(move || is_on.get());
    let turn_off = move |_| is_on.set(false);
    let turn_on = move |_| is_on.set(true);
    view! {
        <div class="inline-flex items-center gap-2">
            <span aria-hidden="true" class=move || cn(&[SIDE_LABEL, off_tone()]) on:click=turn_off>
                "Off"
            </span>
            <Switch
                checked=checked
                on_checked_change=move |value: bool| is_on.set(value)
                attr:aria-label="Email notifications"
            />
            <span aria-hidden="true" class=move || cn(&[SIDE_LABEL, on_tone()]) on:click=turn_on>
                "On"
            </span>
        </div>
    }
}
