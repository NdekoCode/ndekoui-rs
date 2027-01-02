use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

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

type CellKind = ContextSlot;

#[derive(Clone, Copy, Debug, PartialEq)]
struct LegendEntry {
    kind: CellKind,
    label: &'static str,
    tokens: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct FillHistory {
    filled: usize,
    previous: usize,
}

const TOKENS_PER_CELL: f64 = 1000.0;

const FILL_STAGGER_MS: usize = 14;

const FREE_FILL: &str = "color-mix(in oklab, var(--foreground) 6%, transparent)";

const DIMMED_SHARE: f32 = 0.25;

const DIMMED_OPACITY: f64 = 0.25;

fn cell_look() -> Look {
    Look::new().aspect_square().rounded(px(3.0)).transition(
        Moves::COLORS | Moves::OPACITY,
        300,
        Curve::OutStrong,
    )
}

fn legend_button_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn turn_bar_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .origin(0.5, 1.0)
        .rounded_t(px(2.0))
        .transition(Moves::COLORS | Moves::MOVE, 300, Curve::OutStrong)
        .starting(|look| look.scale_y(0.0))
}

const MIN_BAR_PERCENT: f64 = 8.0;

fn fill_of(kind: CellKind) -> Option<&'static str> {
    match kind {
        ContextSlot::Part(id) => Some(id.fill()),
        ContextSlot::Free => Some(FREE_FILL),
        ContextSlot::Reserve => None,
    }
}

fn cell_style_of(kind: CellKind) -> Look {
    let Some(fill) = fill_of(kind) else {
        let look = reserve_style();
        return cn([look, Look::new().opacity(1.0)]);
    };
    Look::new().bg(css_color(fill)).opacity(1.0)
}

fn dimmed_cell_style_of(kind: CellKind) -> Look {
    let Some(fill) = fill_of(kind) else {
        let look = reserve_style();
        return cn([look, Look::new().opacity(DIMMED_OPACITY as f32)]);
    };
    Look::new().bg(css_color(fill).opacity(DIMMED_SHARE))
}

fn cell_count_of(tokens: f64) -> usize {
    let cells = (tokens / TOKENS_PER_CELL).round();
    cells as usize
}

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

fn cell_color_of(kind: CellKind, is_dimmed: bool) -> Look {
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
) -> Look {
    let delay = delay_of(index, history, is_staggered);
    let color = cell_color_of(kind, is_dimmed);
    cn([color, Look::new().transition_delay(delay as u64)])
}

fn lit_row_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().bg(theme().foreground.opacity(0.03));
    }
    Look::new()
}

fn bar_style_of(tokens: f64, max_tokens: f64) -> Look {
    let share = tokens / max_tokens;
    let height = MIN_BAR_PERCENT.max(share * 100.0);
    Look::new().h(relative((height / 100.0) as f32))
}

fn max_tokens_of(turns: &[ContextItem]) -> f64 {
    let mut max = 1.0;
    for turn in turns {
        max = f64::max(max, turn.tokens);
    }
    max
}

fn turn_fill_of(index: usize, last_index: usize, folded_turns: usize) -> Look {
    if index < folded_turns {
        return Look::new().bg(theme().chart_4);
    }
    if index == last_index {
        return Look::new().bg(theme().chart_1);
    }
    Look::new().bg(theme().foreground.opacity(0.2))
}

fn last_index_of(turns: &[ContextItem]) -> usize {
    turns.len().saturating_sub(1)
}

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

fn spotlight_of(is_autoplaying: bool, spotlight: Option<ContextSlot>) -> Option<ContextSlot> {
    if is_autoplaying {
        return spotlight;
    }
    None
}

#[track_caller]
fn use_fill_history(window: &mut Window, cx: &mut App, filled: usize) -> FillHistory {
    let kept = use_hook(window, cx, || CopyValue::new(next_history_of(None, filled)));
    let last = *kept.peek();
    let history = next_history_of(Some(last), filled);
    kept.set(history);
    history
}

struct CellField {
    key: Key,
    budget: ContextBudget,
    active_kind: Option<CellKind>,
}

component!(CellField);

impl CellField {
    #[track_caller]
    pub fn new(budget: ContextBudget) -> Self {
        Self {
            key: Key::here(),
            budget,
            active_kind: None,
        }
    }

    pub fn active_kind(mut self, active_kind: CellKind) -> Self {
        self.active_kind = Some(active_kind);
        self
    }
}

impl RenderOnce for CellField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            budget,
            active_kind,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let kinds = cell_kinds_of(&budget);
        let filled = filled_count_of(&kinds);
        let history = use_fill_history(window, cx, filled);
        let is_staggered = !should_reduce_motion();
        let spoken = spoken_field_of(&budget);
        div()
            .look(Look::new().grid().grid_cols(20).gap_0p5())
            .role(Role::Image)
            .aria_label(spoken)
            .children(kinds.into_iter().enumerate().map(|(index, kind)| {
                div().id(index).look(cn([
                    cell_look(),
                    cell_look_of(
                        kind,
                        index,
                        history,
                        is_staggered,
                        is_dimmed_cell(kind, active_kind),
                    ),
                ]))
            }))
    }
}

struct LegendButton {
    key: Key,
    entry: LegendEntry,
    is_pinned: bool,
    is_lit: bool,
    on_preview: EventHandler<Option<CellKind>>,
    on_toggle_pin: EventHandler<CellKind>,
}

component!(LegendButton);

impl LegendButton {
    #[track_caller]
    pub fn new(entry: LegendEntry) -> Self {
        Self {
            key: Key::here(),
            entry,
            is_pinned: false,
            is_lit: false,
            on_preview: Callback::new(|_| {}),
            on_toggle_pin: Callback::new(|_| {}),
        }
    }

    pub fn is_pinned(mut self, is_pinned: bool) -> Self {
        self.is_pinned = is_pinned;
        self
    }

    pub fn is_lit(mut self, is_lit: bool) -> Self {
        self.is_lit = is_lit;
        self
    }

    pub fn on_preview(mut self, on_preview: impl Fn(Option<CellKind>) + 'static) -> Self {
        self.on_preview = Callback::new(on_preview);
        self
    }

    pub fn on_toggle_pin(mut self, on_toggle_pin: impl Fn(CellKind) + 'static) -> Self {
        self.on_toggle_pin = Callback::new(on_toggle_pin);
        self
    }
}

impl RenderOnce for LegendButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            entry,
            is_pinned,
            is_lit,
            on_preview,
            on_toggle_pin,
            ..
        } = self;

        let kind = entry.kind;
        let looks = cn([legend_button_look(), lit_row_of(is_lit)]);
        let swatch = cell_style_of(kind);
        html::button()
            .look(looks)
            .aria_pressed(is_pinned)
            .on_pointer_enter({
                let kind = kind.clone();
                let on_preview = on_preview.clone();
                move |_| on_preview.call(Some(kind))
            })
            .on_pointer_leave({
                let on_preview = on_preview.clone();
                move |_| on_preview.call(None)
            })
            .on_focus({
                let kind = kind.clone();
                let on_preview = on_preview.clone();
                move |_| on_preview.call(Some(kind))
            })
            .on_blur(move |_| on_preview.call(None))
            .on_click(move |_| on_toggle_pin.call(kind))
            .child(
                div()
                    .look(cn([
                        Look::new().size_2p5().flex_shrink_0().rounded(px(3.0)),
                        swatch,
                    ]))
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(entry.label),
            )
            .child(
                TokenCount::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .tokens(entry.tokens),
            )
    }
}

struct TurnSparkline {
    key: Key,
    turns: Vec<ContextItem>,
    folded_turns: usize,
}

component!(TurnSparkline);

impl TurnSparkline {
    #[track_caller]
    pub fn new(turns: Vec<ContextItem>) -> Self {
        Self {
            key: Key::here(),
            turns,
            folded_turns: 0,
        }
    }

    pub fn folded_turns(mut self, folded_turns: usize) -> Self {
        self.folded_turns = folded_turns;
        self
    }
}

impl RenderOnce for TurnSparkline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            turns,
            folded_turns,
            ..
        } = self;

        let max_tokens = max_tokens_of(&turns);
        let last_index = last_index_of(&turns);
        let count_text = turn_count_of(turns.len());
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Tokens added per turn"),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground).tabular())
                            .child(count_text),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_8().items_end().gap_0p5())
                    .data("aria-hidden", true)
                    .children(turns.iter().enumerate().map(|(index, turn)| {
                        div().id(turn.id.clone()).look(cn([
                            cn([
                                turn_bar_look(),
                                turn_fill_of(index, last_index, folded_turns),
                            ]),
                            bar_style_of(turn.tokens, max_tokens),
                        ]))
                    })),
            )
            .child(
                div().look(Look::new().sr_only()).child(
                    html::table()
                        .child(html::caption().child("Tokens added per turn"))
                        .child(html::table_part().children(turns.iter().map(|turn| {
                            html::table_row()
                                .key(turn.id.clone())
                                .child(html::table_cell().child(turn.label.clone()))
                                .child(html::table_cell().child(format_tokens(turn.tokens)))
                        }))),
                ),
            )
    }
}

struct ContextCells {
    key: Key,
    budget: ContextBudget,
    turns: Vec<ContextItem>,
    compaction: Option<Compaction>,
    can_compact: bool,
    compact_status: CompactStatus,
    on_compact: EventHandler<()>,
    spotlight: Option<ContextSlot>,
    is_compact_pressed: bool,
}

component!(ContextCells);

impl ContextCells {
    #[track_caller]
    pub fn new(
        budget: ContextBudget,
        turns: Vec<ContextItem>,
        compact_status: CompactStatus,
    ) -> Self {
        Self {
            key: Key::here(),
            budget,
            turns,
            compaction: None,
            can_compact: false,
            compact_status,
            on_compact: Callback::new(|_| {}),
            spotlight: None,
            is_compact_pressed: false,
        }
    }

    pub fn compaction(mut self, compaction: Compaction) -> Self {
        self.compaction = Some(compaction);
        self
    }

    pub fn can_compact(mut self, can_compact: bool) -> Self {
        self.can_compact = can_compact;
        self
    }

    pub fn on_compact(mut self, on_compact: impl Fn(()) + 'static) -> Self {
        self.on_compact = Callback::new(on_compact);
        self
    }

    pub fn spotlight(mut self, spotlight: ContextSlot) -> Self {
        self.spotlight = Some(spotlight);
        self
    }

    pub fn is_compact_pressed(mut self, is_compact_pressed: bool) -> Self {
        self.is_compact_pressed = is_compact_pressed;
        self
    }
}

impl RenderOnce for ContextCells {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            budget,
            turns,
            compaction,
            can_compact,
            compact_status,
            on_compact,
            spotlight,
            is_compact_pressed,
            ..
        } = self;

        let preview_kind = use_signal(window, cx, || None::<CellKind>);
        let pinned_kind = use_signal(window, cx, || None::<CellKind>);
        let title_id = use_id(window, cx);
        let legend = legend_of(&budget);
        let pinned = pinned_kind();
        let active_kind = active_kind_of(preview_kind(), pinned, spotlight);
        let folded_turns = folded_turns_of(compaction);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .container()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(ContextHeader::new(budget.clone()).title_id(title_id.clone()))
            .child(
                CellField::new(budget.clone()).when_some(active_kind, |parent, active_kind| {
                    parent.active_kind(active_kind)
                }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_2()
                            .grid()
                            .grid_cols(1)
                            .gap_x_3()
                            .at_container(px(448.0), |look| look.grid_cols(2)),
                    )
                    .role(Role::List)
                    .aria_label("Parts of the context, point at one to light its cells")
                    .children(legend.into_iter().map(|entry| {
                        div().id(entry.kind.key()).child(
                            LegendButton::new(entry)
                                .is_pinned(pinned == Some(entry.kind))
                                .is_lit(active_kind == Some(entry.kind))
                                .on_preview({
                                    let preview_kind = preview_kind.clone();
                                    move |kind: Option<CellKind>| preview_kind.set(kind)
                                })
                                .on_toggle_pin({
                                    let pinned = pinned.clone();
                                    let pinned_kind = pinned_kind.clone();
                                    move |kind: CellKind| {
                                        pinned_kind.set(toggled_pin_of(pinned, kind))
                                    }
                                }),
                        )
                    })),
            )
            .child(TurnSparkline::new(turns).folded_turns(folded_turns))
            .child(
                CompactOffer::new(budget, compact_status)
                    .can_compact(can_compact)
                    .when_some(compaction, |parent, compaction| {
                        parent.compaction(compaction)
                    })
                    .on_compact(move |event| on_compact.call(event))
                    .is_pressed(is_compact_pressed),
            )
    }
}

pub struct Run06 {
    key: Key,
}

component!(Run06);
ndekoui_gpui::default_new!(Run06);

#[allow(dead_code)]
impl Run06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let demo = use_context_session(window, cx, session_config());
        let session = demo.session;
        let state = demo.state();
        let budget = demo.budget();
        let is_autoplaying = session.is_autoplaying();
        let level = level_of(&budget);
        let announcement = context_announcement_of(level, level.word(), state.compaction);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let is_compact_pressed = session.pressed() == Some("compact");
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(42.5))
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    ContextCells::new(budget, demo.turns(), state.compact_status)
                        .when_some(state.compaction, |parent, compaction| {
                            parent.compaction(compaction)
                        })
                        .can_compact(demo.can_compact())
                        .on_compact({
                            let demo = demo.clone();
                            move |_: ()| demo.compact()
                        })
                        .when_some(
                            spotlight_of(is_autoplaying, state.spotlight),
                            |parent, spotlight| parent.spotlight(spotlight),
                        )
                        .is_compact_pressed(is_compact_pressed),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(
                        ReplayButton::new()
                            .is_shown(demo.can_replay())
                            .on_replay(move |_: ()| demo.replay())
                            .label("Replay the conversation"),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}
