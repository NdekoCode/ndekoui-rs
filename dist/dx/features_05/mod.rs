use dioxus::prelude::*;
use ndekoui_dioxus::icons::NetworkIcon;

use crate::components::features_05::parts::run_pulse::{
    PulseAgent, PulseLead, PulseTool, RunPulse,
};
use crate::components::agent_run::{SeriesSlot, series_color_of};
use crate::components::brand_logos::BrandSlug;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};

const LEAD: PulseLead = PulseLead {
    name: "Planner",
    series: SeriesSlot::Five,
};

const TOOLS: [PulseTool; 5] = [
    PulseTool {
        id: "stripe",
        name: "Stripe",
        brand: BrandSlug::Stripe,
    },
    PulseTool {
        id: "quickbooks",
        name: "QuickBooks",
        brand: BrandSlug::QuickBooks,
    },
    PulseTool {
        id: "xero",
        name: "Xero",
        brand: BrandSlug::Xero,
    },
    PulseTool {
        id: "gmail",
        name: "Gmail",
        brand: BrandSlug::Gmail,
    },
    PulseTool {
        id: "gusto",
        name: "Gusto",
        brand: BrandSlug::Gusto,
    },
];

const AGENTS: [PulseAgent; 3] = [
    PulseAgent {
        id: "reconciler",
        name: "Reconciler",
        series: SeriesSlot::One,
        tool_ids: &["stripe", "quickbooks"],
    },
    PulseAgent {
        id: "collector",
        name: "Collector",
        series: SeriesSlot::Two,
        tool_ids: &["gmail", "xero"],
    },
    PulseAgent {
        id: "reviewer",
        name: "Reviewer",
        series: SeriesSlot::Three,
        tool_ids: &["gusto", "quickbooks"],
    },
];

/// One agent's part of the close, beside its mark.
struct Duty {
    name: &'static str,
    series: SeriesSlot,
    text: &'static str,
}

const DUTIES: [Duty; 3] = [
    Duty {
        name: "Reconciler",
        series: SeriesSlot::One,
        text: "Matches every bank line to an invoice or a payout.",
    },
    Duty {
        name: "Collector",
        series: SeriesSlot::Two,
        text: "Asks by email for the receipts and invoices that are missing.",
    },
    Duty {
        name: "Reviewer",
        series: SeriesSlot::Three,
        text: "Reads each drafted entry against payroll and the ledger before you do.",
    },
];

/// A section where one planner hands each part of a month-end close to an
/// agent: three duties with the mark of each agent, beside a pulse that runs
/// from the planner to the agents and out to the tools each one was given.
#[component]
pub fn Features05() -> Element {
    rsx! {
        section { class: "@container",
            div { class: "mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                div { class: "grid grid-cols-1 items-center gap-10 @3xl:grid-cols-[minmax(0,1fr)_minmax(0,26rem)] @3xl:gap-16",
                    div { class: "flex flex-col gap-8",
                        header { class: "flex max-w-2xl flex-col gap-3",
                            p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                                NetworkIcon { class: "size-4" }
                                "How a close is split"
                            }
                            h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                                "One planner, three agents, the tools you already pay for"
                            }
                            p { class: "text-muted-foreground text-base text-pretty",
                                "The planner reads the checklist of the close and hands each part to an agent. Each agent calls only the tools it was given, and every call is written down."
                            }
                        }
                        ul { class: "flex flex-col gap-3",
                            for duty in DUTIES.iter() {
                                li {
                                    key: "{duty.name}",
                                    class: "flex items-start gap-3",
                                    MeshTile {
                                        seed: duty.name,
                                        color: series_color_of(duty.series),
                                        size: MeshTileSize::Lg,
                                    }
                                    p { class: "text-[13px] leading-5 text-pretty",
                                        span { class: "font-medium", "{duty.name}" }
                                        {" "}
                                        span { class: "text-muted-foreground", "{duty.text}" }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "bg-foreground/[0.03] flex items-center justify-center rounded-2xl p-6 @2xl:p-8",
                        RunPulse { lead: LEAD, agents: &AGENTS, tools: &TOOLS }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
