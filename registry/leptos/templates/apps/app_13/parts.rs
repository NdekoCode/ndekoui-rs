use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::SearchIcon;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use super::model::Status;

fn variant_of_status(status: Status) -> BadgeVariant {
    match status {
        Status::Working => BadgeVariant::Success,
        Status::Idle | Status::Returning | Status::Charging => BadgeVariant::Secondary,
        Status::Held => BadgeVariant::Warning,
        Status::Blocked => BadgeVariant::Destructive,
    }
}

fn level_look_of(battery: u32) -> &'static str {
    match battery {
        0..=19 => "bg-destructive",
        20..=39 => "bg-warning",
        _ => "bg-foreground/50",
    }
}

fn level_style_of(battery: u32) -> String {
    format!("width:{battery}%")
}

#[component]
pub fn StatusBadge(status: Status) -> impl IntoView {
    view! { <Badge variant=variant_of_status(status)>{status.label()}</Badge> }
}

#[component]
pub fn BatteryMeter(battery: u32) -> impl IntoView {
    view! {
        <span class="flex items-center gap-1.5">
            <span
                aria-hidden="true"
                class="bg-foreground/10 h-1.5 w-8 overflow-hidden rounded-full"
            >
                <span
                    class=cn(&["block h-full rounded-full", level_look_of(battery)])
                    style=level_style_of(battery)
                ></span>
            </span>
            <span class="text-muted-foreground w-8 text-end text-xs tabular-nums">
                <span class="sr-only">"Battery "</span>
                {battery}
                "%"
            </span>
        </span>
    }
}

#[component]
pub fn SearchField(
    label: &'static str,
    #[prop(into)] value: Signal<String>,
    on_change: Callback<String>,
) -> impl IntoView {
    view! {
        <div class="relative w-full min-w-0">
            <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 z-10 size-3.5 -translate-y-1/2" />
            <Input
                attr:r#type="search"
                attr:aria-label=label
                attr:placeholder=label
                value=value
                on_value_change=on_change
                class="ps-8"
            />
        </div>
    }
}

#[component]
pub fn EmptyList(
    title: &'static str,
    line: &'static str,
    action: &'static str,
    on_action: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-1 px-6 py-12 text-center">
            <p class="text-sm font-medium">{title}</p>
            <p class="text-muted-foreground max-w-72 text-xs text-pretty">{line}</p>
            <Button
                variant=ButtonVariant::Outline
                class="mt-3"
                on_click=move |_| on_action.run(())
            >
                {action}
            </Button>
        </div>
    }
}
