use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::wash::Wash;

use super::model::ApprovalStep;
use super::run::Decision;
use super::samples::{SampleId, sample_of};

const CARD: &str = "surface-raised focus-visible:ring-ring/25 absolute top-[calc(var(--step-height)+8px)] left-0 isolate flex w-60 origin-top-left scale-[calc(1/var(--zoom,1))] cursor-default flex-col gap-2.5 rounded-xl p-3 text-start transition-[opacity,translate] duration-200 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] @2xl/canvas:top-0 @2xl/canvas:left-[calc(var(--step-width)+8px)] starting:translate-y-1 starting:opacity-0";

/// What a step asks a person before the run goes on. It hangs from its step on the canvas and keeps
/// its size whatever the zoom, so its two answers stay easy to press on a phone.
#[component]
pub fn ApprovalCard(
    step: ApprovalStep,
    sample_id: SampleId,
    workflow_name: String,
    #[props(!optional)] pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> Element {
    let title_id = use_id();
    let keys_id = use_id();
    // Enter answers only on the card itself: on one of its buttons, the button answers.
    let mut is_card_focused = use_signal(|| false);
    let sample = sample_of(sample_id);
    let is_allow_pressed = pressed == Some("allow");
    let decide_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Escape {
            event.prevent_default();
            on_decide.call(Decision::Denied);
            return;
        }
        let is_enter = key == Key::Enter;
        if is_enter && is_card_focused() {
            event.prevent_default();
            on_decide.call(Decision::Approved);
        }
    };
    rsx! {
        div {
            role: "group",
            tabindex: "0",
            "data-solid": "true",
            "data-approval-card": "true",
            aria_labelledby: "{title_id}",
            aria_describedby: "{keys_id}",
            onkeydown: decide_from_keys,
            onfocus: move |_| is_card_focused.set(true),
            onblur: move |_| is_card_focused.set(false),
            class: CARD,
            Wash { color: "var(--warning)" }
            div { class: "flex items-center gap-2",
                h3 {
                    id: "{title_id}",
                    class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                    "{step.name}"
                }
                Badge { variant: BadgeVariant::Warning, "Waiting on you" }
            }
            if let Some(request) = sample.request.as_ref() {
                div { class: "flex flex-col gap-0.5",
                    p { class: "text-2xl leading-8 font-semibold tabular-nums", "{request.amount}" }
                    p { class: "text-muted-foreground text-xs", "{request.order}, {request.item}" }
                }
            }
            p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                Avatar { seed: sample.from, class: "size-4" }
                span { class: "min-w-0", "Asked by {workflow_name}, for {sample.from}" }
            }
            div { class: "flex flex-wrap items-center gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_decide.call(Decision::Approved),
                    class: pressed_solid_of(is_allow_pressed),
                    "Allow"
                    Kbd { class: "ms-0.5", "Enter" }
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_decide.call(Decision::Denied),
                    "Deny"
                    Kbd { class: "ms-0.5", "Esc" }
                }
                Badge { variant: BadgeVariant::Secondary, class: "ms-auto", "Illustrative" }
            }
            span { id: "{keys_id}", class: "sr-only", "Enter allows, Escape denies" }
        }
    }
}
