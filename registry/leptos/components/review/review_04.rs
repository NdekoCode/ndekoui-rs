use std::collections::HashMap;

use leptos::ev;
use leptos::html::{Div, Section};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{EventTarget, Node};
use ndekoui_leptos::icons::{CheckIcon, FileTextIcon, RotateCcwIcon, XIcon};
use ndekoui_leptos::json::JsonValue;
use ndekoui_leptos::motion::{
    CubicBezier, EASE_IN_OUT, PresenceItem, PresenceMode, PresenceMotion, PresenceRow, SizeAxis,
    Target, Transition, use_layout_slide, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_agent_run::RunScriptStep;
use crate::components::hooks::use_demo_run::{DemoRunOptions, use_demo_run};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    CallStatus, RunEvent, RunOutcome, RunSnapshot, ToolCall, ToolCallPatch,
};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::chip::Chip;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::keys::is_shortcut_key;
use super::parts::path_parts::path_parts_of;
use super::parts::use_container_width::use_container_width;

/// What happened to a line of a hunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HunkLineKind {
    Context,
    Removed,
    Added,
}

/// What the reader decided for a hunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HunkVerdict {
    Kept,
    Rejected,
}

/// One column of code with both line numbers, or the old and new versions
/// side by side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffLayout {
    Unified,
    Split,
}

/// A line of a hunk, with its number in each version that holds it.
#[derive(Clone, PartialEq, Eq)]
struct HunkLine {
    id: String,
    kind: HunkLineKind,
    text: String,
    old_number: Option<usize>,
    new_number: Option<usize>,
}

/// A hunk of the agent's change.
#[derive(Clone, PartialEq, Eq)]
struct ReviewHunk {
    id: &'static str,
    header: String,
    lines: Vec<HunkLine>,
}

/// Which numbers a placed line shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Both,
    Old,
    New,
}

/// A line placed in the grid of a hunk.
#[derive(Clone, PartialEq, Eq)]
struct Placement {
    key: String,
    line: HunkLine,
    row: usize,
    column: usize,
    side: Side,
}

/// A hunk as written in a diff: each line starts with its sign, a space for
/// context, a minus or a plus.
struct HunkSource {
    id: &'static str,
    old_start: usize,
    new_start: usize,
    lines: &'static [&'static str],
}

/// A hunk the agent has started writing, with how many of its lines show.
#[derive(Clone, PartialEq, Eq)]
struct StreamedHunk {
    hunk: ReviewHunk,
    shown_lines: usize,
    is_streaming: bool,
}

/// The hunk nodes the keys move the focus to.
type HunkNodes = StoredValue<Vec<(&'static str, NodeRef<Section>)>>;

/// Under this width of the piece, two columns of code would not fit, so the
/// split folds back to unified.
const SPLIT_MIN_WIDTH: f64 = 640.0;

const NUMBER_CELL: &str =
    "text-muted-foreground/70 w-8 shrink-0 pe-1.5 text-end tabular-nums select-none";

const UNIFIED: &str = "unified";

const SPLIT: &str = "split";

const FILE_PATH: &str = "src/billing/pallet-fee.ts";

const LINE_MS: u64 = 70;

const HUNK_GAP_MS: u64 = 260;

const APPLYING_MS: u64 = 900;

const STAMP_TRANSITION: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const STAMP_FADE_TRANSITION: Transition = Transition::tween(0.12, EASE_IN_OUT);

const CELL_EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

const HUNK_TRANSITION: Transition = Transition::tween(0.2, EASE_IN_OUT);

const LAYOUT_SPRING: Transition = Transition::spring(0.4, 0.0);

const OPACITY_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const STAMP_IN: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(1.12),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.96),
        ..Target::NONE
    },
    transition: STAMP_TRANSITION,
    delay: 0.0,
    exit_transition: STAMP_TRANSITION,
    exit_delay: 0.0,
};

const STAMP_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: STAMP_FADE_TRANSITION,
    delay: 0.0,
    exit_transition: STAMP_FADE_TRANSITION,
    exit_delay: 0.0,
};

const HUNK_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: HUNK_TRANSITION,
    delay: 0.0,
    exit_transition: HUNK_TRANSITION,
    exit_delay: 0.0,
};

const LAYOUT_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: OPACITY_DEFAULT,
    delay: 0.0,
    exit_transition: OPACITY_DEFAULT,
    exit_delay: 0.0,
};

const SOURCES: [HunkSource; 4] = [
    HunkSource {
        id: "imports",
        old_start: 1,
        new_start: 1,
        lines: &[
            " import { money } from '../money';",
            "-import { tierFor } from './tiers';",
            "+import { FLAT_FROM_PALLETS, tierFor } from './tiers';",
            " import type { Order } from './types';",
        ],
    },
    HunkSource {
        id: "constants",
        old_start: 8,
        new_start: 8,
        lines: &[
            " export const TIER_RATES = [15.9, 15.2, 14.6];",
            "+export const FLAT_FEE_EUR = 18.4;",
            "+export const FLAT_FEE_START = '2026-10-01';",
            " ",
        ],
    },
    HunkSource {
        id: "fee",
        old_start: 14,
        new_start: 16,
        lines: &[
            " export function palletFee(order: Order) {",
            "+  if (isFlatOrder(order)) {",
            "+    return money(order.pallets * FLAT_FEE_EUR);",
            "+  }",
            "   const tier = tierFor(order.pallets);",
            "-  return money(order.pallets * TIER_RATES[tier]);",
            "+  const rate = TIER_RATES[tier];",
            "+  return money(order.pallets * rate);",
            " }",
        ],
    },
    HunkSource {
        id: "legacy",
        old_start: 18,
        new_start: 24,
        lines: &[
            " ",
            "-/** @deprecated Use palletFee. */",
            "-export const legacyPalletFee = palletFee;",
            "+function isFlatOrder(order: Order) {",
            "+  const isBulk = order.pallets >= FLAT_FROM_PALLETS;",
            "+  const isAfterStart = order.date >= FLAT_FEE_START;",
            "+  return isBulk && isAfterStart;",
            "+}",
        ],
    },
];

fn line_tone_of(kind: HunkLineKind) -> &'static str {
    match kind {
        HunkLineKind::Context => "",
        HunkLineKind::Removed => "bg-destructive/10",
        HunkLineKind::Added => "bg-success/10",
    }
}

fn sign_of(kind: HunkLineKind) -> &'static str {
    match kind {
        HunkLineKind::Context => " ",
        HunkLineKind::Removed => "−",
        HunkLineKind::Added => "+",
    }
}

fn sign_tone_of(kind: HunkLineKind) -> &'static str {
    match kind {
        HunkLineKind::Context => "text-muted-foreground",
        HunkLineKind::Removed => "text-destructive-ink",
        HunkLineKind::Added => "text-success-foreground",
    }
}

/// What screen readers hear before a changed line; nothing for context.
fn spoken_kind_of(kind: HunkLineKind) -> Option<&'static str> {
    match kind {
        HunkLineKind::Context => None,
        HunkLineKind::Removed => Some("Removed: "),
        HunkLineKind::Added => Some("Added: "),
    }
}

fn verdict_word_of(verdict: HunkVerdict) -> &'static str {
    match verdict {
        HunkVerdict::Kept => "Kept",
        HunkVerdict::Rejected => "Rejected",
    }
}

fn verdict_color_of(verdict: HunkVerdict) -> &'static str {
    match verdict {
        HunkVerdict::Kept => "var(--success)",
        HunkVerdict::Rejected => "var(--destructive)",
    }
}

fn verdict_past_of(verdict: HunkVerdict) -> &'static str {
    match verdict {
        HunkVerdict::Kept => "kept",
        HunkVerdict::Rejected => "rejected",
    }
}

fn layout_key_of(layout: DiffLayout) -> &'static str {
    match layout {
        DiffLayout::Unified => UNIFIED,
        DiffLayout::Split => SPLIT,
    }
}

fn layout_from(value: &str) -> DiffLayout {
    if value == SPLIT {
        return DiffLayout::Split;
    }
    DiffLayout::Unified
}

/// A text to draw, or none when it is empty, as React draws nothing then.
fn text_of(text: &str) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text.to_string())
}

fn placement_of(line: &HunkLine, key: String, row: usize, column: usize, side: Side) -> Placement {
    Placement {
        key,
        line: line.clone(),
        row,
        column,
        side,
    }
}

fn unified_placements_of(lines: &[HunkLine]) -> Vec<Placement> {
    let placed = lines
        .iter()
        .enumerate()
        .map(|(index, line)| placement_of(line, line.id.clone(), index + 1, 1, Side::Both));
    placed.collect()
}

/// Places the pending change from `row`: removed lines on the left, the
/// added lines facing them on the right. Returns the next free row.
fn flush(
    placements: &mut Vec<Placement>,
    row: usize,
    removed: &mut Vec<HunkLine>,
    added: &mut Vec<HunkLine>,
) -> usize {
    let height = removed.len().max(added.len());
    for (index, line) in removed.iter().enumerate() {
        placements.push(placement_of(
            line,
            line.id.clone(),
            row + index,
            1,
            Side::Old,
        ));
    }
    for (index, line) in added.iter().enumerate() {
        placements.push(placement_of(
            line,
            line.id.clone(),
            row + index,
            2,
            Side::New,
        ));
    }
    removed.clear();
    added.clear();
    row + height
}

/// Context sits on both sides; each run of removed lines faces the added
/// lines that replace it.
fn split_placements_of(lines: &[HunkLine]) -> Vec<Placement> {
    let mut placements = Vec::new();
    let mut row = 1;
    let mut removed = Vec::new();
    let mut added = Vec::new();
    for line in lines {
        if line.kind == HunkLineKind::Context {
            row = flush(&mut placements, row, &mut removed, &mut added);
            let copy_key = format!("{}-copy", line.id);
            placements.push(placement_of(line, line.id.clone(), row, 1, Side::Old));
            placements.push(placement_of(line, copy_key, row, 2, Side::New));
            row += 1;
            continue;
        }
        if line.kind == HunkLineKind::Removed {
            let starts_new_change = !added.is_empty();
            if starts_new_change {
                row = flush(&mut placements, row, &mut removed, &mut added);
            }
            removed.push(line.clone());
            continue;
        }
        added.push(line.clone());
    }
    flush(&mut placements, row, &mut removed, &mut added);
    placements
}

fn placements_of(lines: &[HunkLine], layout: DiffLayout) -> Vec<Placement> {
    if layout == DiffLayout::Split {
        return split_placements_of(lines);
    }
    unified_placements_of(lines)
}

fn grid_columns_of(layout: DiffLayout) -> &'static str {
    if layout == DiffLayout::Split {
        return "grid-cols-[repeat(2,minmax(max-content,1fr))]";
    }
    "grid-cols-[minmax(max-content,1fr)]"
}

fn side_number_of(placement: &Placement) -> Option<usize> {
    if placement.side == Side::New {
        return placement.line.new_number;
    }
    placement.line.old_number
}

fn stamp_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STAMP_FADE;
    }
    STAMP_IN
}

fn layout_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    LAYOUT_SPRING
}

/// A line fades in and out, sliding to its new cell with the layout.
fn cell_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    PresenceMotion {
        initial: FADED,
        animate: SHOWN,
        exit: FADED,
        transition: layout_transition_of(should_reduce_motion),
        delay: 0.0,
        exit_transition: CELL_EXIT,
        exit_delay: 0.0,
    }
}

fn cell_style_of(placement: &Placement, look: &str) -> String {
    let row = placement.row;
    let column = placement.column;
    format!("grid-row:{row};grid-column:{column};{look}")
}

fn hunk_label_of(
    header: &str,
    position: usize,
    total: usize,
    verdict: Option<HunkVerdict>,
) -> String {
    let base = format!("Hunk {position} of {total}, {header}");
    let Some(verdict) = verdict else {
        return base;
    };
    let word = verdict_word_of(verdict);
    format!("{base}, {word}")
}

fn surface_of(is_current: bool) -> &'static str {
    if is_current {
        return "bg-foreground/[0.035] dark:bg-foreground/[0.05]";
    }
    "bg-foreground/[0.02] dark:bg-foreground/[0.03]"
}

fn kind_of_sign(sign: char) -> HunkLineKind {
    match sign {
        '-' => HunkLineKind::Removed,
        '+' => HunkLineKind::Added,
        _ => HunkLineKind::Context,
    }
}

fn hunk_of(source: &HunkSource) -> ReviewHunk {
    let mut old_number = source.old_start;
    let mut new_number = source.new_start;
    let mut old_count = 0;
    let mut new_count = 0;
    let mut lines = Vec::new();
    for (index, raw) in source.lines.iter().enumerate() {
        let sign = raw.chars().next().unwrap_or(' ');
        let kind = kind_of_sign(sign);
        let text = raw[sign.len_utf8()..].to_string();
        let id = format!("{}-{index}", source.id);
        let has_old = kind != HunkLineKind::Added;
        let has_new = kind != HunkLineKind::Removed;
        let line = HunkLine {
            id,
            kind,
            text,
            old_number: has_old.then_some(old_number),
            new_number: has_new.then_some(new_number),
        };
        lines.push(line);
        if has_old {
            old_number += 1;
            old_count += 1;
        }
        if has_new {
            new_number += 1;
            new_count += 1;
        }
    }
    let old_start = source.old_start;
    let new_start = source.new_start;
    let header = format!("@@ -{old_start},{old_count} +{new_start},{new_count} @@");
    ReviewHunk {
        id: source.id,
        header,
        lines,
    }
}

fn review_hunks() -> Vec<ReviewHunk> {
    SOURCES.iter().map(hunk_of).collect()
}

/// How many lines the hunks add and remove.
fn totals_of(hunks: &[ReviewHunk]) -> (usize, usize) {
    let mut additions = 0;
    let mut deletions = 0;
    for hunk in hunks {
        for line in &hunk.lines {
            if line.kind == HunkLineKind::Added {
                additions += 1;
            }
            if line.kind == HunkLineKind::Removed {
                deletions += 1;
            }
        }
    }
    (additions, deletions)
}

fn lines_output_of(lines: usize) -> JsonValue {
    let count = lines as f64;
    JsonValue::object([("lines", JsonValue::from(count))])
}

fn step(after: u64, event: RunEvent) -> RunScriptStep {
    RunScriptStep { after, event }
}

fn start_of(hunk: &ReviewHunk) -> RunEvent {
    let call = ToolCall {
        id: hunk.id.to_string(),
        tool: "edit_file".to_string(),
        label: hunk.header.clone(),
        status: CallStatus::Running,
        output: Some(lines_output_of(0)),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn update_of(hunk: &ReviewHunk, patch: ToolCallPatch) -> RunEvent {
    RunEvent::CallUpdated {
        id: hunk.id.to_string(),
        patch,
    }
}

fn script_of(hunks: &[ReviewHunk]) -> Vec<RunScriptStep> {
    let mut steps = vec![step(400, RunEvent::RunStarted { title: None })];
    for hunk in hunks {
        steps.push(step(HUNK_GAP_MS, start_of(hunk)));
        for shown in 1..=hunk.lines.len() {
            let patch = ToolCallPatch {
                output: Some(lines_output_of(shown)),
                ..ToolCallPatch::default()
            };
            steps.push(step(LINE_MS, update_of(hunk, patch)));
        }
        let done = ToolCallPatch {
            status: Some(CallStatus::Done),
            ..ToolCallPatch::default()
        };
        steps.push(step(0, update_of(hunk, done)));
    }
    steps.push(step(0, RunEvent::RunFinished(RunOutcome::Done)));
    steps
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "diff-review".to_string(),
        title: FILE_PATH.to_string(),
        ..RunSnapshot::default()
    }
}

fn shown_lines_of(call: &ToolCall) -> usize {
    let Some(JsonValue::Object(members)) = &call.output else {
        return 0;
    };
    let lines = members.iter().find(|(key, _)| key == "lines");
    let Some((_, JsonValue::Number(count))) = lines else {
        return 0;
    };
    *count as usize
}

fn streamed_of(run: &RunSnapshot, hunks: &[ReviewHunk]) -> Vec<StreamedHunk> {
    let mut streamed = Vec::new();
    for hunk in hunks {
        let call = run.calls.iter().find(|candidate| candidate.id == hunk.id);
        let Some(call) = call else {
            continue;
        };
        let entry = StreamedHunk {
            hunk: hunk.clone(),
            shown_lines: shown_lines_of(call),
            is_streaming: call.status != CallStatus::Done,
        };
        streamed.push(entry);
    }
    streamed
}

fn visible_lines_of(entry: &StreamedHunk) -> Vec<HunkLine> {
    let lines = &entry.hunk.lines;
    let shown = entry.shown_lines.min(lines.len());
    lines[..shown].to_vec()
}

fn reviewed_words_of(reviewed: Memo<usize>, total: usize) -> Vec<WordRollWord> {
    let count = reviewed.get();
    let value = Signal::derive(move || reviewed.get() as f64);
    let count_word = WordRollWord::node("reviewed", count.to_string(), move || {
        view! { <MotionNumber value=value /> }
    });
    vec![
        count_word,
        "of".into(),
        total.to_string().into(),
        "hunks".into(),
        "reviewed".into(),
    ]
}

fn layouts() -> Vec<Segment> {
    vec![
        Segment::new(UNIFIED, "Unified"),
        Segment::new(SPLIT, "Split"),
    ]
}

fn layout_of(choice: DiffLayout, is_wide: bool) -> DiffLayout {
    if is_wide {
        return choice;
    }
    DiffLayout::Unified
}

fn idle_apply_label_of(kept_count: usize) -> String {
    if kept_count == 0 {
        return "Nothing kept to apply".to_string();
    }
    let changes = count_of(kept_count, "kept change", None);
    format!("Apply {changes}")
}

fn apply_labels_of(kept_count: usize) -> MorphLabels {
    let idle = idle_apply_label_of(kept_count);
    MorphLabels::new(idle, "Applying", "Applied")
}

fn position_of(hunks: &[ReviewHunk], hunk_id: &str) -> usize {
    let index = hunks.iter().position(|hunk| hunk.id == hunk_id);
    index.map_or(0, |found| found + 1)
}

fn ids_of(streamed: &[StreamedHunk]) -> Vec<&'static str> {
    streamed.iter().map(|entry| entry.hunk.id).collect()
}

fn index_of(streamed: &[StreamedHunk], hunk_id: &str) -> usize {
    let index = streamed.iter().position(|entry| entry.hunk.id == hunk_id);
    index.unwrap_or(0)
}

fn next_open_after(
    ids: &[&'static str],
    hunk_id: &str,
    verdicts: &HashMap<&'static str, HunkVerdict>,
) -> Option<&'static str> {
    let start = ids.iter().position(|id| *id == hunk_id);
    let after = start.map_or(0, |found| found + 1);
    let before = start.unwrap_or(0);
    let later = ids[after..].iter();
    let earlier = ids[..before].iter();
    let mut order = later.chain(earlier);
    order.find(|id| !verdicts.contains_key(*id)).copied()
}

fn kept_count_of(hunks: &[ReviewHunk], verdicts: &HashMap<&'static str, HunkVerdict>) -> usize {
    let kept = hunks
        .iter()
        .filter(|hunk| verdicts.get(&hunk.id) == Some(&HunkVerdict::Kept));
    kept.count()
}

fn bounded_index_of(current: Option<usize>, step: isize, count: usize) -> usize {
    let current = current.map_or(-1, |index| index as isize);
    let target = current + step;
    let last = count as isize - 1;
    let bounded = target.clamp(0, last);
    bounded as usize
}

fn node_of(target: Option<EventTarget>) -> Option<Node> {
    let target = target?;
    target.dyn_into::<Node>().ok()
}

fn stays_inside(event: &ev::FocusEvent) -> bool {
    let next = node_of(event.related_target());
    let current = node_of(event.current_target());
    let (Some(current), Some(next)) = (current, next) else {
        return false;
    };
    current.contains(Some(&next))
}

fn focus_hunk(hunk_nodes: HunkNodes, hunk_id: &str) {
    let node = hunk_nodes.with_value(|nodes| {
        let found = nodes.iter().find(|(id, _)| *id == hunk_id);
        found.map(|(_, node)| *node)
    });
    let Some(node) = node else {
        return;
    };
    let Some(element) = node.get_untracked() else {
        return;
    };
    let _ = element.focus();
}

fn latest_of<K: PartialEq, T>(rows: Vec<PresenceItem<K, T>>, key: &K, fallback: T) -> T {
    let row = rows.into_iter().find(|row| &row.key == key);
    let Some(row) = row else {
        return fallback;
    };
    row.item
}

/// A line of code with its numbers, its sign and what a screen reader hears.
#[component]
fn LineCell(placement: Placement) -> impl IntoView {
    let line = placement.line.clone();
    let is_unified = placement.side == Side::Both;
    let class = cn(&[
        "flex min-h-5 items-stretch pe-3 font-mono text-xs leading-5",
        line_tone_of(line.kind),
    ]);
    let sign_class = cn(&[
        "w-4 shrink-0 text-center select-none",
        sign_tone_of(line.kind),
    ]);
    let side_number = side_number_of(&placement);
    let numbers = move || {
        if is_unified {
            return view! {
                <span class=NUMBER_CELL>{line.old_number}</span>
                <span class=NUMBER_CELL>{line.new_number}</span>
            }
            .into_any();
        }
        view! { <span class=NUMBER_CELL>{side_number}</span> }.into_any()
    };
    let kind = placement.line.kind;
    let text = text_of(&placement.line.text);
    view! {
        <div class=class>
            {numbers()}
            <span aria-hidden="true" class=sign_class>
                {sign_of(kind)}
            </span>
            <span class="sr-only">{spoken_kind_of(kind)}</span>
            <code class="whitespace-pre">{text}</code>
        </div>
    }
}

/// A line in its cell, fading in and out and sliding with the layout.
#[component]
fn PlacedCell(
    placement: Signal<Placement>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let style = move || {
        let current = placement.get();
        let look = presence.style();
        cell_style_of(&current, &look)
    };
    let cell = move || {
        let current = placement.get();
        view! { <LineCell placement=current /> }
    };
    view! {
        <div style=style node_ref=presence.node()>
            {cell}
        </div>
    }
}

fn verdict_icon_of(verdict: HunkVerdict) -> AnyView {
    if verdict == HunkVerdict::Kept {
        return view! { <CheckIcon /> }.into_any();
    }
    view! { <XIcon /> }.into_any()
}

/// The stamp of a verdict, popping in beside the header.
#[component]
fn VerdictStamp(
    verdict: HunkVerdict,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <Chip color=verdict_color_of(verdict)>
                {verdict_icon_of(verdict)} {verdict_word_of(verdict)}
            </Chip>
        </span>
    }
}

/// A hunk the reader keeps or rejects; it streams in line by line and
/// folds away once rejected.
#[component]
fn HunkView(
    entry: Signal<StreamedHunk>,
    #[prop(into)] index: Signal<usize>,
    total: usize,
    #[prop(into)] verdict: Signal<Option<HunkVerdict>>,
    #[prop(into)] layout: Signal<DiffLayout>,
    #[prop(into)] is_current: Signal<bool>,
    on_verdict: Callback<(&'static str, HunkVerdict)>,
    on_undo: Callback<&'static str>,
    on_focus_hunk: Callback<&'static str>,
    hunk_nodes: HunkNodes,
) -> impl IntoView {
    let id = entry.with_untracked(|shown| shown.hunk.id);
    let header = entry.with_untracked(|shown| shown.hunk.header.clone());
    let header_text = header.clone();
    let node = NodeRef::<Section>::new();
    hunk_nodes.update_value(|nodes| nodes.push((id, node)));
    on_cleanup(move || {
        hunk_nodes.try_update_value(|nodes| nodes.retain(|(kept, _)| *kept != id));
    });
    let should_reduce_motion = use_prefers_reduced_motion();
    let stamp_motion = Signal::derive(move || stamp_motion_of(should_reduce_motion.get()));
    let cell_motion = Signal::derive(move || cell_motion_of(should_reduce_motion.get()));
    let placements = Memo::new(move |_| {
        let visible = entry.with(visible_lines_of);
        placements_of(&visible, layout.get())
    });
    let slide = use_layout_slide();
    let drawn = RwSignal::new(placements.get_untracked());
    // Effects run after mount, and never on the server. The lines are
    // measured before the page shows the new placements, then slide there.
    Effect::new(move |_| {
        let next = placements.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        let transition = layout_transition_of(reduce);
        slide.slide_on_change(transition, reduce);
        drawn.set(next);
    });
    let cells = use_presence_list(
        drawn,
        |placement: &Placement| placement.key.clone(),
        PresenceMode::Sync,
    );
    let chips = Signal::derive(move || verdict.get().into_iter().collect::<Vec<_>>());
    let chip_rows = use_presence_list(chips, |shown: &HunkVerdict| *shown, PresenceMode::PopLayout);
    let has_verdict = Signal::derive(move || verdict.get().is_some());
    let is_open = Signal::derive(move || verdict.get() != Some(HunkVerdict::Rejected));
    let cannot_decide = Signal::derive(move || {
        let is_streaming = entry.with(|shown| shown.is_streaming);
        is_streaming || has_verdict.get()
    });
    let label = move || hunk_label_of(&header, index.get() + 1, total, verdict.get());
    let class = move || {
        let surface = surface_of(is_current.get());
        cn(&[
            "focus-visible:ring-ring/25 flex flex-col overflow-hidden rounded-lg transition-colors duration-150 outline-none focus-visible:ring-[3px]",
            surface,
        ])
    };
    let grid_class = move || {
        let columns = grid_columns_of(layout.get());
        cn(&["grid w-max min-w-full", columns])
    };
    let undo_label = move || format!("Undo the verdict on hunk {}", index.get() + 1);
    let focus = move |_: ev::FocusEvent| on_focus_hunk.run(id);
    let undo = move |_: ev::MouseEvent| on_undo.run(id);
    let keep = move |_: ev::MouseEvent| on_verdict.run((id, HunkVerdict::Kept));
    let reject = move |_: ev::MouseEvent| on_verdict.run((id, HunkVerdict::Rejected));
    let choices = move || {
        view! {
            <span class="flex items-center gap-1">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=cannot_decide
                    on_click=keep
                >
                    "Keep"
                    <Kbd class="ms-0.5 hidden @md:inline-flex">"Y"</Kbd>
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=cannot_decide
                    on_click=reject
                >
                    "Reject"
                    <Kbd class="ms-0.5 hidden @md:inline-flex">"N"</Kbd>
                </Button>
            </span>
        }
    };
    view! {
        <section
            node_ref=node
            tabindex="0"
            aria-label=label
            on:focusin=focus
            class=class
        >
            <header class="flex min-h-9 items-center gap-2 ps-3 pe-1.5">
                <span class="text-muted-foreground min-w-0 flex-1 truncate font-mono text-xs">
                    {header_text}
                </span>
                <For each=move || chip_rows.rows() key=|row| row.key let:row>
                    <VerdictStamp verdict=row.item presence=row.presence motion=stamp_motion />
                </For>
                <Show when=move || has_verdict.get() fallback=choices>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=undo
                        attr:aria-label=undo_label
                        class="text-muted-foreground h-7 px-2"
                    >
                        <RotateCcwIcon class="size-3.5" />
                        "Undo"
                    </Button>
                </Show>
            </header>
            <Fold open=is_open>
                <div class="overflow-x-auto pb-1.5">
                    <div class=grid_class node_ref=slide.node()>
                        <For each=move || cells.rows() key=|row| row.key.clone() let:row>
                            {
                                let key = row.key.clone();
                                let first = row.item.clone();
                                let placement = Signal::derive(move || {
                                    latest_of(cells.rows(), &key, first.clone())
                                });
                                view! {
                                    <PlacedCell
                                        placement=placement
                                        presence=row.presence
                                        motion=cell_motion
                                    />
                                }
                            }
                        </For>
                    </div>
                </div>
            </Fold>
        </section>
    }
    .into_any()
}

/// A hunk's row, fading in as the agent starts it.
#[component]
fn HunkItem(presence: PresenceRow, children: Children) -> impl IntoView {
    let presence = use_row_presence(presence, HUNK_FADE);
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            {children()}
        </li>
    }
}

/// An agent's change streaming in hunk by hunk: the reader keeps or
/// rejects each one with the buttons or the J, K, Y and N keys, then
/// applies what was kept. Lines slide to their cells when the layout turns
/// split.
#[component]
pub fn Review04() -> impl IntoView {
    let hunks = StoredValue::new(review_hunks());
    let total = hunks.with_value(Vec::len);
    let verdicts = RwSignal::new(HashMap::<&'static str, HunkVerdict>::new());
    let current_id = RwSignal::new(None::<&'static str>);
    let layout_choice = RwSignal::new(DiffLayout::Unified);
    let apply_state = RwSignal::new(MorphState::Idle);
    let notice = RwSignal::new(String::new());
    let frame = NodeRef::<Div>::new();
    let hunk_nodes: HunkNodes = StoredValue::new(Vec::new());
    let timeouts = use_timeouts();
    let script = hunks.with_value(|all| script_of(all));
    let demo = use_demo_run::<Div>(script, DemoRunOptions::new(initial_run()));
    let snapshot = demo.snapshot;
    let restart = demo.restart;
    let width = use_container_width(frame, 720.0);
    let is_wide = Memo::new(move |_| width.get() >= SPLIT_MIN_WIDTH);
    let layout = Signal::derive(move || layout_of(layout_choice.get(), is_wide.get()));
    let streamed = Memo::new(move |_| {
        let run = snapshot.get();
        hunks.with_value(|all| streamed_of(&run, all))
    });
    let has_no_hunk = move || streamed.with(Vec::is_empty);
    let reviewed_count = Memo::new(move |_| verdicts.with(HashMap::len));
    let kept_count = Memo::new(move |_| {
        let current = verdicts.get();
        hunks.with_value(|all| kept_count_of(all, &current))
    });
    let is_applied = Memo::new(move |_| apply_state.get() == MorphState::Done);
    let can_apply = Memo::new(move |_| {
        let is_all_reviewed = reviewed_count.get() == total;
        let has_kept = kept_count.get() > 0;
        is_all_reviewed && has_kept
    });
    let parts = path_parts_of(FILE_PATH);
    let folder = text_of(parts.folder);
    let name = parts.name;
    let (additions, deletions) = hunks.with_value(|all| totals_of(all));
    let reviewed_words = Signal::derive(move || reviewed_words_of(reviewed_count, total));
    let layout_presence = use_presence(is_wide, LAYOUT_FADE);
    let layout_value = Signal::derive(move || layout_key_of(layout_choice.get()).to_string());
    let change_layout = Callback::new(move |value: String| layout_choice.set(layout_from(&value)));
    let decide = Callback::new(move |(hunk_id, verdict): (&'static str, HunkVerdict)| {
        if is_applied.get_untracked() {
            return;
        }
        let mut next_verdicts = verdicts.get_untracked();
        next_verdicts.insert(hunk_id, verdict);
        verdicts.set(next_verdicts.clone());
        let position = hunks.with_value(|all| position_of(all, hunk_id));
        let past = verdict_past_of(verdict);
        notice.set(format!("Hunk {position} {past}"));
        let ids = streamed.with_untracked(|all| ids_of(all));
        let next_id = next_open_after(&ids, hunk_id, &next_verdicts);
        focus_hunk(hunk_nodes, next_id.unwrap_or(hunk_id));
    });
    let undo = Callback::new(move |hunk_id: &'static str| {
        verdicts.update(|current| {
            current.remove(hunk_id);
        });
        apply_state.set(MorphState::Idle);
        notice.set("Verdict undone".to_string());
        focus_hunk(hunk_nodes, hunk_id);
    });
    let focus_on = Callback::new(move |hunk_id: &'static str| current_id.set(Some(hunk_id)));
    let move_by = move |step: isize| {
        let ids = streamed.with_untracked(|all| ids_of(all));
        if ids.is_empty() {
            return;
        }
        let current = current_id.get_untracked();
        let current_index = ids.iter().position(|id| Some(*id) == current);
        let bounded = bounded_index_of(current_index, step, ids.len());
        focus_hunk(hunk_nodes, ids[bounded]);
    };
    let target_hunk_id = move || {
        let current = current_id.get_untracked();
        if current.is_some() {
            return current;
        }
        let ids = streamed.with_untracked(|all| ids_of(all));
        verdicts.with_untracked(|all| ids.into_iter().find(|id| !all.contains_key(id)))
    };
    let is_streamed_done = move |hunk_id: &str| {
        streamed.with_untracked(|all| {
            let entry = all.iter().find(|candidate| candidate.hunk.id == hunk_id);
            entry.is_some_and(|found| !found.is_streaming)
        })
    };
    let decide_from_keys = move |verdict: HunkVerdict| {
        let Some(hunk_id) = target_hunk_id() else {
            return;
        };
        let has_verdict = verdicts.with_untracked(|all| all.contains_key(hunk_id));
        let is_ready = is_streamed_done(hunk_id);
        let can_decide = is_ready && !has_verdict;
        if can_decide {
            decide.run((hunk_id, verdict));
        }
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        if !is_shortcut_key(&event) {
            return;
        }
        let key = event.key().to_lowercase();
        if key == "j" {
            event.prevent_default();
            move_by(1);
            return;
        }
        if key == "k" {
            event.prevent_default();
            move_by(-1);
            return;
        }
        if key == "y" {
            event.prevent_default();
            decide_from_keys(HunkVerdict::Kept);
            return;
        }
        if key == "n" {
            event.prevent_default();
            decide_from_keys(HunkVerdict::Rejected);
        }
    };
    let track_focus_leaving = move |event: ev::FocusEvent| {
        if !stays_inside(&event) {
            current_id.set(None);
        }
    };
    let apply = move |_: ev::MouseEvent| {
        if !can_apply.get_untracked() {
            return;
        }
        apply_state.set(MorphState::Busy);
        let kept = kept_count.get_untracked();
        let finish = move || {
            apply_state.set(MorphState::Done);
            let changes = count_of(kept, "change", None);
            notice.set(format!("Applied {changes} to {name}"));
        };
        timeouts.schedule(finish, APPLYING_MS);
    };
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        verdicts.set(HashMap::new());
        current_id.set(None);
        apply_state.set(MorphState::Idle);
        notice.set(String::new());
        restart.run(());
    });
    use_kept_height(demo.node_ref);
    let rows = use_presence_list(
        streamed,
        |entry: &StreamedHunk| entry.hunk.id,
        PresenceMode::Sync,
    );
    let labels = Signal::derive(move || apply_labels_of(kept_count.get()));
    let cannot_apply = Signal::derive(move || !can_apply.get());
    view! {
        <div
            node_ref=demo.node_ref
            on:keydown=handle_keys
            on:focusout=track_focus_leaving
            class="bg-card hairline-ring ring-border @container flex w-full max-w-[52rem] flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex flex-wrap items-center gap-x-3 gap-y-2 px-1">
                <span class="flex min-w-0 flex-1 basis-48 items-center gap-2">
                    <span class="keycap-3d text-muted-foreground inline-flex size-6 shrink-0 items-center justify-center rounded-md">
                        <FileTextIcon class="size-3.5" />
                    </span>
                    <span class="min-w-0 truncate font-mono text-[13px]">
                        <span class="text-muted-foreground">{folder}</span>
                        {name}
                    </span>
                    <span class="flex shrink-0 items-center gap-1.5 font-mono text-xs tabular-nums">
                        <span class="text-success-foreground">"+" {additions}</span>
                        <span class="text-destructive-ink">"−" {deletions}</span>
                    </span>
                </span>
                <Show when=move || layout_presence.is_mounted()>
                    <span
                        class="flex"
                        style=move || layout_presence.style()
                        node_ref=layout_presence.node()
                    >
                        <Segments
                            value=layout_value
                            segments=layouts()
                            on_value_change=change_layout
                            label="Diff layout"
                            class="w-40"
                        />
                    </span>
                </Show>
            </header>
            <div node_ref=frame class="flex flex-col gap-2">
                <ul aria-label="Hunks" class="flex flex-col gap-2">
                    <For each=move || rows.rows() key=|row| row.key let:row>
                        {
                            let key = row.key;
                            let first = row.item.clone();
                            let entry = Signal::derive(move || {
                                latest_of(rows.rows(), &key, first.clone())
                            });
                            let index = Signal::derive(move || {
                                streamed.with(|all| index_of(all, key))
                            });
                            let verdict = Signal::derive(move || {
                                verdicts.with(|all| all.get(&key).copied())
                            });
                            let is_current = Signal::derive(move || current_id.get() == Some(key));
                            view! {
                                <HunkItem presence=row.presence>
                                    <HunkView
                                        entry=entry
                                        index=index
                                        total=total
                                        verdict=verdict
                                        layout=layout
                                        is_current=is_current
                                        on_verdict=decide
                                        on_undo=undo
                                        on_focus_hunk=focus_on
                                        hunk_nodes=hunk_nodes
                                    />
                                </HunkItem>
                            }
                        }
                    </For>
                </ul>
                <Show when=has_no_hunk>
                    <p class="text-muted-foreground px-1 py-6 text-center text-[13px]">
                        "The agent is preparing its changes"
                    </p>
                </Show>
            </div>
            <footer class="flex flex-wrap items-center gap-x-3 gap-y-2 px-1">
                <span class="text-muted-foreground min-w-0 flex-1 text-xs">
                    <WordRoll words=reviewed_words />
                </span>
                <span class="text-muted-foreground hidden items-center gap-1 text-xs @lg:flex">
                    <Kbd>"J"</Kbd>
                    <Kbd>"K"</Kbd>
                    " move, "
                    <Kbd>"Y"</Kbd>
                    " keeps, "
                    <Kbd>"N"</Kbd>
                    " rejects"
                </span>
                <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width>
                    <span class="flex items-center gap-2">
                        <ReplayButton is_shown=is_applied on_replay=replay label="Review again" />
                        <MorphButton
                            r#type="button"
                            size=ButtonSize::Sm
                            state=apply_state
                            labels=labels
                            disabled=cannot_apply
                            on_click=apply
                        />
                    </span>
                </AnimatedSize>
            </footer>
            <LiveRegion message=notice />
        </div>
    }
    .into_any()
}
