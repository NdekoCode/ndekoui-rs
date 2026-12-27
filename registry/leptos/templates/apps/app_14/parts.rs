use leptos::prelude::*;
use ndekoui_leptos::icons::{IconProps, SearchIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::ProductKind;
use super::glyphs::icon_of_product;
use super::model::{Stage, StockLevel};

fn variant_of_stage(stage: Stage) -> BadgeVariant {
    match stage {
        Stage::New => BadgeVariant::Warning,
        Stage::Packed => BadgeVariant::Default,
        Stage::Shipped => BadgeVariant::Info,
        Stage::Delivered => BadgeVariant::Success,
        Stage::Cancelled => BadgeVariant::Secondary,
    }
}

fn variant_of_level(level: StockLevel) -> BadgeVariant {
    match level {
        StockLevel::Good => BadgeVariant::Success,
        StockLevel::Low => BadgeVariant::Warning,
        StockLevel::Out => BadgeVariant::Destructive,
    }
}

#[component]
pub fn StageBadge(#[prop(into)] stage: Signal<Stage>) -> impl IntoView {
    let variant = Signal::derive(move || variant_of_stage(stage.get()));
    view! { <Badge variant=variant>{move || stage.get().label()}</Badge> }
}

#[component]
pub fn LevelBadge(#[prop(into)] level: Signal<StockLevel>) -> impl IntoView {
    let variant = Signal::derive(move || variant_of_level(level.get()));
    view! { <Badge variant=variant>{move || level.get().label()}</Badge> }
}

#[component]
pub fn ProductTile(kind: ProductKind) -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            class="keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg [&>svg]:size-4"
        >
            {icon_of_product(kind)(IconProps::builder().build())}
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
        <div class="relative w-full min-w-0 @2xl:max-w-64">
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
        <div class="flex flex-col items-center gap-1 px-6 py-14 text-center">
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
