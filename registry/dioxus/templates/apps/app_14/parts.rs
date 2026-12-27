use dioxus::prelude::*;
use ndekoui_dioxus::icons::{IconProps, SearchIcon};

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
pub fn StageBadge(stage: Stage) -> Element {
    rsx! {
        Badge { variant: variant_of_stage(stage), "{stage.label()}" }
    }
}

#[component]
pub fn LevelBadge(level: StockLevel) -> Element {
    rsx! {
        Badge { variant: variant_of_level(level), "{level.label()}" }
    }
}

#[component]
pub fn ProductTile(kind: ProductKind) -> Element {
    rsx! {
        span {
            "aria-hidden": "true",
            class: "keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg [&>svg]:size-4",
            {icon_of_product(kind)(IconProps::default())}
        }
    }
}

#[component]
pub fn SearchField(label: &'static str, value: String, on_change: EventHandler<String>) -> Element {
    rsx! {
        div { class: "relative w-full min-w-0 @2xl:max-w-64",
            SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 z-10 size-3.5 -translate-y-1/2" }
            Input {
                r#type: "search",
                aria_label: label,
                placeholder: label,
                value,
                on_value_change: move |text: String| on_change.call(text),
                class: "ps-8",
            }
        }
    }
}

#[component]
pub fn EmptyList(
    title: &'static str,
    line: &'static str,
    action: &'static str,
    on_action: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-1 px-6 py-14 text-center",
            p { class: "text-sm font-medium", "{title}" }
            p { class: "text-muted-foreground max-w-72 text-xs text-pretty", "{line}" }
            Button {
                variant: ButtonVariant::Outline,
                class: "mt-3",
                onclick: move |_| on_action.call(()),
                "{action}"
            }
        }
    }
}
