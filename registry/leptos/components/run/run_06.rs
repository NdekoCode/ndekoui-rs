use leptos::prelude::*;
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::agent_run::format_tokens;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::compact_offer::{CompactOffer, context_announcement_of};
use super::parts::context::{
    Compaction, ContextBudget, ContextItem, ContextPartId, ContextSlot, free_tokens_of, level_of,
    reserve_style, turn_count_of, used_tokens_of,
};
use super::parts::context_header::ContextHeader;
use super::parts::token_count::TokenCount;
use super::parts::use_context_demo::{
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

fn tokens_in(legend: &[LegendEntry], kind: CellKind) -> f64 {
    let entry = legend.iter().find(|entry| entry.kind == kind);
    entry.map_or(0.0, |entry| entry.tokens)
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

/// The context as a field of cells, one per thousand tokens. Cells that
/// fill light one after the other, and the cells of the part pointed at
/// stay lit while the others step back.
#[component]
fn CellField(
    budget: Signal<ContextBudget>,
    active_kind: Signal<Option<CellKind>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let kinds = Memo::new(move |_| budget.with(cell_kinds_of));
    let filled = Memo::new(move |_| kinds.with(|kinds| filled_count_of(kinds)));
    let history = Memo::new(move |last: Option<&FillHistory>| {
        let last = last.copied();
        next_history_of(last, filled.get())
    });
    let spoken = move || budget.with(spoken_field_of);
    let total = budget.with_untracked(|budget| cell_count_of(budget.limit));
    let cells = move || {
        let spans = (0..total).map(|index| {
            let style = move || {
                let kind = kinds.with(|kinds| kinds.get(index).copied())?;
                let is_dimmed = is_dimmed_cell(kind, active_kind.get());
                let is_staggered = !should_reduce_motion.get();
                let look = cell_look_of(kind, index, history.get(), is_staggered, is_dimmed);
                Some(look)
            };
            view! { <span class=CELL_CLASS style=style></span> }
        });
        spans.collect_view()
    };
    view! {
        <div role="img" aria-label=spoken class="grid grid-cols-20 gap-0.5">
            {cells}
        </div>
    }
}

/// A part of the legend: pointing at it lights its cells, pressing it pins
/// them.
#[component]
fn LegendButton(
    kind: CellKind,
    label: &'static str,
    tokens: Signal<f64>,
    is_pinned: Signal<bool>,
    /// Its cells are the ones lit now, whoever pointed at them.
    is_lit: Signal<bool>,
    on_preview: Callback<Option<CellKind>>,
    on_toggle_pin: Callback<CellKind>,
) -> impl IntoView {
    let classes = move || cn(&[LEGEND_BUTTON, lit_row_of(is_lit.get())]);
    let pressed = move || is_pinned.get().to_string();
    let swatch = cell_style_of(kind);
    view! {
        <button
            type="button"
            aria-pressed=pressed
            on:pointerenter=move |_| on_preview.run(Some(kind))
            on:pointerleave=move |_| on_preview.run(None)
            on:focus=move |_| on_preview.run(Some(kind))
            on:blur=move |_| on_preview.run(None)
            on:click=move |_| on_toggle_pin.run(kind)
            class=classes
        >
            <span aria-hidden="true" class="size-2.5 shrink-0 rounded-[3px]" style=swatch></span>
            <span class="min-w-0 flex-1 truncate">{label}</span>
            <TokenCount tokens=tokens class="text-muted-foreground" />
        </button>
    }
}

/// A bar of the sparkline: the tokens one turn added.
#[component]
fn TurnBar(
    index: usize,
    tokens: f64,
    turns: Signal<Vec<ContextItem>>,
    folded_turns: Signal<usize>,
    max_tokens: Memo<f64>,
) -> impl IntoView {
    let classes = move || {
        let last_index = turns.with(|turns| last_index_of(turns));
        let fill = turn_fill_of(index, last_index, folded_turns.get());
        cn(&[TURN_BAR, fill])
    };
    let style = move || bar_style_of(tokens, max_tokens.get());
    view! { <span class=classes style=style></span> }
}

/// The tokens each turn added, as bars, with a table for screen readers.
#[component]
fn TurnSparkline(turns: Signal<Vec<ContextItem>>, folded_turns: Signal<usize>) -> impl IntoView {
    let max_tokens = Memo::new(move |_| turns.with(|turns| max_tokens_of(turns)));
    let count_text = move || turns.with(|turns| turn_count_of(turns.len()));
    let indexed = move || {
        let pairs = turns.get().into_iter().enumerate();
        pairs.collect::<Vec<_>>()
    };
    view! {
        <div class="flex flex-col gap-1.5">
            <div class="flex items-baseline justify-between gap-3 text-xs">
                <span class="text-muted-foreground">"Tokens added per turn"</span>
                <span class="text-muted-foreground tabular-nums">{count_text}</span>
            </div>
            <div aria-hidden="true" class="flex h-8 items-end gap-0.5">
                <For each=indexed key=|pair| pair.1.id.clone() let:pair>
                    <TurnBar
                        index=pair.0
                        tokens=pair.1.tokens
                        turns=turns
                        folded_turns=folded_turns
                        max_tokens=max_tokens
                    />
                </For>
            </div>
            <div class="sr-only">
                <table>
                    <caption>"Tokens added per turn"</caption>
                    <tbody>
                        <For each=move || turns.get() key=|turn| turn.id.clone() let:turn>
                            <tr>
                                <th scope="row">{turn.label}</th>
                                <td>{format_tokens(turn.tokens)}</td>
                            </tr>
                        </For>
                    </tbody>
                </table>
            </div>
        </div>
    }
}

/// The context as a field of cells, its legend and the tokens each turn
/// added, with Compact near the limit.
#[component]
fn ContextCells(
    budget: Signal<ContextBudget>,
    turns: Signal<Vec<ContextItem>>,
    compaction: Signal<Option<Compaction>>,
    can_compact: Signal<bool>,
    compact_status: Signal<CompactStatus>,
    on_compact: Callback<()>,
    /// Lights the cells of one part from outside, for a demonstration or a
    /// control beside the field.
    spotlight: Signal<Option<ContextSlot>>,
    is_compact_pressed: Signal<bool>,
) -> impl IntoView {
    let preview_kind = RwSignal::new(None::<CellKind>);
    let pinned_kind = RwSignal::new(None::<CellKind>);
    let title_id = use_id();
    let legend = Memo::new(move |_| budget.with(legend_of));
    let active_kind = Signal::derive(move || {
        active_kind_of(preview_kind.get(), pinned_kind.get(), spotlight.get())
    });
    let folded_turns = Signal::derive(move || folded_turns_of(compaction.get()));
    let set_preview = Callback::new(move |kind: Option<CellKind>| preview_kind.set(kind));
    let toggle_pin = Callback::new(move |kind: CellKind| {
        let current = pinned_kind.get_untracked();
        pinned_kind.set(toggled_pin_of(current, kind));
    });
    let labelled_by = title_id.clone();
    view! {
        <section
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border @container flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <ContextHeader budget=budget title_id=title_id />
            <CellField budget=budget active_kind=active_kind />
            <ul
                aria-label="Parts of the context, point at one to light its cells"
                class="-mx-2 grid grid-cols-1 gap-x-3 @md:grid-cols-2"
            >
                <For each=move || legend.get() key=|entry| entry.kind let:entry>
                    <li>
                        <LegendButton
                            kind=entry.kind
                            label=entry.label
                            tokens=Signal::derive(move || legend.with(|all| tokens_in(all, entry.kind)))
                            is_pinned=Signal::derive(move || pinned_kind.get() == Some(entry.kind))
                            is_lit=Signal::derive(move || active_kind.get() == Some(entry.kind))
                            on_preview=set_preview
                            on_toggle_pin=toggle_pin
                        />
                    </li>
                </For>
            </ul>
            <TurnSparkline turns=turns folded_turns=folded_turns />
            <CompactOffer
                budget=budget
                can_compact=can_compact
                compact_status=compact_status
                compaction=compaction
                on_compact=on_compact
                is_pressed=is_compact_pressed
            />
        </section>
    }
}

/// The context as a field of cells, one per thousand tokens, filling in
/// order as turns arrive and lighting up part by part.
#[component]
pub fn Run06() -> impl IntoView {
    let demo = use_context_session(session_config());
    let session = demo.session;
    let budget = Signal::from(demo.budget);
    let is_autoplaying = session.is_autoplaying;
    let pressed = session.pressed;
    let can_replay = Signal::derive(move || demo.can_replay());
    let turns = Signal::derive(move || demo.turns());
    let compaction = Signal::derive(move || demo.compaction());
    let compact_status = Signal::derive(move || demo.compact_status());
    let can_compact = Signal::from(demo.can_compact);
    let spotlight = Signal::derive(move || spotlight_of(is_autoplaying.get(), demo.spotlight()));
    let is_compact_pressed = Signal::derive(move || pressed.get() == Some("compact"));
    let spoken = Signal::derive(move || {
        let level = budget.with(level_of);
        let announcement = context_announcement_of(level, level.word(), compaction.get());
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let compact = Callback::new(move |()| demo.compact());
    let replay = Callback::new(move |()| demo.replay());
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[42.5rem] w-full max-w-[28rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <ContextCells
                    budget=budget
                    turns=turns
                    compaction=compaction
                    can_compact=can_compact
                    compact_status=compact_status
                    on_compact=compact
                    spotlight=spotlight
                    is_compact_pressed=is_compact_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=replay label="Replay the conversation" />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}
