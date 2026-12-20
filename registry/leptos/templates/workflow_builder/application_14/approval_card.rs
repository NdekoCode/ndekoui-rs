use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::wash::Wash;

use super::model::ApprovalStep;
use super::run::Decision;
use super::samples::Sample;

const CARD: &str = "surface-raised focus-visible:ring-ring/25 absolute top-[calc(var(--step-height)+8px)] left-0 isolate flex w-60 origin-top-left scale-[calc(1/var(--zoom,1))] cursor-default flex-col gap-2.5 rounded-xl p-3 text-start transition-[opacity,translate] duration-200 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] @2xl/canvas:top-0 @2xl/canvas:left-[calc(var(--step-width)+8px)] starting:translate-y-1 starting:opacity-0";

fn is_on_card(event: &ev::KeyboardEvent) -> bool {
    let target = event.target();
    let current = event.current_target();
    target == current
}

/// What a step asks a person before the run goes on. It hangs from its step on the canvas and keeps
/// its size whatever the zoom, so its two answers stay easy to press on a phone.
#[component]
pub fn ApprovalCard(
    #[prop(into)] step: Signal<ApprovalStep>,
    #[prop(into)] sample: Signal<&'static Sample>,
    #[prop(into)] workflow_name: Signal<String>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let title_id = use_id();
    let keys_id = use_id();
    let allow = move || on_decide.run(Decision::Approved);
    let deny = move || on_decide.run(Decision::Denied);
    let decide_from_keys = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            event.prevent_default();
            deny();
            return;
        }
        let is_enter = event.key() == "Enter";
        if is_enter && is_on_card(&event) {
            event.prevent_default();
            allow();
        }
    };
    let name = move || step.with(|step| step.name.clone());
    let request = move || {
        let request = sample.get().request.as_ref()?;
        let view = view! {
            <div class="flex flex-col gap-0.5">
                <p class="text-2xl leading-8 font-semibold tabular-nums">{request.amount}</p>
                <p class="text-muted-foreground text-xs">{request.order}", "{request.item}</p>
            </div>
        };
        Some(view)
    };
    let from = Signal::derive(move || sample.get().from.to_string());
    let asked_by = move || format!("Asked by {}, for {}", workflow_name.get(), from.get());
    let allow_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("allow");
        pressed_solid_of(is_pressed).to_string()
    });
    let labelled_by = title_id.clone();
    let described_by = keys_id.clone();
    view! {
        <div
            role="group"
            tabindex="0"
            data-solid="true"
            data-approval-card="true"
            aria-labelledby=labelled_by
            aria-describedby=described_by
            on:keydown=decide_from_keys
            class=CARD
        >
            <Wash color="var(--warning)" />
            <div class="flex items-center gap-2">
                <h3 id=title_id class="min-w-0 flex-1 truncate text-[13px] font-medium">
                    {name}
                </h3>
                <Badge variant=BadgeVariant::Warning>"Waiting on you"</Badge>
            </div>
            {request}
            <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                <Avatar seed=from class="size-4" />
                <span class="min-w-0">{asked_by}</span>
            </p>
            <div class="flex flex-wrap items-center gap-2">
                <Button r#type="button" size=ButtonSize::Sm on_click=move |_| allow() class=allow_class>
                    "Allow"
                    <Kbd class="ms-0.5">"Enter"</Kbd>
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on_click=move |_| deny()
                >
                    "Deny"
                    <Kbd class="ms-0.5">"Esc"</Kbd>
                </Button>
                <Badge variant=BadgeVariant::Secondary class="ms-auto">
                    "Illustrative"
                </Badge>
            </div>
            <span id=keys_id class="sr-only">
                "Enter allows, Escape denies"
            </span>
        </div>
    }
}
