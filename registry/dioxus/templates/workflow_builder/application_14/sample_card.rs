use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::XIcon;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::samples::{Sample, SampleId, sample_press_key_of};

/// The email a test run sends through the flow, pinned over the top of the canvas while its marks
/// show.
#[component]
pub fn SampleCard(
    sample: Sample,
    /// The sample the card offers to run next.
    other: Sample,
    is_running: bool,
    pressed: Option<&'static str>,
    on_run: EventHandler<SampleId>,
    on_clear: EventHandler<()>,
) -> Element {
    let other_key = sample_press_key_of(other.id);
    let is_other_pressed = pressed == Some(other_key);
    let pressed_class = pressed_quiet_of(is_other_pressed);
    let run_class = cn(&["self-start", pressed_class]);
    let other_id = other.id;
    rsx! {
        section {
            "data-solid": "true",
            "data-canvas-overlay": "card",
            aria_label: "Sample email of the test run",
            class: "surface-raised pointer-events-auto flex w-full max-w-[19rem] flex-col gap-2 rounded-xl p-3",
            div { class: "flex items-center gap-2",
                Avatar { seed: sample.from, class: "size-6" }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    span { class: "truncate text-[13px] font-medium", "{sample.from}" }
                    span { class: "text-muted-foreground truncate text-xs", "{sample.subject}" }
                }
                Badge { variant: BadgeVariant::Secondary, "Sample" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Clear the marks of the run",
                    disabled: is_running,
                    onclick: move |_| on_clear.call(()),
                    class: "text-muted-foreground -me-1 size-6",
                    XIcon { class: "size-3.5" }
                }
            }
            // Keyed by the sample: a new sample is a new paragraph, which fades in again.
            for sample_id in [sample.id] {
                p {
                    key: "{sample_id:?}",
                    class: "text-[13px] leading-relaxed transition-opacity duration-300 starting:opacity-0",
                    "{sample.body}"
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                disabled: is_running,
                onclick: move |_| on_run.call(other_id),
                class: run_class,
                "{other.run_label}"
            }
        }
    }
}
