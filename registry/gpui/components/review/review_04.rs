use std::collections::HashMap;

use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{CheckIcon, FileTextIcon, RotateCcwIcon, XIcon};
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, SizeAxis, Target,
    Transition, use_layout_slide, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::wait_ms;
use ndekoui_gpui::{control, html, page};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HunkLineKind {
    Context,
    Removed,
    Added,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HunkVerdict {
    Kept,
    Rejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffLayout {
    Unified,
    Split,
}

#[derive(Clone, PartialEq, Eq)]
struct HunkLine {
    id: String,
    kind: HunkLineKind,
    text: String,
    old_number: Option<usize>,
    new_number: Option<usize>,
}

#[derive(Clone, PartialEq, Eq)]
struct ReviewHunk {
    id: &'static str,
    header: String,
    lines: Vec<HunkLine>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Both,
    Old,
    New,
}

#[derive(Clone, PartialEq, Eq)]
struct Placement {
    key: String,
    line: HunkLine,
    row: usize,
    column: usize,
    side: Side,
}

struct HunkSource {
    id: &'static str,
    old_start: usize,
    new_start: usize,
    lines: &'static [&'static str],
}

#[derive(Clone, PartialEq, Eq)]
struct StreamedHunk {
    hunk: ReviewHunk,
    shown_lines: usize,
    is_streaming: bool,
}

const SPLIT_MIN_WIDTH: f64 = 640.0;

fn number_cell_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground.opacity(0.7))
        .w_8()
        .flex_shrink_0()
        .pr_1p5()
        .text_right()
        .tabular()
        .select_none()
}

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

fn line_tone_of(kind: HunkLineKind) -> Look {
    match kind {
        HunkLineKind::Context => Look::new(),
        HunkLineKind::Removed => Look::new().bg(theme().destructive.opacity(0.1)),
        HunkLineKind::Added => Look::new().bg(theme().success.opacity(0.1)),
    }
}

fn sign_of(kind: HunkLineKind) -> &'static str {
    match kind {
        HunkLineKind::Context => " ",
        HunkLineKind::Removed => "−",
        HunkLineKind::Added => "+",
    }
}

fn sign_tone_of(kind: HunkLineKind) -> Look {
    match kind {
        HunkLineKind::Context => Look::new().text_color(theme().muted_foreground),
        HunkLineKind::Removed => Look::new().text_color(theme().destructive_ink),
        HunkLineKind::Added => Look::new().text_color(theme().success_foreground),
    }
}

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

fn grid_columns_of(layout: DiffLayout) -> Look {
    if layout == DiffLayout::Split {
        return Look::new().grid_cols(2);
    }
    Look::new().grid_cols(1)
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

fn cell_style_of(placement: &Placement, look: Look) -> Look {
    let row = placement.row;
    let column = placement.column;
    cn([
        Look::new().row_start(row as i16).col_start(column as i16),
        look,
    ])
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

fn surface_of(is_current: bool) -> Look {
    if is_current {
        return Look::new()
            .bg(theme().foreground.opacity(0.035))
            .dark(|look| look.bg(theme().foreground.opacity(0.05)));
    }
    Look::new()
        .bg(theme().foreground.opacity(0.02))
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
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

type HunkNodes = Signal<Vec<(&'static str, FocusHandle)>>;

fn reviewed_words_of(reviewed: usize, total: usize) -> Vec<WordRollWord> {
    let value = reviewed as f64;
    let count_word = WordRollWord::node(
        "reviewed",
        reviewed.to_string(),
        MotionNumber::new().value(value).into_any_element(),
    );
    vec![
        count_word,
        "of".into(),
        total.to_string().into(),
        "hunks".into(),
        "reviewed".into(),
    ]
}

fn placements_key_of(placements: &[Placement]) -> String {
    let cells: Vec<String> = placements
        .iter()
        .map(|placement| format!("{}:{}:{}", placement.key, placement.row, placement.column))
        .collect();
    cells.join(",")
}

fn register_hunk(hunk_nodes: HunkNodes, hunk_id: &'static str, node: FocusHandle) {
    let mut nodes = hunk_nodes.write();
    nodes.retain(|(id, _)| *id != hunk_id);
    nodes.push((hunk_id, node));
}

fn focus_hunk(hunk_nodes: HunkNodes, hunk_id: &str) {
    let nodes = hunk_nodes.peek();
    let found = nodes.iter().find(|(id, _)| *id == hunk_id);
    let Some((_, node)) = found else {
        return;
    };
    let node = node.clone();
    spawn(async move {
        control::focus(&node);
    });
}

fn track_focus_leaving(current_id: Signal<Option<&'static str>>) {
    let current_id = current_id;
    spawn(async move {
        let script = read_focus_inside_script();
        let answer = script.join::<bool>().await;
        let stays_inside = answer.unwrap_or(true);
        if !stays_inside {
            current_id.set(None);
        }
    });
}

fn target_hunk_id(
    current: Option<&'static str>,
    ids: &[&'static str],
    verdicts: &HashMap<&'static str, HunkVerdict>,
) -> Option<&'static str> {
    if current.is_some() {
        return current;
    }
    let open = ids.iter().find(|id| !verdicts.contains_key(*id));
    open.copied()
}

fn is_streamed_done(streamed: &[StreamedHunk], hunk_id: &str) -> bool {
    let entry = streamed
        .iter()
        .find(|candidate| candidate.hunk.id == hunk_id);
    entry.is_some_and(|found| !found.is_streaming)
}

struct LineCell {
    key: Key,
    placement: Placement,
}

component!(LineCell);

impl LineCell {
    #[track_caller]
    pub fn new(placement: Placement) -> Self {
        Self {
            key: Key::here(),
            placement,
        }
    }
}

impl RenderOnce for LineCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { placement, .. } = self;

        let line = placement.line.clone();
        let is_unified = placement.side == Side::Both;
        let look = cn([
            Look::new()
                .flex()
                .min_h_5()
                .items_stretch()
                .pr_3()
                .font_family(MONO)
                .text_xs()
                .line_height(rems(1.25)),
            line_tone_of(line.kind),
        ]);
        let sign_look = cn([
            Look::new()
                .w_4()
                .flex_shrink_0()
                .text_center()
                .select_none(),
            sign_tone_of(line.kind),
        ]);
        let side_number = side_number_of(&placement);
        let sign = sign_of(line.kind);
        let spoken = spoken_kind_of(line.kind);
        let text = text_of(&line.text);
        div()
            .look(look)
            .map(|parent| {
                if is_unified {
                    return parent
                        .child(
                            div()
                                .look(number_cell_look())
                                .when_some(line.old_number, |parent, number| {
                                    parent.child(number.to_string())
                                }),
                        )
                        .child(
                            div()
                                .look(number_cell_look())
                                .when_some(line.new_number, |parent, number| {
                                    parent.child(number.to_string())
                                }),
                        );
                }
                parent.child(
                    div()
                        .look(number_cell_look())
                        .when_some(side_number, |parent, number| {
                            parent.child(number.to_string())
                        }),
                )
            })
            .child(div().look(sign_look).data("aria-hidden", true).child(sign))
            .child(
                div()
                    .look(Look::new().sr_only())
                    .when_some(spoken, |parent, spoken| parent.child(spoken)),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new().whitespace_nowrap(),
                    ]))
                    .when_some(text, |parent, text| parent.child(text)),
            )
    }
}

struct PlacedCell {
    key: Key,
    placement: Placement,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(PlacedCell);

impl PlacedCell {
    #[track_caller]
    pub fn new(placement: Placement, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            placement,
            presence,
            motion,
        }
    }
}

impl RenderOnce for PlacedCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            placement,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let look = presence.look();
        let style = cell_style_of(&placement, look);
        div()
            .look(style)
            .child(LineCell::new(placement))
            .carried(presence)
    }
}

struct VerdictStamp {
    key: Key,
    verdict: HunkVerdict,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(VerdictStamp);

impl VerdictStamp {
    #[track_caller]
    pub fn new(verdict: HunkVerdict, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            verdict,
            presence,
            motion,
        }
    }
}

impl RenderOnce for VerdictStamp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            verdict,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let color = verdict_color_of(verdict);
        let word = verdict_word_of(verdict);
        let is_kept = verdict == HunkVerdict::Kept;
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                Chip::new()
                    .color(css_color(color))
                    .map(|parent| {
                        if is_kept {
                            return parent.child(CheckIcon::new());
                        }
                        parent.child(XIcon::new())
                    })
                    .child(word),
            )
            .carried(presence)
    }
}

struct HunkView {
    key: Key,
    entry: StreamedHunk,
    index: usize,
    total: usize,
    verdict: Option<HunkVerdict>,
    layout: DiffLayout,
    is_current: bool,
    on_verdict: EventHandler<(&'static str, HunkVerdict)>,
    on_undo: EventHandler<&'static str>,
    on_focus_hunk: EventHandler<&'static str>,
    hunk_nodes: HunkNodes,
}

component!(HunkView);

impl HunkView {
    #[track_caller]
    pub fn new(entry: StreamedHunk, layout: DiffLayout, hunk_nodes: HunkNodes) -> Self {
        Self {
            key: Key::here(),
            entry,
            index: 0,
            total: 0,
            verdict: None,
            layout,
            is_current: false,
            on_verdict: Callback::new(|_| {}),
            on_undo: Callback::new(|_| {}),
            on_focus_hunk: Callback::new(|_| {}),
            hunk_nodes,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    pub fn verdict(mut self, verdict: Option<HunkVerdict>) -> Self {
        self.verdict = verdict;
        self
    }

    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }

    pub fn on_verdict(
        mut self,
        on_verdict: impl Fn((&'static str, HunkVerdict)) + 'static,
    ) -> Self {
        self.on_verdict = Callback::new(on_verdict);
        self
    }

    pub fn on_undo(mut self, on_undo: impl Fn(&'static str) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }

    pub fn on_focus_hunk(mut self, on_focus_hunk: impl Fn(&'static str) + 'static) -> Self {
        self.on_focus_hunk = Callback::new(on_focus_hunk);
        self
    }
}

impl RenderOnce for HunkView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            index,
            total,
            verdict,
            layout,
            is_current,
            on_verdict,
            on_undo,
            on_focus_hunk,
            hunk_nodes,
            ..
        } = self;

        let id = entry.hunk.id;
        let header = entry.hunk.header.clone();
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let stamp_motion = stamp_motion_of(reduce);
        let cell_motion = cell_motion_of(reduce);
        let transition = layout_transition_of(reduce);
        let visible = visible_lines_of(&entry);
        let placements = placements_of(&visible, layout);
        let slide = use_layout_slide(window, cx);
        let placements_key = placements_key_of(&placements);
        slide.follow(&placements_key, &transition, reduce);
        let cells = use_presence_list(
            window,
            cx,
            &placements,
            |placement: &Placement| placement.key.clone(),
            PresenceMode::Sync,
        );
        let cell_rows = cells.rows();
        let chips: Vec<HunkVerdict> = verdict.into_iter().collect();
        let chip_list = use_presence_list(
            window,
            cx,
            &chips,
            |shown: &HunkVerdict| *shown,
            PresenceMode::PopLayout,
        );
        let chip_rows = chip_list.rows();
        let has_verdict = verdict.is_some();
        let is_open = verdict != Some(HunkVerdict::Rejected);
        let cannot_decide = entry.is_streaming || has_verdict;
        let position = index + 1;
        let label = hunk_label_of(&header, position, total, verdict);
        let look = cn([
            Look::new()
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(theme().radius_lg)
                .transition(Moves::COLORS, 150, Curve::Default)
                .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
            surface_of(is_current),
        ]);
        let grid_look = cn([
            Look::new().grid().w_fit().min_w_full(),
            grid_columns_of(layout),
        ]);
        let undo_label = format!("Undo the verdict on hunk {position}");
        html::tag()
            .look(look)
            .role(Role::Region)
            .tabindex(0)
            .aria_label(label)
            .on_focus_in({
                let id = id;
                move |_| on_focus_hunk.call(id)
            })
            .on_mounted({
                let id = id;
                move |event: FocusHandle| register_hunk(hunk_nodes, id, event)
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_9()
                            .items_center()
                            .gap_2()
                            .pl_3()
                            .pr_1p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(header),
                    )
                    .children(chip_rows.into_iter().map(|row| {
                        VerdictStamp::new(row.item, row.presence, stamp_motion)
                            .key(format!("{:?}", row.key))
                    }))
                    .map(|parent| {
                        if has_verdict {
                            return parent.child(
                                Button::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .h_7()
                                            .px_2(),
                                    )
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_undo.call(id))
                                    .aria_label(undo_label)
                                    .child(RotateCcwIcon::new().look(Look::new().size_3p5()))
                                    .child("Undo"),
                            );
                        }
                        parent.child(
                            div()
                                .look(Look::new().flex().items_center().gap_1())
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .disabled(cannot_decide)
                                        .on_click({
                                            let id = id;
                                            let on_verdict = on_verdict.clone();
                                            move |_| on_verdict.call((id, HunkVerdict::Kept))
                                        })
                                        .child("Keep")
                                        .child(
                                            Kbd::new()
                                                .look(
                                                    Look::new()
                                                        .ml_0p5()
                                                        .hidden()
                                                        .at_container(px(448.0), |look| {
                                                            look.flex()
                                                        }),
                                                )
                                                .child("Y"),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .disabled(cannot_decide)
                                        .on_click(move |_| {
                                            on_verdict.call((id, HunkVerdict::Rejected))
                                        })
                                        .child("Reject")
                                        .child(
                                            Kbd::new()
                                                .look(
                                                    Look::new()
                                                        .ml_0p5()
                                                        .hidden()
                                                        .at_container(px(448.0), |look| {
                                                            look.flex()
                                                        }),
                                                )
                                                .child("N"),
                                        ),
                                ),
                        )
                    }),
            )
            .child(
                Fold::new().open(is_open).child(
                    div().look(Look::new().overflow_x_scroll().pb_1p5()).child(
                        div()
                            .look(grid_look)
                            .children(cell_rows.into_iter().map(|row| {
                                PlacedCell::new(row.item, row.presence, cell_motion)
                                    .key(row.key.clone())
                            })),
                    ),
                ),
            )
    }
}

struct HunkItem {
    key: Key,
    presence: PresenceRow,
    children: Vec<AnyElement>,
}

component!(HunkItem);

impl HunkItem {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            children: Vec::new(),
        }
    }
}

impl ParentElement for HunkItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for HunkItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, children, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, HUNK_FADE);
        div()
            .look(presence.look())
            .children(children)
            .carried(presence)
    }
}

pub struct Review04 {
    key: Key,
}

component!(Review04);
ndekoui_gpui::default_new!(Review04);

#[allow(dead_code)]
impl Review04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hunks = use_hook(window, cx, review_hunks);
        let total = hunks.len();
        let verdicts = use_signal(window, cx, HashMap::<&'static str, HunkVerdict>::new);
        let current_id = use_signal(window, cx, || None::<&'static str>);
        let layout_choice = use_signal(window, cx, || DiffLayout::Unified);
        let apply_state = use_signal(window, cx, || MorphState::Idle);
        let notice = use_signal(window, cx, String::new);
        let hunk_nodes: HunkNodes = use_signal(window, cx, Vec::new);
        let timeouts = use_timeouts(window, cx);
        let demo = use_demo_run(
            window,
            cx,
            script_of(&hunks),
            DemoRunOptions::new(initial_run()),
        );
        let kept = use_kept_height(window, cx);
        let width_box = use_container_width(window, cx, 720.0);
        let restart = demo.restart.clone();
        let is_wide = width_box.width() >= SPLIT_MIN_WIDTH;
        let choice = layout_choice();
        let layout = layout_of(choice, is_wide);
        let streamed = streamed_of(&demo.snapshot, &hunks);
        let ids = ids_of(&streamed);
        let has_no_hunk = streamed.is_empty();
        let current_verdicts = verdicts();
        let reviewed_count = current_verdicts.len();
        let kept_count = kept_count_of(&hunks, &current_verdicts);
        let is_applied = apply_state() == MorphState::Done;
        let is_all_reviewed = reviewed_count == total;
        let has_kept = kept_count > 0;
        let can_apply = is_all_reviewed && has_kept;
        let parts = path_parts_of(FILE_PATH);
        let folder = text_of(parts.folder);
        let name = parts.name;
        let (additions, deletions) = totals_of(&hunks);
        let reviewed_words = reviewed_words_of(reviewed_count, total);
        let layout_presence = use_presence(window, cx, is_wide, LAYOUT_FADE);
        let list = use_presence_list(
            window,
            cx,
            &streamed,
            |entry: &StreamedHunk| entry.hunk.id,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let labels = apply_labels_of(kept_count);
        let layout_value = layout_key_of(choice);
        let current = current_id();
        let decide_hunks = hunks.clone();
        let decide_ids = ids.clone();
        let decide = Callback::new({
            let hunk_nodes = hunk_nodes.clone();
            let is_applied = is_applied.clone();
            let notice = notice.clone();
            let verdicts = verdicts.clone();
            move |(hunk_id, verdict): (&'static str, HunkVerdict)| {
                if is_applied {
                    return;
                }
                let mut next_verdicts = verdicts.peek().clone();
                next_verdicts.insert(hunk_id, verdict);
                verdicts.set(next_verdicts.clone());
                let position = position_of(&decide_hunks, hunk_id);
                let past = verdict_past_of(verdict);
                notice.set(format!("Hunk {position} {past}"));
                let next_id = next_open_after(&decide_ids, hunk_id, &next_verdicts);
                focus_hunk(hunk_nodes, next_id.unwrap_or(hunk_id));
            }
        });
        let undo = Callback::new({
            let apply_state = apply_state.clone();
            let hunk_nodes = hunk_nodes.clone();
            let notice = notice.clone();
            let verdicts = verdicts.clone();
            move |hunk_id: &'static str| {
                verdicts.write().remove(hunk_id);
                apply_state.set(MorphState::Idle);
                notice.set("Verdict undone".to_string());
                focus_hunk(hunk_nodes, hunk_id);
            }
        });
        let focus_on = Callback::new({
            let current_id = current_id.clone();
            move |hunk_id: &'static str| current_id.set(Some(hunk_id))
        });
        let key_ids = ids.clone();
        let key_streamed = streamed.clone();
        let key_verdicts = current_verdicts.clone();
        let handle_keys = {
            let current = current.clone();
            let decide = decide.clone();
            let hunk_nodes = hunk_nodes.clone();
            move |event: KeyDownEvent| {
                if !is_shortcut_key(&event) {
                    return;
                }
                let pressed = html::key_of(&event).to_string();
                let key = pressed.to_lowercase();
                let is_move = key == "j" || key == "k";
                if is_move {
                    prevent_default();
                    let step = step_of(&key);
                    move_focus(hunk_nodes, &key_ids, current, step);
                    return;
                }
                let Some(verdict) = verdict_of_key(&key) else {
                    return;
                };
                prevent_default();
                let Some(hunk_id) = target_hunk_id(current, &key_ids, &key_verdicts) else {
                    return;
                };
                let has_verdict = key_verdicts.contains_key(hunk_id);
                let is_ready = is_streamed_done(&key_streamed, hunk_id);
                let can_decide = is_ready && !has_verdict;
                if can_decide {
                    decide.call((hunk_id, verdict));
                }
            }
        };
        let apply = {
            let apply_state = apply_state.clone();
            let can_apply = can_apply.clone();
            let name = name;
            let notice = notice.clone();
            let timeouts = timeouts.clone();
            move |_: ClickEvent| {
                if !can_apply {
                    return;
                }
                apply_state.set(MorphState::Busy);
                let finish = {
                    let apply_state = apply_state.clone();
                    let kept_count = kept_count.clone();
                    let name = name;
                    let notice = notice.clone();
                    move || {
                        apply_state.set(MorphState::Done);
                        let changes = count_of(kept_count, "change", None);
                        notice.set(format!("Applied {changes} to {name}"));
                    }
                };
                timeouts.schedule(finish, APPLYING_MS);
            }
        };
        let replay = {
            let apply_state = apply_state.clone();
            let current_id = current_id.clone();
            let notice = notice.clone();
            move |()| {
                timeouts.clear_all();
                verdicts.set(HashMap::new());
                current_id.set(None);
                apply_state.set(MorphState::Idle);
                notice.set(String::new());
                restart.call(());
            }
        };
        html::tag()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .container()
                    .flex()
                    .w_full()
                    .max_w(rems(52.0))
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            ]))
            .on_key_down(handle_keys)
            .on_focus_out(move |_| track_focus_leaving(current_id))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(12.0))
                                    .items_center()
                                    .gap_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_6()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_md),
                                    )
                                    .child(FileTextIcon::new().look(Look::new().size_3p5())),
                            )
                            .child(
                                html::sentence()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .truncate()
                                            .font_family(MONO)
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .when_some(folder, |parent, folder| {
                                                parent.child(folder)
                                            }),
                                    )
                                    .child(name.to_string()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_shrink_0()
                                            .items_center()
                                            .gap_1p5()
                                            .font_family(MONO)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().text_color(theme().success_foreground),
                                            )
                                            .child(format!("+{additions}")),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().destructive_ink))
                                            .child(format!("−{deletions}")),
                                    ),
                            ),
                    )
                    .when(layout_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().flex(), layout_presence.look()]))
                                .child(
                                    Segments::new()
                                        .look(Look::new().w_40())
                                        .value(layout_value)
                                        .segments(layouts())
                                        .on_value_change(move |value: String| {
                                            layout_choice.set(layout_from(&value))
                                        })
                                        .label("Diff layout"),
                                )
                                .carried(layout_presence),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .role(Role::List)
                            .aria_label("Hunks")
                            .children(rows.into_iter().map(|row| {
                                HunkItem::new(row.presence).key(row.key).child(
                                    HunkView::new(row.item.clone(), layout, hunk_nodes)
                                        .index(index_of(&streamed, row.key))
                                        .verdict(current_verdicts.get(&row.key).copied())
                                        .is_current(current == Some(row.key))
                                        .total(total)
                                        .on_verdict({
                                            let decide = decide.clone();
                                            move |event| decide.call(event)
                                        })
                                        .on_undo({
                                            let undo = undo.clone();
                                            move |event| undo.call(event)
                                        })
                                        .on_focus_hunk({
                                            let focus_on = focus_on.clone();
                                            move |event| focus_on.call(event)
                                        }),
                                )
                            })),
                    )
                    .when(has_no_hunk, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_1()
                                        .py_6()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child("The agent is preparing its changes"),
                        )
                    })
                    .child(width_box.probe()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .flex_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(WordRoll::new().words(reviewed_words)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .items_center()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .at_container(px(512.0), |look| look.flex()),
                            )
                            .child(Kbd::new().child("J"))
                            .child(Kbd::new().child("K"))
                            .child(" move, ")
                            .child(Kbd::new().child("Y"))
                            .child(" keeps, ")
                            .child(Kbd::new().child("N"))
                            .child(" rejects"),
                    )
                    .child(
                        AnimatedSize::new()
                            .r#as(AnimatedSizeAs::Span)
                            .axis(SizeAxis::Width)
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(is_applied)
                                            .on_replay(replay)
                                            .label("Review again"),
                                    )
                                    .child(
                                        MorphButton::new()
                                            .r#type("button")
                                            .size(ButtonSize::Sm)
                                            .state(apply_state())
                                            .labels(labels)
                                            .disabled(!can_apply)
                                            .on_click(apply),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(notice()))
            .child(demo.probe())
            .child(kept.probe())
    }
}

fn step_of(key: &str) -> isize {
    if key == "k" {
        return -1;
    }
    1
}

fn verdict_of_key(key: &str) -> Option<HunkVerdict> {
    match key {
        "y" => Some(HunkVerdict::Kept),
        "n" => Some(HunkVerdict::Rejected),
        _ => None,
    }
}

fn move_focus(
    hunk_nodes: HunkNodes,
    ids: &[&'static str],
    current: Option<&'static str>,
    step: isize,
) {
    if ids.is_empty() {
        return;
    }
    let current_index = ids.iter().position(|id| Some(*id) == current);
    let bounded = bounded_index_of(current_index, step, ids.len());
    focus_hunk(hunk_nodes, ids[bounded]);
}

fn read_focus_inside_script() -> Script {
    Script::run(|item| async move {
        wait_ms(1).await;
        let _ = item.send(page::has_focus());
    })
}
