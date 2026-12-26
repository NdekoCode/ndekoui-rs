#![allow(dead_code, reason = "a screen uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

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
    #[prop(into)] title: Signal<String>,
    #[prop(into, optional)] note: Option<String>,
    #[prop(into, optional)] actions: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[PANEL, &caller_classes])
    };
    let badge = note.map(|note| {
        view! {
            <Badge variant=BadgeVariant::Secondary class="shrink-0">
                {note}
            </Badge>
        }
    });
    let controls = actions.map(|actions| actions.run());
    view! {
        <section aria-labelledby=labelled_by class=classes>
            <header class=PANEL_HEADER>
                <div class="flex min-w-0 items-center gap-2">
                    <h3 id=title_id class="truncate text-sm font-medium">
                        {title}
                    </h3>
                    {badge}
                </div>
                {controls}
            </header>
            {children()}
        </section>
    }
}

#[component]
pub fn SymbolCell(symbol: &'static str, name: &'static str) -> impl IntoView {
    view! {
        <span class="flex min-w-0 items-center gap-2.5">
            <CompanyMark seed=name size=CompanyMarkSize::Lg />
            <span class="flex min-w-0 flex-col text-start">
                <span class="text-[13px] leading-4 font-medium">{symbol}</span>
                <span class="text-muted-foreground truncate text-xs leading-4">{name}</span>
            </span>
        </span>
    }
}

#[component]
pub fn FigureRow(
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let value_class = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["text-end font-medium tabular-nums", &caller_classes])
    };
    view! {
        <div class=FIGURE_ROW>
            <dt class="text-muted-foreground">{label}</dt>
            <dd class=value_class>{children()}</dd>
        </div>
    }
}
