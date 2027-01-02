use std::collections::HashMap;

use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, ChevronsUpDownIcon, FileTextIcon, RotateCcwIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::chip::Chip;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::diff::{
    BlockKind, DiffBlock, DiffLine, LineKind, WordPiece, blocks_of, change_counts_of,
    hunk_header_of, line_diff_of, partners_of, word_diff_of,
};
use super::parts::path_parts::path_parts_of;
use super::parts::use_container_width::use_container_width;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HunkDecision {
    Accepted,
    Rejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineDiffLayout {
    Unified,
    Split,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Numbers {
    Both,
    Old,
    New,
}

#[derive(Clone, PartialEq, Eq)]
struct SplitRow {
    key: String,
    left: Option<DiffLine>,
    right: Option<DiffLine>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct BodyState {
    decision: Option<HunkDecision>,
    layout: InlineDiffLayout,
}

const SPLIT_MIN_WIDTH: f64 = 640.0;

const CONTEXT_LINES: usize = 2;

const MIN_FOLD: usize = 4;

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

const BODY_SWAP_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const BODY_FADE_TRANSITION: Transition = Transition::tween(0.15, EASE_IN_OUT);

const OPACITY_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const BLURRED: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const BODY_SWAP: PresenceMotion = PresenceMotion {
    initial: BLURRED,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLURRED,
    transition: BODY_SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: BODY_SWAP_TRANSITION,
    exit_delay: 0.0,
};

const BODY_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: BODY_FADE_TRANSITION,
    delay: 0.0,
    exit_transition: BODY_FADE_TRANSITION,
    exit_delay: 0.0,
};

const CHIP_ENTER: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.95),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: FADED,
    transition: BODY_FADE_TRANSITION,
    delay: 0.0,
    exit_transition: BODY_FADE_TRANSITION,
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

fn line_tone_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Same => Look::new(),
        LineKind::Removed => Look::new().bg(theme().destructive.opacity(0.1)),
        LineKind::Added => Look::new().bg(theme().success.opacity(0.1)),
    }
}

fn word_tone_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Same => Look::new(),
        LineKind::Removed => Look::new()
            .bg(theme().destructive.opacity(0.25))
            .rounded(px(3.0)),
        LineKind::Added => Look::new()
            .bg(theme().success.opacity(0.3))
            .rounded(px(3.0)),
    }
}

fn sign_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => " ",
        LineKind::Removed => "−",
        LineKind::Added => "+",
    }
}

fn sign_tone_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Same => Look::new().text_color(theme().muted_foreground),
        LineKind::Removed => Look::new().text_color(theme().destructive_ink),
        LineKind::Added => Look::new().text_color(theme().success_foreground),
    }
}

fn spoken_kind_of(kind: LineKind) -> Option<&'static str> {
    match kind {
        LineKind::Same => None,
        LineKind::Removed => Some("Removed: "),
        LineKind::Added => Some("Added: "),
    }
}

fn decision_word_of(decision: HunkDecision) -> &'static str {
    match decision {
        HunkDecision::Accepted => "Accepted",
        HunkDecision::Rejected => "Rejected",
    }
}

fn decision_color_of(decision: HunkDecision) -> &'static str {
    match decision {
        HunkDecision::Accepted => "var(--success)",
        HunkDecision::Rejected => "var(--muted-foreground)",
    }
}

fn decision_key_of(decision: Option<HunkDecision>) -> &'static str {
    match decision {
        None => "open",
        Some(HunkDecision::Accepted) => "accepted",
        Some(HunkDecision::Rejected) => "rejected",
    }
}

fn layout_key_of(layout: InlineDiffLayout) -> &'static str {
    match layout {
        InlineDiffLayout::Unified => UNIFIED,
        InlineDiffLayout::Split => SPLIT,
    }
}

fn layout_from(value: &str) -> InlineDiffLayout {
    if value == SPLIT {
        return InlineDiffLayout::Split;
    }
    InlineDiffLayout::Unified
}

fn text_of(text: &str) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text.to_string())
}

fn pieces_of(line: &DiffLine, partner: Option<&DiffLine>) -> Vec<WordPiece> {
    let plain = WordPiece {
        text: line.text.clone(),
        is_changed: false,
    };
    let Some(partner) = partner else {
        return vec![plain];
    };
    if line.kind == LineKind::Removed {
        let diff = word_diff_of(&line.text, &partner.text);
        return diff.before;
    }
    if line.kind == LineKind::Added {
        let diff = word_diff_of(&partner.text, &line.text);
        return diff.after;
    }
    vec![plain]
}

fn line_kind_of(line: &DiffLine, is_resolved: bool) -> LineKind {
    if is_resolved {
        return LineKind::Same;
    }
    line.kind
}

fn side_number_of(line: &DiffLine, numbers: Numbers) -> Option<usize> {
    if numbers == Numbers::New {
        return line.new_number;
    }
    line.old_number
}

fn flush(rows: &mut Vec<SplitRow>, removed: &mut Vec<DiffLine>, added: &mut Vec<DiffLine>) {
    let height = removed.len().max(added.len());
    let mut lefts = std::mem::take(removed).into_iter();
    let mut rights = std::mem::take(added).into_iter();
    for _ in 0..height {
        let left = lefts.next();
        let right = rights.next();
        let left_key = key_or_empty(left.as_ref());
        let right_key = key_or_empty(right.as_ref());
        let key = format!("{left_key}|{right_key}");
        rows.push(SplitRow { key, left, right });
    }
}

fn key_or_empty(line: Option<&DiffLine>) -> &str {
    let Some(line) = line else {
        return "";
    };
    &line.key
}

fn split_rows_of(lines: &[DiffLine]) -> Vec<SplitRow> {
    let mut rows = Vec::new();
    let mut removed = Vec::new();
    let mut added = Vec::new();
    for line in lines {
        if line.kind == LineKind::Same {
            flush(&mut rows, &mut removed, &mut added);
            rows.push(SplitRow {
                key: line.key.clone(),
                left: Some(line.clone()),
                right: Some(line.clone()),
            });
            continue;
        }
        if line.kind == LineKind::Removed {
            let starts_new_change = !added.is_empty();
            if starts_new_change {
                flush(&mut rows, &mut removed, &mut added);
            }
            removed.push(line.clone());
            continue;
        }
        added.push(line.clone());
    }
    flush(&mut rows, &mut removed, &mut added);
    rows
}

fn partner_of(partners: &HashMap<String, DiffLine>, line: &DiffLine) -> Option<DiffLine> {
    let partner = partners.get(&line.key);
    partner.cloned()
}

fn dropped_kind_of(decision: HunkDecision) -> LineKind {
    if decision == HunkDecision::Accepted {
        return LineKind::Removed;
    }
    LineKind::Added
}

fn resolved_lines_of(lines: &[DiffLine], decision: HunkDecision) -> Vec<DiffLine> {
    let dropped = dropped_kind_of(decision);
    let kept = lines.iter().filter(|line| line.kind != dropped);
    kept.cloned().collect()
}

fn resolved_numbers_of(decision: HunkDecision) -> Numbers {
    if decision == HunkDecision::Accepted {
        return Numbers::New;
    }
    Numbers::Old
}

fn body_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return BODY_FADE;
    }
    BODY_SWAP
}

fn body_key_of(body: &BodyState) -> String {
    let decision = decision_key_of(body.decision);
    let layout = layout_key_of(body.layout);
    format!("{decision}-{layout}")
}

fn hunk_label_of(header: &str, decision: Option<HunkDecision>) -> String {
    let Some(decision) = decision else {
        return format!("Hunk {header}");
    };
    let word = decision_word_of(decision);
    format!("Hunk {header}, {word}")
}

fn fold_label_of(count: usize, is_open: bool) -> String {
    let lines = count_of(count, "unchanged line", None);
    if is_open {
        return format!("Hide {lines}");
    }
    lines
}

fn lines_of_text(text: &str) -> Vec<&str> {
    text.split('\n').collect()
}

fn diff_of(before: &str, after: &str) -> Vec<DiffLine> {
    let before_lines = lines_of_text(before);
    let after_lines = lines_of_text(after);
    line_diff_of(&before_lines, &after_lines)
}

struct PieceText {
    key: Key,
    piece: WordPiece,
    tone: Look,
}

component!(PieceText);

impl PieceText {
    #[track_caller]
    pub fn new(piece: WordPiece) -> Self {
        Self {
            key: Key::here(),
            piece,
            tone: Look::new(),
        }
    }

    pub fn tone(mut self, tone: Look) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for PieceText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { piece, tone, .. } = self;

        let text = text_of(&piece.text);
        if piece.is_changed {
            return div()
                .look(tone)
                .when_some(text, |parent, text| parent.child(text))
                .into_any_element();
        }
        div()
            .when_some(text, |parent, text| parent.child(text))
            .into_any_element()
    }
}

struct CodeText {
    key: Key,
    line: DiffLine,
    partner: Option<DiffLine>,
}

component!(CodeText);

impl CodeText {
    #[track_caller]
    pub fn new(line: DiffLine) -> Self {
        Self {
            key: Key::here(),
            line,
            partner: None,
        }
    }

    pub fn partner(mut self, partner: Option<DiffLine>) -> Self {
        self.partner = partner;
        self
    }
}

impl RenderOnce for CodeText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, partner, .. } = self;

        let pieces = pieces_of(&line, partner.as_ref());
        let tone = word_tone_of(line.kind);
        div()
            .look(cn([
                Look::new().font_family(MONO),
                Look::new().flex().whitespace_nowrap(),
            ]))
            .children(
                pieces
                    .into_iter()
                    .enumerate()
                    .map(|(index, piece)| PieceText::new(piece).key(index).tone(tone.clone())),
            )
    }
}

struct CodeLine {
    key: Key,
    line: DiffLine,
    partner: Option<DiffLine>,
    numbers: Numbers,
    is_resolved: bool,
}

component!(CodeLine);

impl CodeLine {
    #[track_caller]
    pub fn new(line: DiffLine, numbers: Numbers) -> Self {
        Self {
            key: Key::here(),
            line,
            partner: None,
            numbers,
            is_resolved: false,
        }
    }

    pub fn partner(mut self, partner: Option<DiffLine>) -> Self {
        self.partner = partner;
        self
    }

    pub fn is_resolved(mut self, is_resolved: bool) -> Self {
        self.is_resolved = is_resolved;
        self
    }
}

impl RenderOnce for CodeLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            line,
            partner,
            numbers,
            is_resolved,
            ..
        } = self;

        let kind = line_kind_of(&line, is_resolved);
        let look = cn([
            Look::new()
                .flex()
                .min_h_5()
                .items_stretch()
                .pr_3()
                .font_family(MONO)
                .text_xs()
                .line_height(rems(1.25)),
            line_tone_of(kind),
        ]);
        let sign_look = cn([
            Look::new()
                .w_4()
                .flex_shrink_0()
                .text_center()
                .select_none(),
            sign_tone_of(kind),
        ]);
        let sign = sign_of(kind);
        let spoken = spoken_kind_of(kind);
        let shows_both = numbers == Numbers::Both;
        let side_number = side_number_of(&line, numbers);
        let text = text_of(&line.text);
        div()
            .look(look)
            .map(|parent| {
                if shows_both {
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
            .map(|parent| {
                if is_resolved {
                    return parent.child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new().whitespace_nowrap(),
                            ]))
                            .when_some(text, |parent, text| parent.child(text)),
                    );
                }
                parent.child(CodeText::new(line.clone()).partner(partner.clone()))
            })
    }
}

struct EmptyCell {
    key: Key,
}

component!(EmptyCell);

impl EmptyCell {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmptyCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .min_h_5()
                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            )
            .data("aria-hidden", true)
    }
}

struct LinesView {
    key: Key,
    lines: Vec<DiffLine>,
    partners: HashMap<String, DiffLine>,
    layout: InlineDiffLayout,
}

component!(LinesView);

impl LinesView {
    #[track_caller]
    pub fn new(lines: Vec<DiffLine>, layout: InlineDiffLayout) -> Self {
        Self {
            key: Key::here(),
            lines,
            partners: Default::default(),
            layout,
        }
    }

    pub fn partners(mut self, partners: HashMap<String, DiffLine>) -> Self {
        self.partners = partners;
        self
    }
}

impl RenderOnce for LinesView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lines,
            partners,
            layout,
            ..
        } = self;

        if layout == InlineDiffLayout::Split {
            let rows = split_rows_of(&lines);
            return div()
                .look(Look::new().grid().w_fit().min_w_full().grid_cols(2))
                .children(rows.into_iter().flat_map(|row| {
                    Roots::new()
                        .map(|parent| {
                            if let Some(left) = row.left.clone() {
                                return parent.child(
                                    CodeLine::new(left.clone(), Numbers::Old)
                                        .partner(partner_of(&partners, &left))
                                        .is_resolved(false),
                                );
                            }
                            parent.child(EmptyCell::new())
                        })
                        .map(|parent| {
                            if let Some(right) = row.right.clone() {
                                return parent.child(
                                    CodeLine::new(right.clone(), Numbers::New)
                                        .partner(partner_of(&partners, &right))
                                        .is_resolved(false),
                                );
                            }
                            parent.child(EmptyCell::new())
                        })
                }))
                .into_any_element();
        }
        div()
            .look(Look::new().w_fit().min_w_full())
            .children(lines.iter().map(|line| {
                CodeLine::new(line.clone(), Numbers::Both)
                    .key(line.key.clone())
                    .partner(partner_of(&partners, line))
                    .is_resolved(false)
            }))
            .into_any_element()
    }
}

struct ResolvedLines {
    key: Key,
    lines: Vec<DiffLine>,
    decision: HunkDecision,
}

component!(ResolvedLines);

impl ResolvedLines {
    #[track_caller]
    pub fn new(lines: Vec<DiffLine>, decision: HunkDecision) -> Self {
        Self {
            key: Key::here(),
            lines,
            decision,
        }
    }
}

impl RenderOnce for ResolvedLines {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lines, decision, ..
        } = self;

        let kept = resolved_lines_of(&lines, decision);
        let numbers = resolved_numbers_of(decision);
        div()
            .look(Look::new().w_fit().min_w_full())
            .children(kept.into_iter().map(|line| {
                CodeLine::new(line.clone(), numbers)
                    .key(line.key.clone())
                    .partner(None)
                    .is_resolved(true)
            }))
    }
}

struct CodeScroller {
    key: Key,
    label: String,
    children: Vec<AnyElement>,
}

component!(CodeScroller);

impl CodeScroller {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl ParentElement for CodeScroller {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CodeScroller {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, children, ..
        } = self;

        html::tag()
            .look(
                Look::new()
                    .overflow_x_scroll()
                    .py_0p5()
                    .focus_visible(|look| {
                        look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset()
                    }),
            )
            .role(Role::Region)
            .aria_label(format!("Code, {label}"))
            .tabindex(0)
            .children(children)
    }
}

struct HunkBody {
    key: Key,
    body: BodyState,
    presence: PresenceRow,
    motion: PresenceMotion,
    lines: Vec<DiffLine>,
    partners: HashMap<String, DiffLine>,
    header: String,
}

component!(HunkBody);

impl HunkBody {
    #[track_caller]
    pub fn new(
        body: BodyState,
        presence: PresenceRow,
        motion: PresenceMotion,
        lines: Vec<DiffLine>,
    ) -> Self {
        Self {
            key: Key::here(),
            body,
            presence,
            motion,
            lines,
            partners: Default::default(),
            header: String::new(),
        }
    }

    pub fn partners(mut self, partners: HashMap<String, DiffLine>) -> Self {
        self.partners = partners;
        self
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = header.into();
        self
    }
}

impl RenderOnce for HunkBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            body,
            presence,
            motion,
            lines,
            partners,
            header,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(CodeScroller::new().label(header).map(|parent| {
                if let Some(decision) = body.decision {
                    return parent.child(ResolvedLines::new(lines.clone(), decision));
                }
                parent.child(LinesView::new(lines.clone(), body.layout).partners(partners.clone()))
            }))
            .carried(presence)
    }
}

struct DecisionChip {
    key: Key,
    decision: HunkDecision,
    presence: PresenceRow,
}

component!(DecisionChip);

impl DecisionChip {
    #[track_caller]
    pub fn new(decision: HunkDecision, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            decision,
            presence,
        }
    }
}

impl RenderOnce for DecisionChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            decision, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, CHIP_ENTER);
        let color = decision_color_of(decision);
        let word = decision_word_of(decision);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(Chip::new().color(css_color(color)).child(word))
            .carried(presence)
    }
}

struct HunkView {
    key: Key,
    lines: Vec<DiffLine>,
    partners: HashMap<String, DiffLine>,
    layout: InlineDiffLayout,
    decision: Option<HunkDecision>,
    on_decide: EventHandler<HunkDecision>,
    on_undo: EventHandler<()>,
}

component!(HunkView);

impl HunkView {
    #[track_caller]
    pub fn new(lines: Vec<DiffLine>, layout: InlineDiffLayout) -> Self {
        Self {
            key: Key::here(),
            lines,
            partners: Default::default(),
            layout,
            decision: None,
            on_decide: Callback::new(|_| {}),
            on_undo: Callback::new(|_| {}),
        }
    }

    pub fn partners(mut self, partners: HashMap<String, DiffLine>) -> Self {
        self.partners = partners;
        self
    }

    pub fn decision(mut self, decision: Option<HunkDecision>) -> Self {
        self.decision = decision;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(HunkDecision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }
}

impl RenderOnce for HunkView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            lines,
            partners,
            layout,
            decision,
            on_decide,
            on_undo,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let body_motion = body_motion_of(should_reduce_motion());
        let header = hunk_header_of(&lines);
        let label = hunk_label_of(&header, decision);
        let chips: Vec<HunkDecision> = decision.into_iter().collect();
        let chip_list = use_presence_list(
            window,
            cx,
            &chips,
            |shown: &HunkDecision| *shown,
            PresenceMode::PopLayout,
        );
        let chip_rows = chip_list.rows();
        let body = BodyState { decision, layout };
        let bodies = use_swap(window, cx, &body, body_key_of);
        let body_rows = bodies.rows();
        let is_decided = decision.is_some();
        div()
            .look(Look::new().flex().flex_col())
            .role(Role::Region)
            .aria_label(label)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.035))
                            .flex()
                            .min_h_8()
                            .items_center()
                            .gap_2()
                            .pl_3()
                            .pr_1p5()
                            .dark(|look| look.bg(theme().foreground.opacity(0.05))),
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
                            .child(header.clone()),
                    )
                    .children(chip_rows.into_iter().map(|row| {
                        DecisionChip::new(row.item, row.presence).key(format!("{:?}", row.key))
                    }))
                    .map(|parent| {
                        if is_decided {
                            return parent.child(
                                Button::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .h_6()
                                            .px_2(),
                                    )
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_undo.call(()))
                                    .child(RotateCcwIcon::new().look(Look::new().size_3p5()))
                                    .child("Undo"),
                            );
                        }
                        parent.child(
                            div()
                                .look(Look::new().flex().items_center().gap_1())
                                .child(
                                    Button::new()
                                        .look(Look::new().h_6().px_2())
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click({
                                            let on_decide = on_decide.clone();
                                            move |_| on_decide.call(HunkDecision::Accepted)
                                        })
                                        .child(
                                            CheckIcon::new().look(
                                                Look::new()
                                                    .text_color(theme().success_foreground)
                                                    .size_3p5(),
                                            ),
                                        )
                                        .child("Accept"),
                                )
                                .child(
                                    Button::new()
                                        .look(Look::new().h_6().px_2())
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| on_decide.call(HunkDecision::Rejected))
                                        .child(
                                            XIcon::new().look(
                                                Look::new()
                                                    .text_color(theme().destructive_ink)
                                                    .size_3p5(),
                                            ),
                                        )
                                        .child("Reject"),
                                ),
                        )
                    }),
            )
            .child(
                AnimatedSize::new().child(div().look(Look::new().relative()).children(
                    body_rows.into_iter().map(|row| {
                        HunkBody::new(row.item, row.presence, body_motion, lines.clone())
                            .key(row.key.clone())
                            .partners(partners.clone())
                            .header(header.clone())
                    }),
                )),
            )
    }
}

struct FoldRow {
    key: Key,
    lines: Vec<DiffLine>,
    is_open: bool,
    on_toggle: EventHandler<()>,
}

component!(FoldRow);

impl FoldRow {
    #[track_caller]
    pub fn new(lines: Vec<DiffLine>) -> Self {
        Self {
            key: Key::here(),
            lines,
            is_open: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for FoldRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lines,
            is_open,
            on_toggle,
            ..
        } = self;

        let label = fold_label_of(lines.len(), is_open);
        let swap_key = label.clone();
        let scroller_label = label.clone();
        div()
            .look(Look::new().flex().flex_col())
            .child(
                html::button()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .h_7()
                            .w_full()
                            .cursor_pointer()
                            .items_center()
                            .gap_2()
                            .pl_3()
                            .text_xs()
                            .line_height(rems(1.0))
                            .transition(Moves::COLORS, 150, Curve::Default)
                            .hover(|look| {
                                look.bg(theme().foreground.opacity(0.04))
                                    .text_color(theme().foreground)
                            })
                            .focus_visible(|look| {
                                look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset()
                            }),
                    )
                    .aria_expanded(is_open)
                    .on_click(move |_| on_toggle.call(()))
                    .child(ChevronsUpDownIcon::new().look(Look::new().size_3p5()))
                    .child(
                        Swap::new()
                            .swap_key(swap_key)
                            .content(move || label.clone()),
                    ),
            )
            .child(
                Fold::new().open(is_open).child(
                    CodeScroller::new().label(scroller_label).child(
                        div()
                            .look(Look::new().w_fit().min_w_full())
                            .children(lines.iter().map(|line| {
                                CodeLine::new(line.clone(), Numbers::Both)
                                    .key(line.key.clone())
                                    .partner(None)
                                    .is_resolved(false)
                            })),
                    ),
                ),
            )
    }
}

struct BlockRow {
    key: Key,
    block: DiffBlock,
    partners: HashMap<String, DiffLine>,
    layout: InlineDiffLayout,
    decision: Option<HunkDecision>,
    is_open: bool,
    on_toggle: EventHandler<String>,
    on_decide: EventHandler<(String, Option<HunkDecision>)>,
}

component!(BlockRow);

impl BlockRow {
    #[track_caller]
    pub fn new(block: DiffBlock, layout: InlineDiffLayout) -> Self {
        Self {
            key: Key::here(),
            block,
            partners: Default::default(),
            layout,
            decision: None,
            is_open: false,
            on_toggle: Callback::new(|_| {}),
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn partners(mut self, partners: HashMap<String, DiffLine>) -> Self {
        self.partners = partners;
        self
    }

    pub fn decision(mut self, decision: Option<HunkDecision>) -> Self {
        self.decision = decision;
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_decide(
        mut self,
        on_decide: impl Fn((String, Option<HunkDecision>)) + 'static,
    ) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for BlockRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            block,
            partners,
            layout,
            decision,
            is_open,
            on_toggle,
            on_decide,
            ..
        } = self;

        let fold_key = block.key.clone();
        if block.kind == BlockKind::Fold {
            return FoldRow::new(block.lines)
                .is_open(is_open)
                .on_toggle(move |()| on_toggle.call(fold_key.clone()))
                .into_any_element();
        }
        let decide_key = block.key.clone();
        let undo_key = block.key.clone();
        let decide = {
            let on_decide = on_decide.clone();
            move |next: HunkDecision| {
                let hunk_key = decide_key.clone();
                on_decide.call((hunk_key, Some(next)));
            }
        };
        let undo = move |()| {
            let hunk_key = undo_key.clone();
            on_decide.call((hunk_key, None));
        };
        HunkView::new(block.lines, layout)
            .partners(partners)
            .decision(decision)
            .on_decide(decide)
            .on_undo(undo)
            .into_any_element()
    }
}

fn toggle_fold(open_folds: Signal<Vec<String>>, key: &str) {
    let is_open = open_folds.read().iter().any(|candidate| candidate == key);
    if is_open {
        open_folds.write().retain(|candidate| candidate != key);
        return;
    }
    open_folds.write().push(key.to_string());
}

struct InlineDiff {
    key: Key,
    path: &'static str,
    before: &'static str,
    after: &'static str,
    layout: InlineDiffLayout,
    decisions: HashMap<String, HunkDecision>,
    on_decide: EventHandler<(String, Option<HunkDecision>)>,
}

component!(InlineDiff);

impl InlineDiff {
    #[track_caller]
    pub fn new(layout: InlineDiffLayout) -> Self {
        Self {
            key: Key::here(),
            path: "",
            before: "",
            after: "",
            layout,
            decisions: Default::default(),
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn path(mut self, path: &'static str) -> Self {
        self.path = path;
        self
    }

    pub fn before(mut self, before: &'static str) -> Self {
        self.before = before;
        self
    }

    pub fn after(mut self, after: &'static str) -> Self {
        self.after = after;
        self
    }

    pub fn decisions(mut self, decisions: HashMap<String, HunkDecision>) -> Self {
        self.decisions = decisions;
        self
    }

    pub fn on_decide(
        mut self,
        on_decide: impl Fn((String, Option<HunkDecision>)) + 'static,
    ) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for InlineDiff {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            path,
            before,
            after,
            layout,
            decisions,
            on_decide,
            ..
        } = self;

        let open_folds = use_signal(window, cx, Vec::<String>::new);
        let lines = diff_of(before, after);
        let partners = partners_of(&lines);
        let blocks = blocks_of(&lines, CONTEXT_LINES, MIN_FOLD);
        let counts = change_counts_of(&lines);
        let parts = path_parts_of(path);
        let folder = text_of(parts.folder);
        let name = parts.name;
        let open = open_folds();
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.02))
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded(theme().radius_lg)
                    .dark(|look| look.bg(theme().foreground.opacity(0.035))),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().px_3().py_2())
                    .child(
                        FileTextIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        html::sentence()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .when_some(folder, |parent, folder| parent.child(folder)),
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
                                    .look(Look::new().text_color(theme().success_foreground))
                                    .child(format!("+{}", counts.additions)),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().destructive_ink))
                                    .child(format!("−{}", counts.deletions)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new())
                    .aria_label(format!("Changes to {name}"))
                    .role(Role::Group)
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_px())
                            .children(blocks.into_iter().map(|block| {
                                BlockRow::new(block.clone(), layout)
                                    .key(block.key.clone())
                                    .decision(decisions.get(&block.key).copied())
                                    .is_open(open.contains(&block.key))
                                    .partners(partners.clone())
                                    .on_toggle({
                                        let open_folds = open_folds.clone();
                                        move |key: String| toggle_fold(open_folds, &key)
                                    })
                                    .on_decide({
                                        let on_decide = on_decide.clone();
                                        move |event| on_decide.call(event)
                                    })
                            })),
                    ),
            )
    }
}

const PATH: &str = "src/orders/checkout.ts";

const BEFORE: &str = r#"import { palletFee } from '../billing/pallet-fee';
import { vatFor } from '../billing/vat';
import { roundCents } from '../money';
import type { Cart, CartLine, Checkout } from './types';

const ORDER_PREFIX = 'BM';

export function orderNumberOf(cart: Cart) {
  const year = cart.date.slice(0, 4);
  const serial = String(cart.serial).padStart(5, '0');
  return `${ORDER_PREFIX}-${year}-${serial}`;
}

export function lineTotalOf(line: CartLine) {
  const total = line.unitPrice * line.quantity;
  return roundCents(total);
}

export function subtotalOf(cart: Cart) {
  let total = 0;
  for (const line of cart.lines) {
    total += lineTotalOf(line);
  }
  return roundCents(total);
}

export function shippingOf(cart: Cart) {
  const pallets = cart.lines.length;
  return palletFee({ pallets, date: cart.date });
}

export function discountOf(cart: Cart) {
  if (!cart.coupon) {
    return 0;
  }
  return cart.coupon.amount;
}

export function isEmptyCart(cart: Cart) {
  return cart.lines.length === 0;
}

export function itemCountOf(cart: Cart) {
  let count = 0;
  for (const line of cart.lines) {
    count += line.quantity;
  }
  return count;
}

export function checkoutOf(cart: Cart): Checkout {
  const subtotal = subtotalOf(cart);
  const shipping = shippingOf(cart);
  const discount = discountOf(cart);
  const vat = vatFor(subtotal + shipping);
  const total = subtotal + shipping + vat - discount;
  return { subtotal, shipping, discount, vat, total };
}"#;

const AFTER: &str = r#"import { palletFee } from '../billing/pallet-fee';
import { vatFor } from '../billing/vat';
import { roundCents } from '../money';
import type { Cart, CartLine, Checkout } from './types';

const ORDER_PREFIX = 'BM';
const UNITS_PER_PALLET = 40;

export function orderNumberOf(cart: Cart) {
  const year = cart.date.slice(0, 4);
  const serial = String(cart.serial).padStart(5, '0');
  return `${ORDER_PREFIX}-${year}-${serial}`;
}

export function lineTotalOf(line: CartLine) {
  const total = line.unitPrice * line.quantity;
  return roundCents(total);
}

export function subtotalOf(cart: Cart) {
  let total = 0;
  for (const line of cart.lines) {
    total += lineTotalOf(line);
  }
  return roundCents(total);
}

function palletsOf(cart: Cart) {
  const units = itemCountOf(cart);
  return Math.ceil(units / UNITS_PER_PALLET);
}

export function shippingOf(cart: Cart) {
  const pallets = palletsOf(cart);
  return palletFee({ pallets, date: cart.date });
}

export function discountOf(cart: Cart) {
  if (!cart.coupon) {
    return 0;
  }
  return Math.min(cart.coupon.amount, subtotalOf(cart));
}

export function isEmptyCart(cart: Cart) {
  return cart.lines.length === 0;
}

export function itemCountOf(cart: Cart) {
  let count = 0;
  for (const line of cart.lines) {
    count += line.quantity;
  }
  return count;
}

export function checkoutOf(cart: Cart): Checkout {
  const subtotal = subtotalOf(cart);
  const shipping = shippingOf(cart);
  const discount = discountOf(cart);
  const taxable = subtotal + shipping - discount;
  const vat = vatFor(taxable);
  const total = taxable + vat;
  return { subtotal, shipping, discount, vat, total };
}"#;

fn layouts() -> Vec<Segment> {
    vec![
        Segment::new(UNIFIED, "Unified"),
        Segment::new(SPLIT, "Split"),
    ]
}

fn layout_of(choice: InlineDiffLayout, is_wide: bool) -> InlineDiffLayout {
    if is_wide {
        return choice;
    }
    InlineDiffLayout::Unified
}

fn hunk_count_of(before: &str, after: &str) -> usize {
    let lines = diff_of(before, after);
    let blocks = blocks_of(&lines, CONTEXT_LINES, MIN_FOLD);
    let hunks = blocks.iter().filter(|block| block.kind == BlockKind::Hunk);
    hunks.count()
}

fn decided_words_of(decided: usize, total: usize) -> Vec<WordRollWord> {
    let value = decided as f64;
    let count_word = WordRollWord::node(
        "decided",
        decided.to_string(),
        MotionNumber::new().value(value).into_any_element(),
    );
    vec![
        count_word,
        "of".into(),
        total.to_string().into(),
        "hunks".into(),
        "decided".into(),
    ]
}

fn notice_of(decision: Option<HunkDecision>) -> &'static str {
    match decision {
        Some(HunkDecision::Accepted) => "Hunk accepted",
        Some(HunkDecision::Rejected) => "Hunk rejected",
        None => "Decision undone",
    }
}

fn apply_decision(
    decisions: Signal<HashMap<String, HunkDecision>>,
    hunk_key: String,
    decision: Option<HunkDecision>,
) {
    let Some(decision) = decision else {
        decisions.write().remove(&hunk_key);
        return;
    };
    decisions.write().insert(hunk_key, decision);
}

pub struct Review05 {
    key: Key,
}

component!(Review05);
ndekoui_gpui::default_new!(Review05);

#[allow(dead_code)]
impl Review05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layout_choice = use_signal(window, cx, || InlineDiffLayout::Unified);
        let decisions = use_signal(window, cx, HashMap::<String, HunkDecision>::new);
        let notice = use_signal(window, cx, String::new);
        let width_box = use_container_width(window, cx, 720.0);
        let is_wide = width_box.width() >= SPLIT_MIN_WIDTH;
        let choice = layout_choice();
        let layout = layout_of(choice, is_wide);
        let current = decisions();
        let hunk_count = use_hook(window, cx, || hunk_count_of(BEFORE, AFTER));
        let decided_words = decided_words_of(current.len(), hunk_count);
        let layout_presence = use_presence(window, cx, is_wide, LAYOUT_FADE);
        let layout_value = layout_key_of(choice);
        let decide = {
            let notice = notice.clone();
            move |(hunk_key, decision): (String, Option<HunkDecision>)| {
                apply_decision(decisions, hunk_key, decision);
                let message = notice_of(decision);
                notice.set(message.to_string());
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w(rems(52.0))
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_2()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(WordRoll::new().words(decided_words)),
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
                InlineDiff::new(layout)
                    .path(PATH)
                    .before(BEFORE)
                    .after(AFTER)
                    .decisions(current)
                    .on_decide(decide),
            )
            .child(LiveRegion::new().message(notice()))
            .child(width_box.probe())
    }
}
