use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::level_bars::LevelBars;

fn listen_label_of(is_listening: bool) -> &'static str {
    if is_listening {
        return "Stop";
    }
    "Speak"
}

#[component]
pub fn LevelBarsDemo() -> Element {
    let mut is_listening = use_signal(|| false);
    let listening = is_listening();
    let label = listen_label_of(listening);

    rsx! {
        div { class: "flex items-center gap-3 text-[13px]",
            LevelBars { is_active: listening, intensity: 1.0, count: 20 }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                aria_pressed: "{listening}",
                onclick: move |_| is_listening.toggle(),
                "{label}"
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        LevelBarsDemo {}
    }
}
