use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::TriangleAlertIcon;
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle};

use crate::components::lib::agent_run::{RunSnapshot, SeriesSlot, format_cost, series_color_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::mesh_tile::MeshTileSize;

use super::agent_parts::{AgentTile, CostFigure};
use super::data::{AGENT_ORDER, ALERT_SHARE, AgentId, BUDGET_USD};
use super::model::agent_copy_of;
use super::panel::Panel;

const PERCENT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Percent,
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const SLICE: &str =
    "absolute inset-0 origin-left transition-transform duration-500 ease-(--ease-out-strong)";

const ROW: &str = "flex h-7 items-center gap-2.5 text-[13px] transition-opacity duration-200";

fn percent_of(share: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &PERCENT);
    let Ok(format) = format else {
        let percent = share * 100.0;
        let whole = percent.round();
        return format!("{whole}%");
    };
    format.format(share)
}

fn share_of(usd: f64) -> f64 {
    let share = usd / BUDGET_USD;
    share.min(1.0)
}

fn slice_text_of(series: SeriesSlot, start: f64, share: f64) -> String {
    let color = series_color_of(series);
    let offset = start * 100.0;
    format!("background-color:{color};transform:translateX({offset}%) scaleX({share})")
}

/// Each agent's slice starts where the one before it ends.
fn slice_style_of(run: &RunSnapshot, id: &str) -> String {
    let mut start = 0.0;
    for agent in &run.agents {
        let cost = agent.cost_usd.unwrap_or(0.0);
        let share = share_of(cost);
        if agent.id == id {
            return slice_text_of(agent.series, start, share);
        }
        start += share;
    }
    String::new()
}

fn is_dimmed_by(focus: Option<&str>, id: &str) -> bool {
    let Some(focus) = focus else {
        return false;
    };
    focus != id
}

fn dim_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-40";
    }
    ""
}

fn left_of(total: f64) -> f64 {
    let left = BUDGET_USD - total;
    left.max(0.0)
}

fn slice_of(run: Signal<RunSnapshot>, id: AgentId) -> AnyView {
    let style = move || run.with(|run| slice_style_of(run, id.value()));
    view! { <span style=style class=SLICE></span> }.into_any()
}

#[component]
fn SpendRow(
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    id: AgentId,
) -> impl IntoView {
    let agent = Memo::new(move |_| run.with(|run| agent_copy_of(run, id)));
    let name = Memo::new(move |_| agent.with(|agent| agent.name.clone()));
    let series = Memo::new(move |_| agent.with(|agent| agent.series));
    let cost = Signal::derive(move || agent.with(|agent| agent.cost_usd.unwrap_or(0.0)));
    let class = move || {
        let is_dimmed = focus_agent_id.with(|focus| is_dimmed_by(focus.as_deref(), id.value()));
        cn(&[ROW, dim_of(is_dimmed)])
    };

    view! {
        <li class=class>
            <AgentTile name=name series=series size=MeshTileSize::Sm />
            <span class="min-w-0 flex-1 truncate">{move || name.get()}</span>
            <CostFigure usd=cost class="text-muted-foreground text-xs" />
        </li>
    }
}

fn spend_row_of(
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    id: AgentId,
) -> AnyView {
    view! { <SpendRow run=run focus_agent_id=focus_agent_id id=id /> }.into_any()
}

/// What the run has spent against its budget, slice by agent, with a
/// warning once it nears the end.
#[component]
pub fn Budget(
    #[prop(into)] run: Signal<RunSnapshot>,
    #[prop(into)] focus_agent_id: Signal<Option<String>>,
    class: &'static str,
) -> impl IntoView {
    let total = Memo::new(move |_| run.with(|run| run.usage.cost_usd));
    let share = Memo::new(move |_| share_of(total.get()));
    let total_figure = Signal::from(total);
    let is_over = Signal::derive(move || share.get() >= ALERT_SHARE);
    let spent_label = move || format!("{} of the budget spent", percent_of(share.get()));
    let spent_text = move || format!("{} spent", percent_of(share.get()));
    let left_text = move || format_cost(left_of(total.get()));
    let alert_text = format!("Alert at {}", percent_of(ALERT_SHARE));
    let budget_text = format!("of {}", format_cost(BUDGET_USD));
    let marker_left = ALERT_SHARE * 100.0;
    let marker_style = format!("left:{marker_left}%");
    let ids = AGENT_ORDER.iter();
    let slices: Vec<AnyView> = ids.map(|id| slice_of(run, *id)).collect();
    let row_ids = AGENT_ORDER.iter();
    let rows: Vec<AnyView> = row_ids
        .map(|id| spend_row_of(run, focus_agent_id, *id))
        .collect();
    let meta = || view! { <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge> };

    view! {
        <Panel panel="budget" title="Budget" class=class meta=meta>
            <div class="flex items-baseline gap-2">
                <CostFigure usd=total_figure class="text-2xl leading-8 font-semibold" />
                <span class="text-muted-foreground text-xs tabular-nums">{budget_text}</span>
            </div>
            <div class="flex flex-col gap-1.5">
                <div
                    role="img"
                    aria-label=spent_label
                    class="bg-foreground/10 relative h-2 overflow-hidden rounded-full [direction:ltr]"
                >
                    {slices}
                    <span
                        aria-hidden="true"
                        style=marker_style
                        class="bg-foreground/40 absolute inset-y-0 w-px"
                    ></span>
                </div>
                <p class="text-muted-foreground flex justify-between text-xs tabular-nums">
                    <span>{spent_text}</span>
                    <span>{alert_text}</span>
                </p>
            </div>
            <Fold open=is_over>
                <p class="bg-warning/10 text-warning-foreground flex items-start gap-2 rounded-lg p-2.5 text-xs leading-5">
                    <TriangleAlertIcon class="mt-0.5 size-3.5 shrink-0" />
                    "Past 80% of the budget. "
                    {left_text}
                    " is left for this run."
                </p>
            </Fold>
            <ul aria-label="Spend by agent" class="flex flex-col gap-1">
                {rows}
            </ul>
        </Panel>
    }
}
