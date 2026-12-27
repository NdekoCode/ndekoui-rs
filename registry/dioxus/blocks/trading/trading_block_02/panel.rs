#![allow(dead_code, reason = "a screen uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

pub const SIMULATED: &str = "Simulated prices";

pub const ILLUSTRATIVE: &str = "Illustrative";

const PANEL: &str = "bg-card hairline-ring ring-border @container flex w-full min-w-0 flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PANEL_HEADER: &str =
    "flex min-h-12 flex-wrap items-center justify-between gap-x-3 gap-y-2 px-4 py-2.5";

const FIGURE_ROW: &str = "flex min-h-7 items-center justify-between gap-3 text-[13px]";

#[component]
pub fn Panel(
    #[props(into)] title: String,
    #[props(into)] note: Option<String>,
    actions: Option<Element>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let title_id = use_id();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[PANEL, &caller_classes]);
    rsx! {
        section { "aria-labelledby": "{title_id}", class: "{classes}",
            header { class: PANEL_HEADER,
                div { class: "flex min-w-0 items-center gap-2",
                    h3 { id: "{title_id}", class: "truncate text-sm font-medium", "{title}" }
                    if let Some(note) = note {
                        Badge { variant: BadgeVariant::Secondary, class: "shrink-0", "{note}" }
                    }
                }
                {actions}
            }
            {children}
        }
    }
}

#[component]
pub fn SymbolCell(symbol: &'static str, name: &'static str) -> Element {
    rsx! {
        span { class: "flex min-w-0 items-center gap-2.5",
            CompanyMark { seed: name, size: CompanyMarkSize::Lg }
            span { class: "flex min-w-0 flex-col text-start",
                span { class: "text-[13px] leading-4 font-medium", "{symbol}" }
                span { class: "text-muted-foreground truncate text-xs leading-4", "{name}" }
            }
        }
    }
}

#[component]
pub fn FigureRow(
    #[props(into)] label: String,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let value_class = cn(&["text-end font-medium tabular-nums", &caller_classes]);
    rsx! {
        div { class: FIGURE_ROW,
            dt { class: "text-muted-foreground", "{label}" }
            dd { class: "{value_class}", {children} }
        }
    }
}
