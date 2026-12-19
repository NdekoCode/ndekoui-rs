use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::RESULT_COUNT;
use super::session::Phase;

const GENERATE: &str = "relative w-full overflow-hidden disabled:opacity-100 @md:w-64";

const FILL: &str = "bg-primary-foreground/25 absolute inset-0 origin-left transition-transform duration-500 ease-linear";

fn fill_of(phase: Phase, progress: u32) -> String {
    if phase != Phase::Generating {
        return String::from("transform:scaleX(0)");
    }
    let share = f64::from(progress) / 100.0;
    format!("transform:scaleX({share})")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LabelKey {
    Generate,
    Again,
    Generating,
}

impl LabelKey {
    fn key(self) -> &'static str {
        match self {
            Self::Generate => "generate",
            Self::Again => "again",
            Self::Generating => "generating",
        }
    }
}

fn label_key_of(phase: Phase) -> LabelKey {
    if phase == Phase::Generating {
        return LabelKey::Generating;
    }
    if phase == Phase::Done {
        return LabelKey::Again;
    }
    LabelKey::Generate
}

fn label_of(label_key: LabelKey, progress: u32) -> Element {
    match label_key {
        LabelKey::Generate => rsx! { "Generate {RESULT_COUNT} options" },
        LabelKey::Again => rsx! { "Generate again" },
        LabelKey::Generating => rsx! {
            span {
                "Generating "
                span { class: "tabular-nums", "{progress}%" }
            }
        },
    }
}

/// The button that generates the options, filling up while they are made,
/// and the way back to the start once they are there.
#[component]
pub fn GenerateBar(
    phase: Phase,
    progress: u32,
    is_pressed: bool,
    on_generate: EventHandler<()>,
    on_start_over: EventHandler<()>,
) -> Element {
    let label_key = label_key_of(phase);
    let is_generating = phase == Phase::Generating;
    let is_done = phase == Phase::Done;
    let fill = fill_of(phase, progress);
    let classes = cn(&[GENERATE, pressed_solid_of(is_pressed)]);
    let label = label_of(label_key, progress);
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            Button {
                r#type: "button",
                size: ButtonSize::Lg,
                disabled: is_generating,
                focusable_when_disabled: true,
                onclick: move |_| on_generate.call(()),
                class: classes,
                span { "aria-hidden": "true", style: fill, class: FILL }
                Swap { swap_key: label_key.key(), class: "relative", {label} }
            }
            if is_done {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Lg,
                    onclick: move |_| on_start_over.call(()),
                    class: "text-muted-foreground",
                    "Start over"
                }
            }
        }
    }
}
