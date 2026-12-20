use dioxus::prelude::*;
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::agent_run::format_tokens;
use crate::components::demonstration::spoken_unless;
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;

use self::parts::compact_offer::{CompactOffer, context_announcement_of};
use self::parts::context::{
    Compaction, ContextBudget, ContextItem, ContextPartId, ContextSlot, free_tokens_of, level_of,
    reserve_style, turn_count_of, used_tokens_of,
};
use self::parts::context_header::ContextHeader;
use self::parts::token_count::TokenCount;
use self::parts::use_context_demo::{
    CompactStatus, ContextAction, ContextSessionConfig, ContextStep, filling_script,
    filling_session, use_context_session,
};

/// A cell of the field: a part of the context, the room left or the
/// reserve.
type CellKind = ContextSlot;

/// A row of the legend.
#[derive(Clone, Copy, Debug, PartialEq)]
struct LegendEntry {
    kind: CellKind,
    label: &'static str,
    tokens: f64,
}

/// Where the fill stood: how many cells are filled now, and before the
/// last change.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FillHistory {
    filled: usize,
    previous: usize,
}

/// One cell holds a thousand tokens; a 200k context is a field of 10 rows
/// of 20.
const TOKENS_PER_CELL: f64 = 1000.0;

const FILL_STAGGER_MS: usize = 14;

const FREE_FILL: &str = "color-mix(in oklab, var(--foreground) 6%, transparent)";

const DIMMED_PERCENT: u32 = 25;

const DIMMED_OPACITY: f64 = 0.25;

const CELL_CLASS: &str = "aspect-square rounded-[3px] transition-[background-color,opacity] duration-300 ease-(--ease-out-strong)";

const LEGEND_BUTTON: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 aria-pressed:bg-foreground/[0.05] flex h-8 w-full cursor-pointer items-center gap-2.5 rounded-md px-2 text-start text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const TURN_BAR: &str = "min-w-0 flex-1 origin-bottom rounded-t-[2px] transition-[background-color,scale] duration-300 ease-(--ease-out-strong) starting:scale-y-0";

const MIN_BAR_PERCENT: f64 = 8.0;

/// The fill of a cell, none for the reserve, which is hatched.
fn fill_of(kind: CellKind) -> Option<&'static str> {
    match kind {
        ContextSlot::Part(id) => Some(id.fill()),
        ContextSlot::Free => Some(FREE_FILL),
        ContextSlot::Reserve => None,
    }
}

fn cell_style_of(kind: CellKind) -> String {
    let Some(fill) = fill_of(kind) else {
        return reserve_style();
    };
    format!("background-color:{fill}")
}

/// A cell that steps back keeps a quarter of its colour. The colour itself
/// fades, so two hundred cells dim in one repaint of the field and none of
/// them becomes a layer of its own.
fn dimmed_cell_style_of(kind: CellKind) -> String {
    let Some(fill) = fill_of(kind) else {
        let look = reserve_style();
        let opacity = number_text(DIMMED_OPACITY);
        return format!("{look};opacity:{opacity}");
    };
    format!("background-color:color-mix(in oklab, {fill} {DIMMED_PERCENT}%, transparent)")
}

fn cell_count_of(tokens: f64) -> usize {
    let cells = (tokens / TOKENS_PER_CELL).round();
    cells as usize
}

/// Parts fill cells in order, rounded on running totals so the field always
/// adds up to the limit.
fn cell_kinds_of(budget: &ContextBudget) -> Vec<CellKind> {
    let total = cell_count_of(budget.limit);
    let reserve_cells = cell_count_of(budget.reserve);
    let free_end = total - reserve_cells;
    let mut kinds = Vec::new();
    let mut running_tokens = 0.0;
    for part in &budget.parts {
        running_tokens += part.tokens;
        let part_end = cell_count_of(running_tokens);
        let boundary = part_end.min(free_end);
        while kinds.len() < boundary {
            kinds.push(ContextSlot::Part(part.id));
        }
    }
    while kinds.len() < free_end {
        kinds.push(ContextSlot::Free);
    }
    while kinds.len() < total {
        kinds.push(ContextSlot::Reserve);
    }
    kinds
}

fn is_part_cell(kind: CellKind) -> bool {
    let is_free = kind == ContextSlot::Free;
    let is_reserve = kind == ContextSlot::Reserve;
    !is_free && !is_reserve
}

fn filled_count_of(kinds: &[CellKind]) -> usize {
    let filled = kinds.iter().filter(|kind| is_part_cell(**kind));
    filled.count()
}

/// The history after a render that shows `filled` cells.
fn next_history_of(last: Option<FillHistory>, filled: usize) -> FillHistory {
    let Some(last) = last else {
        return FillHistory {
            filled,
            previous: filled,
        };
    };
    if last.filled == filled {
        return last;
    }
    FillHistory {
        filled,
        previous: last.filled,
    }
}

/// The new cells light one after the other, in order.
fn delay_of(index: usize, history: FillHistory, is_staggered: bool) -> usize {
    if !is_staggered {
        return 0;
    }
    let is_new = index >= history.previous;
    let is_filled = index < history.filled;
    if is_new && is_filled {
        let order = index - history.previous;
        return order * FILL_STAGGER_MS;
    }
    0
}

fn is_dimmed_cell(kind: CellKind, active_kind: Option<CellKind>) -> bool {
    let Some(active_kind) = active_kind else {
        return false;
    };
    kind != active_kind
}

fn legend_of(budget: &ContextBudget) -> Vec<LegendEntry> {
    let mut entries = Vec::new();
    for part in &budget.parts {
        if part.tokens > 0.0 {
            entries.push(LegendEntry {
                kind: ContextSlot::Part(part.id),
                label: part.label,
                tokens: part.tokens,
            });
        }
    }
    let free = free_tokens_of(budget);
    entries.push(LegendEntry {
        kind: ContextSlot::Free,
        label: "Free",
        tokens: free,
    });
    entries.push(LegendEntry {
        kind: ContextSlot::Reserve,
        label: "Held for the answer",
        tokens: budget.reserve,
    });
    entries
}

fn spoken_field_of(budget: &ContextBudget) -> String {
    let used = used_tokens_of(budget);
    let used_text = format_tokens(used);
    let limit_text = format_tokens(budget.limit);
    format!("{used_text} of {limit_text} tokens used, one cell per thousand")
}

fn cell_color_of(kind: CellKind, is_dimmed: bool) -> String {
    if is_dimmed {
        return dimmed_cell_style_of(kind);
    }
    cell_style_of(kind)
}

fn cell_look_of(
    kind: CellKind,
    index: usize,
    history: FillHistory,
    is_staggered: bool,
    is_dimmed: bool,
) -> String {
    let delay = delay_of(index, history, is_staggered);
    let color = cell_color_of(kind, is_dimmed);
    format!("{color};transition-delay:{delay}ms")
}

fn lit_row_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "bg-foreground/[0.03]";
    }
    ""
}

fn bar_style_of(tokens: f64, max_tokens: f64) -> String {
    let share = tokens / max_tokens;
    let height = MIN_BAR_PERCENT.max(share * 100.0);
    let height_text = number_text(height);
    format!("height:{height_text}%")
}

fn max_tokens_of(turns: &[ContextItem]) -> f64 {
    let mut max = 1.0;
    for turn in turns {
        max = f64::max(max, turn.tokens);
    }
    max
}

fn turn_fill_of(index: usize, last_index: usize, folded_turns: usize) -> &'static str {
    if index < folded_turns {
        return "bg-chart-4";
    }
    if index == last_index {
        return "bg-chart-1";
    }
    "bg-foreground/20"
}

fn last_index_of(turns: &[ContextItem]) -> usize {
    turns.len().saturating_sub(1)
}

/// What a person points at comes first, then what they pinned, then what
/// was lit from outside.
fn active_kind_of(
    preview: Option<CellKind>,
    pinned: Option<CellKind>,
    spotlight: Option<CellKind>,
) -> Option<CellKind> {
    if preview.is_some() {
        return preview;
    }
    if pinned.is_some() {
        return pinned;
    }
    spotlight
}

/// A second press on the pinned part lets it go.
fn toggled_pin_of(current: Option<CellKind>, kind: CellKind) -> Option<CellKind> {
    if current == Some(kind) {
        return None;
    }
    Some(kind)
}

fn folded_turns_of(compaction: Option<Compaction>) -> usize {
    compaction.map_or(0, |compaction| compaction.folded_turns)
}

fn spot(after: f64, slot: Option<ContextSlot>) -> ContextStep {
    let step = SessionStep::new(after, ContextAction::Spotlight(slot));
    step.by(StepBy::Demo)
}

/// The demonstration points at each part in turn before the conversation
/// goes on.
fn session_config() -> ContextSessionConfig {
    let mut script = vec![
        spot(1200.0, Some(ContextSlot::Part(ContextPartId::System))),
        spot(650.0, Some(ContextSlot::Part(ContextPartId::Tools))),
        spot(650.0, Some(ContextSlot::Part(ContextPartId::Files))),
        spot(650.0, Some(ContextSlot::Part(ContextPartId::Conversation))),
        spot(650.0, Some(ContextSlot::Free)),
        spot(900.0, None),
    ];
    script.extend(filling_script());
    SessionConfig {
        script,
        ..filling_session()
    }
}

/// A part lit by the demonstration lets go the moment a person takes over.
fn spotlight_of(is_autoplaying: bool, spotlight: Option<ContextSlot>) -> Option<ContextSlot> {
    if is_autoplaying {
        return spotlight;
    }
    None
}

/// Keeps where the fill stood across renders, so the cells that just
/// filled light one after the other.
fn use_fill_history(filled: usize) -> FillHistory {
    let mut kept = use_hook(|| CopyValue::new(next_history_of(None, filled)));
    let last = *kept.peek();
    let history = next_history_of(Some(last), filled);
    kept.set(history);
    history
}

/// The context as a field of cells, one per thousand tokens. Cells that
/// fill light one after the other, and the cells of the part pointed at
/// stay lit while the others step back.
#[component]
fn CellField(budget: ContextBudget, active_kind: Option<CellKind>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let kinds = cell_kinds_of(&budget);
    let filled = filled_count_of(&kinds);
    let history = use_fill_history(filled);
    let is_staggered = !should_reduce_motion();
    let spoken = spoken_field_of(&budget);
    rsx! {
        div {
            role: "img",
            "aria-label": spoken,
            class: "grid grid-cols-20 gap-0.5",
            for (index, kind) in kinds.into_iter().enumerate() {
                span {
                    key: "{index}",
                    class: CELL_CLASS,
                    style: cell_look_of(kind, index, history, is_staggered, is_dimmed_cell(kind, active_kind)),
                }
            }
        }
    }
}

/// A part of the legend: pointing at it lights its cells, pressing it pins
/// them.
#[component]
fn LegendButton(
    entry: LegendEntry,
    is_pinned: bool,
    /// Its cells are the ones lit now, whoever pointed at them.
    is_lit: bool,
    on_preview: EventHandler<Option<CellKind>>,
    on_toggle_pin: EventHandler<CellKind>,
) -> Element {
    let kind = entry.kind;
    let classes = cn(&[LEGEND_BUTTON, lit_row_of(is_lit)]);
    let swatch = cell_style_of(kind);
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{is_pinned}",
            onpointerenter: move |_| on_preview.call(Some(kind)),
            onpointerleave: move |_| on_preview.call(None),
            onfocus: move |_| on_preview.call(Some(kind)),
            onblur: move |_| on_preview.call(None),
            onclick: move |_| on_toggle_pin.call(kind),
            class: classes,
            span {
                "aria-hidden": "true",
                class: "size-2.5 shrink-0 rounded-[3px]",
                style: swatch,
            }
            span { class: "min-w-0 flex-1 truncate", "{entry.label}" }
            TokenCount { tokens: entry.tokens, class: "text-muted-foreground" }
        }
    }
}

/// The tokens each turn added, as bars, with a table for screen readers.
#[component]
fn TurnSparkline(turns: Vec<ContextItem>, folded_turns: usize) -> Element {
    let max_tokens = max_tokens_of(&turns);
    let last_index = last_index_of(&turns);
    let count_text = turn_count_of(turns.len());
    rsx! {
        div { class: "flex flex-col gap-1.5",
            div { class: "flex items-baseline justify-between gap-3 text-xs",
                span { class: "text-muted-foreground", "Tokens added per turn" }
                span { class: "text-muted-foreground tabular-nums", "{count_text}" }
            }
            div { "aria-hidden": "true", class: "flex h-8 items-end gap-0.5",
                for (index, turn) in turns.iter().enumerate() {
                    span {
                        key: "{turn.id}",
                        class: cn(&[TURN_BAR, turn_fill_of(index, last_index, folded_turns)]),
                        style: bar_style_of(turn.tokens, max_tokens),
                    }
                }
            }
            div { class: "sr-only",
                table {
                    caption { "Tokens added per turn" }
                    tbody {
                        for turn in turns.iter() {
                            tr { key: "{turn.id}",
                                th { scope: "row", "{turn.label}" }
                                td { {format_tokens(turn.tokens)} }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The context as a field of cells, its legend and the tokens each turn
/// added, with Compact near the limit.
#[component]
fn ContextCells(
    budget: ContextBudget,
    turns: Vec<ContextItem>,
    compaction: Option<Compaction>,
    can_compact: bool,
    compact_status: CompactStatus,
    on_compact: EventHandler<()>,
    /// Lights the cells of one part from outside, for a demonstration or a
    /// control beside the field.
    spotlight: Option<ContextSlot>,
    is_compact_pressed: bool,
) -> Element {
    let mut preview_kind = use_signal(|| None::<CellKind>);
    let mut pinned_kind = use_signal(|| None::<CellKind>);
    let title_id = use_id();
    let legend = legend_of(&budget);
    let pinned = pinned_kind();
    let active_kind = active_kind_of(preview_kind(), pinned, spotlight);
    let folded_turns = folded_turns_of(compaction);
    rsx! {
        section {
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border @container flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            ContextHeader { budget: budget.clone(), title_id: title_id.clone() }
            CellField { budget: budget.clone(), active_kind }
            ul {
                "aria-label": "Parts of the context, point at one to light its cells",
                class: "-mx-2 grid grid-cols-1 gap-x-3 @md:grid-cols-2",
                for entry in legend {
                    li { key: "{entry.kind.key()}",
                        LegendButton {
                            is_pinned: pinned == Some(entry.kind),
                            is_lit: active_kind == Some(entry.kind),
                            entry,
                            on_preview: move |kind: Option<CellKind>| preview_kind.set(kind),
                            on_toggle_pin: move |kind: CellKind| pinned_kind.set(toggled_pin_of(pinned, kind)),
                        }
                    }
                }
            }
            TurnSparkline { turns, folded_turns }
            CompactOffer {
                budget,
                can_compact,
                compact_status,
                compaction,
                on_compact,
                is_pressed: is_compact_pressed,
            }
        }
    }
}

/// The context as a field of cells, one per thousand tokens, filling in
/// order as turns arrive and lighting up part by part.
#[component]
pub fn Run06() -> Element {
    let demo = use_context_session(session_config());
    let session = demo.session;
    let state = demo.state();
    let budget = demo.budget();
    let is_autoplaying = session.is_autoplaying();
    let level = level_of(&budget);
    let announcement = context_announcement_of(level, level.word(), state.compaction);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let is_compact_pressed = session.pressed() == Some("compact");
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[42.5rem] w-full max-w-[28rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                ContextCells {
                    budget,
                    turns: demo.turns(),
                    compaction: state.compaction,
                    can_compact: demo.can_compact(),
                    compact_status: state.compact_status,
                    on_compact: move |_: ()| demo.compact(),
                    spotlight: spotlight_of(is_autoplaying, state.spotlight),
                    is_compact_pressed,
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: demo.can_replay(),
                    on_replay: move |_: ()| demo.replay(),
                    label: "Replay the conversation",
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
