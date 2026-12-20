use dioxus::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{RequestId, RequestSeed, Risk, agent_of};
use super::session::Decision;

fn risk_word_of(risk: Risk) -> &'static str {
    match risk {
        Risk::Low => "Low risk",
        Risk::Medium => "Medium risk",
        Risk::High => "High risk",
    }
}

fn risk_variant_of(risk: Risk) -> BadgeVariant {
    match risk {
        Risk::Low => BadgeVariant::Secondary,
        Risk::Medium => BadgeVariant::Warning,
        Risk::High => BadgeVariant::Destructive,
    }
}

fn is_pressed_control(pressed: Option<&'static str>, control: &str) -> bool {
    pressed.is_some_and(|name| name == control)
}

/// A request an agent waits on: who asks, what and how risky, how long it
/// waits, and the two answers.
#[component]
pub fn RequestRow(
    request: &'static RequestSeed,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(RequestId, Decision)>,
) -> Element {
    let agent = agent_of(request.agent_id);
    let color = series_color_of(agent.series);
    let request_value = request.id.value();
    let allow_control = format!("allow-{request_value}");
    let deny_control = format!("deny-{request_value}");
    let is_allow_pressed = is_pressed_control(pressed, &allow_control);
    let is_deny_pressed = is_pressed_control(pressed, &deny_control);
    let allow_class = pressed_solid_of(is_allow_pressed);
    let deny_class = pressed_quiet_of(is_deny_pressed);
    let risk_variant = risk_variant_of(request.risk);
    let risk_word = risk_word_of(request.risk);
    rsx! {
        div { class: "flex flex-wrap items-start gap-x-3 gap-y-2.5 px-4 py-3",
            MeshTile { seed: agent.name, color, size: MeshTileSize::Lg }
            div { class: "flex min-w-0 flex-1 basis-52 flex-col gap-0.5",
                p { class: "flex flex-wrap items-center gap-x-2 gap-y-1",
                    span { class: "text-[13px] leading-5 font-medium text-pretty", "{request.title}" }
                    Badge { variant: risk_variant, "{risk_word}" }
                }
                p { class: "text-muted-foreground text-xs leading-5 text-pretty",
                    "{agent.name} asks. {request.detail}"
                }
                p { class: "text-muted-foreground text-xs", "{request.waiting}" }
            }
            div { class: "flex shrink-0 items-center gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    aria_label: "Allow: {request.title}",
                    onclick: move |_| on_decide.call((request.id, Decision::Approved)),
                    class: allow_class,
                    "Allow"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    aria_label: "Deny: {request.title}",
                    onclick: move |_| on_decide.call((request.id, Decision::Denied)),
                    class: deny_class,
                    "Deny"
                }
            }
        }
    }
}
