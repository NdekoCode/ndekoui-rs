use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::TriangleAlertIcon;
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle};

use crate::components::lib::agent_run::{RunSnapshot, SeriesSlot, format_cost, series_color_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::mesh_tile::MeshTileSize;

use super::agent_parts::{AgentTile, CostFigure};
use super::data::{ALERT_SHARE, BUDGET_USD};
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

fn row_class_of(focus: Option<&str>, id: &str) -> String {
    let is_dimmed = is_dimmed_by(focus, id);
    cn(&[ROW, dim_of(is_dimmed)])
}

/// What the run has spent against its budget, slice by agent, with a
/// warning once it nears the end.
#[component]
pub fn Budget(
    run: RunSnapshot,
    #[props(!optional)] focus_agent_id: Option<String>,
    class: &'static str,
) -> Element {
    let total = run.usage.cost_usd;
    let share = share_of(total);
    let is_over = share >= ALERT_SHARE;
    let spent = percent_of(share);
    let left = format_cost(left_of(total));
    let alert = percent_of(ALERT_SHARE);
    let budget = format_cost(BUDGET_USD);
    let marker_left = ALERT_SHARE * 100.0;
    let focus = focus_agent_id.as_deref();

    rsx! {
        Panel {
            panel: "budget",
            title: "Budget",
            class,
            meta: rsx! {
                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
            },
            div { class: "flex items-baseline gap-2",
                CostFigure { usd: total, class: "text-2xl leading-8 font-semibold" }
                span { class: "text-muted-foreground text-xs tabular-nums", "of {budget}" }
            }
            div { class: "flex flex-col gap-1.5",
                div {
                    role: "img",
                    "aria-label": "{spent} of the budget spent",
                    class: "bg-foreground/10 relative h-2 overflow-hidden rounded-full [direction:ltr]",
                    for agent in run.agents.iter() {
                        span {
                            key: "{agent.id}",
                            style: slice_style_of(&run, &agent.id),
                            class: SLICE,
                        }
                    }
                    span {
                        "aria-hidden": "true",
                        style: "left:{marker_left}%",
                        class: "bg-foreground/40 absolute inset-y-0 w-px",
                    }
                }
                p { class: "text-muted-foreground flex justify-between text-xs tabular-nums",
                    span { "{spent} spent" }
                    span { "Alert at {alert}" }
                }
            }
            Fold { open: is_over,
                p { class: "bg-warning/10 text-warning-foreground flex items-start gap-2 rounded-lg p-2.5 text-xs leading-5",
                    TriangleAlertIcon { class: "mt-0.5 size-3.5 shrink-0" }
                    "Past 80% of the budget. {left} is left for this run."
                }
            }
            ul { "aria-label": "Spend by agent", class: "flex flex-col gap-1",
                for agent in run.agents.iter() {
                    li {
                        key: "{agent.id}",
                        class: row_class_of(focus, &agent.id),
                        AgentTile {
                            name: agent.name.clone(),
                            series: agent.series,
                            size: MeshTileSize::Sm,
                        }
                        span { class: "min-w-0 flex-1 truncate", "{agent.name}" }
                        CostFigure {
                            usd: agent.cost_usd.unwrap_or(0.0),
                            class: "text-muted-foreground text-xs",
                        }
                    }
                }
            }
        }
    }
}
