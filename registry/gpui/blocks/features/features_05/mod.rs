use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::NetworkIcon;
use ndekoui_gpui::prelude::*;

use crate::components::illustration::parts::run_pulse::{
    PulseAgent, PulseLead, PulseTool, RunPulse,
};
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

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

#[derive(Clone)]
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

pub struct Features05 {
    key: Key,
}

component!(Features05);
ndekoui_gpui::default_new!(Features05);

#[allow(dead_code)]
impl Features05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Features05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().container())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_cols(1)
                                    .items_center()
                                    .gap_10()
                                    .at_container(
                                        px(768.0),
                                        |look| {
                                            look
                                                .grid_columns(&[Track::Fr(1.0), Track::UpTo(26.0)])
                                                .gap_16()
                                        },
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_8())
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().max_w(rems(42.0)).flex_col().gap_3(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().primary_ink)
                                                            .flex()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(NetworkIcon::new().look(Look::new().size_4()))
                                                    .child("How a close is split"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_2xl()
                                                            .line_height(rems(2.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance()
                                                            .at_container(
                                                                px(672.0),
                                                                |look| look.text_3xl().line_height(rems(2.25)),
                                                            ),
                                                    )
                                                    .child(
                                                        "One planner, three agents, the tools you already pay for",
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_base()
                                                            .line_height(rems(1.5)),
                                                    )
                                                    .child(
                                                        "The planner reads the checklist of the close and hands each part to an agent. Each agent calls only the tools it was given, and every call is written down.",
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_3())
                                            .role(Role::List)
                                            .children(
                                                DUTIES
                                                    .iter()
                                                    .map(|duty| {
                                                        div()
                                                            .id(duty.name)
                                                            .look(Look::new().flex().items_start().gap_3())
                                                            .child(
                                                                MeshTile::new()
                                                                    .seed(duty.name)
                                                                    .color(series_color_of(duty.series))
                                                                    .size(MeshTileSize::Lg),
                                                            )
                                                            .child(
                                                                html::inline()
                                                                    .look(
                                                                        Look::new().text_size(px(13.0)).line_height(rems(1.25)),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                                            .child(duty.name),
                                                                    )
                                                                    .child(" ")
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().text_color(theme().muted_foreground))
                                                                            .child(duty.text),
                                                                    ),
                                                            )
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_2xl)
                                            .p_6()
                                            .at_container(px(672.0), |look| look.p_8()),
                                    )
                                    .child(RunPulse::new(LEAD, &AGENTS, &TOOLS)),
                            ),
                    ),
            )
    }
}
