use std::f64::consts::PI;

use leptos::prelude::*;
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_leptos::use_id;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT_COUNT, AGENT_ORDER, AgentId, BUDGET_LABEL, BUDGET_USD, agent_of};
use super::session::total_spend_of;

const CENTS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

const VIEW: f64 = 36.0;

const CENTRE: f64 = VIEW / 2.0;

const RADIUS: f64 = 15.0;

const CIRCUMFERENCE: f64 = 2.0 * PI * RADIUS;

const VIEW_BOX: &str = "0 0 36 36";

fn share_of(amount: f64) -> f64 {
    let share = amount / BUDGET_USD;
    share.min(1.0)
}

fn empty_length_of(share: f64) -> f64 {
    CIRCUMFERENCE * (1.0 - share)
}

fn percent_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

fn bar_style_of(color: &str, share: f64) -> String {
    format!("background-color: {color}; transform: scaleX({share})")
}

/// The ring eases to its new length once per run, which is the only time
/// it is painted again.
#[component]
fn UsageRing(#[prop(into)] share: Signal<f64>) -> impl IntoView {
    let percent = Signal::derive(move || percent_of(share.get()));
    let empty_length = move || empty_length_of(share.get());
    view! {
        <span class="relative inline-flex size-24 shrink-0 items-center justify-center">
            <svg aria-hidden="true" viewBox=VIEW_BOX class="absolute inset-0 size-full -rotate-90">
                <circle
                    cx=CENTRE
                    cy=CENTRE
                    r=RADIUS
                    fill="none"
                    stroke-width="3"
                    class="stroke-foreground/10"
                />
                <circle
                    cx=CENTRE
                    cy=CENTRE
                    r=RADIUS
                    fill="none"
                    stroke-width="3"
                    stroke-linecap="round"
                    stroke-dasharray=CIRCUMFERENCE
                    stroke-dashoffset=empty_length
                    class="stroke-primary transition-[stroke-dashoffset] duration-500 ease-(--ease-out-strong)"
                />
            </svg>
            <span class="flex items-baseline text-xl font-semibold">
                <MotionNumber value=percent />
                <span class="text-muted-foreground text-xs font-normal">"%"</span>
            </span>
        </span>
    }
}

/// One agent's spend this month, with its part of the budget as a bar.
#[component]
fn AgentSpend(agent_id: AgentId, #[prop(into)] amount: Signal<f64>) -> impl IntoView {
    let agent = agent_of(agent_id);
    let color = series_color_of(agent.series);
    let bar_style = move || {
        let share = share_of(amount.get());
        bar_style_of(color, share)
    };
    view! {
        <li class="flex flex-col gap-1.5">
            <div class="flex items-center gap-2">
                <MeshTile seed=agent.name color=color size=MeshTileSize::Sm />
                <span class="min-w-0 flex-1 truncate text-[13px]">{agent.name}</span>
                <MotionNumber value=amount format=CENTS class="text-xs" />
            </div>
            <span class="bg-foreground/[0.06] block h-1 overflow-hidden rounded-full">
                <span
                    style=bar_style
                    class="block h-full origin-left rounded-full transition-transform duration-500 ease-(--ease-out-strong)"
                ></span>
            </span>
        </li>
    }
}

/// What the month cost so far against the budget, and the part of each
/// agent.
#[component]
pub fn UsageCard(#[prop(into)] spend: Signal<[f64; AGENT_COUNT]>) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let total = Signal::derive(move || spend.with(total_spend_of));
    let share = Signal::derive(move || share_of(total.get()));
    let budget_line = format!("of {BUDGET_LABEL} budget");
    let agent_rows = AGENT_ORDER.map(|agent_id| {
        let amount = Signal::derive(move || spend.with(|amounts| amounts[agent_id.index()]));
        view! { <AgentSpend agent_id=agent_id amount=amount /> }
    });
    let agent_rows = agent_rows.into_iter();
    let agent_rows = agent_rows.collect_view();
    view! {
        <section
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <h2 id=title_id class="text-sm font-medium">
                "Usage this month"
            </h2>
            <div class="flex items-center gap-4">
                <UsageRing share=share />
                <div class="flex min-w-0 flex-col gap-0.5">
                    <span class="text-muted-foreground text-xs">"Spent so far"</span>
                    <MotionNumber value=total format=CENTS class="text-xl font-semibold" />
                    <span class="text-muted-foreground text-xs">{budget_line}</span>
                </div>
            </div>
            <ul aria-label="Spend by agent" class="flex flex-col gap-3.5">
                {agent_rows}
            </ul>
        </section>
    }
}
