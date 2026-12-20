use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::BookIcon;
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{AgentStatus, SeriesSlot, series_color_of};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::ToolMeta;

/// Every status, in the order the words are listed.
const STATUS_ORDER: [AgentStatus; 5] = [
    AgentStatus::Idle,
    AgentStatus::Running,
    AgentStatus::Waiting,
    AgentStatus::Failed,
    AgentStatus::Done,
];

const DOT: &str = "size-1.5 shrink-0 rounded-full transition-colors duration-200";

const KEYCAP: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

const SMALL_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const LARGE_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

pub fn agent_status_word_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "Idle",
        AgentStatus::Running => "Running",
        AgentStatus::Waiting => "Waiting on you",
        AgentStatus::Failed => "Failed",
        AgentStatus::Done => "Done",
    }
}

pub fn agent_status_words() -> Vec<String> {
    let words = STATUS_ORDER.iter();
    let words = words.map(|status| agent_status_word_of(*status).to_string());
    words.collect()
}

fn dot_tone_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "bg-muted-foreground/45",
        AgentStatus::Running => "bg-info",
        AgentStatus::Waiting => "bg-warning",
        AgentStatus::Failed => "bg-destructive",
        AgentStatus::Done => "bg-success",
    }
}

fn pulse_of(is_live: bool) -> &'static str {
    if is_live {
        return "animate-pulse";
    }
    ""
}

/// Matches `format_cost`: three decimals under a dollar, two above.
fn cost_format_of(usd: f64) -> NumberFormatOptions {
    if usd < 1.0 {
        return SMALL_COST;
    }
    LARGE_COST
}

/// A dot only breathes while its agent really runs, and the page lets a
/// few of them do it at a time.
#[component]
pub fn StatusDot(
    #[prop(into)] status: Signal<AgentStatus>,
    #[prop(into, optional)] is_pulsing: Signal<bool>,
) -> impl IntoView {
    let class = move || {
        let current = status.get();
        let is_running = current == AgentStatus::Running;
        let is_live = is_running && is_pulsing.get();
        cn(&[DOT, dot_tone_of(current), pulse_of(is_live)])
    };
    view! { <span aria-hidden="true" class=class></span> }
}

#[component]
pub fn AgentTile(
    #[prop(into)] name: Signal<String>,
    #[prop(into)] series: Signal<SeriesSlot>,
    #[prop(default = MeshTileSize::Lg)] size: MeshTileSize,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let color = Signal::derive(move || series_color_of(series.get()).to_string());
    view! { <MeshTile seed=name color=color size=size class=class /> }
}

/// A known tool wears its real mark. The ledger has none, so it wears a
/// key cap with a book.
#[component]
pub fn ToolTile(tool: &'static ToolMeta) -> impl IntoView {
    if let Some(brand) = tool.brand {
        return view! { <BrandTile brand=brand size=BrandTileSize::Lg title=tool.name /> }
            .into_any();
    }
    view! {
        <span title=tool.name class=KEYCAP>
            <BookIcon class="size-3.5" />
            <span class="sr-only">{tool.name}</span>
        </span>
    }
    .into_any()
}

#[component]
pub fn CostFigure(
    #[prop(into)] usd: Signal<f64>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let format = Signal::derive(move || cost_format_of(usd.get()));
    let figure_class = cn(&["tabular-nums", class]);
    view! { <MotionNumber value=usd format=format class=figure_class /> }
}
