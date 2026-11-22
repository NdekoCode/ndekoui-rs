//! A quiet button that plays a finished run again: it rises in once the run
//! is over and leaves when the replay starts.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::RotateCcwIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const LABEL: &str = "Replay the run";

/// Shown while `is_shown`, it calls `on_replay` when pressed. It rises in
/// and sinks out; with reduced motion it only fades.
#[component]
pub fn ReplayButton(
    is_shown: bool,
    on_replay: EventHandler<()>,
    /// What the button says.
    #[props(into, default = String::from(LABEL))]
    label: String,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = rise_presence_of(should_reduce_motion());
    let presence = use_presence(is_shown, motion);

    rsx! {
        if presence.is_mounted() {
            span {
                class: "inline-flex",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_replay.call(()),
                    class: "text-muted-foreground",
                    RotateCcwIcon {}
                    "{label}"
                }
            }
        }
    }
}
