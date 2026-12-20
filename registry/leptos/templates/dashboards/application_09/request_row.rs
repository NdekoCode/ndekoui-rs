use leptos::ev::MouseEvent;
use leptos::prelude::*;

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
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<(RequestId, Decision)>,
) -> impl IntoView {
    let agent = agent_of(request.agent_id);
    let color = series_color_of(agent.series);
    let request_value = request.id.value();
    let allow_control = format!("allow-{request_value}");
    let deny_control = format!("deny-{request_value}");
    let allow_class = Signal::derive(move || {
        let is_pressed = is_pressed_control(pressed.get(), &allow_control);
        pressed_solid_of(is_pressed).to_string()
    });
    let deny_class = Signal::derive(move || {
        let is_pressed = is_pressed_control(pressed.get(), &deny_control);
        pressed_quiet_of(is_pressed).to_string()
    });
    let allow_label = format!("Allow: {}", request.title);
    let deny_label = format!("Deny: {}", request.title);
    let asks_line = format!("{} asks. {}", agent.name, request.detail);
    let allow = move |_: MouseEvent| on_decide.run((request.id, Decision::Approved));
    let risk_variant = risk_variant_of(request.risk);
    let risk_word = risk_word_of(request.risk);
    let deny = move |_: MouseEvent| on_decide.run((request.id, Decision::Denied));
    view! {
        <div class="flex flex-wrap items-start gap-x-3 gap-y-2.5 px-4 py-3">
            <MeshTile seed=agent.name color=color size=MeshTileSize::Lg />
            <div class="flex min-w-0 flex-1 basis-52 flex-col gap-0.5">
                <p class="flex flex-wrap items-center gap-x-2 gap-y-1">
                    <span class="text-[13px] leading-5 font-medium text-pretty">{request.title}</span>
                    <Badge variant=risk_variant>{risk_word}</Badge>
                </p>
                <p class="text-muted-foreground text-xs leading-5 text-pretty">{asks_line}</p>
                <p class="text-muted-foreground text-xs">{request.waiting}</p>
            </div>
            <div class="flex shrink-0 items-center gap-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    attr:aria-label=allow_label
                    on_click=allow
                    class=allow_class
                >
                    "Allow"
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    attr:aria-label=deny_label
                    on_click=deny
                    class=deny_class
                >
                    "Deny"
                </Button>
            </div>
        </div>
    }
}
