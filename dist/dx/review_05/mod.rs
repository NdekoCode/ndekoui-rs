use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronsUpDownIcon, FileTextIcon, RotateCcwIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::{WordRoll, WordRollWord};
use crate::components::motion_presets::EASE_OUT_STRONG;
use crate::components::words::count_of;
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::{Fold, Swap};
use crate::components::chip::Chip;
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

use self::parts::diff::{
    BlockKind, DiffBlock, DiffLine, LineKind, WordPiece, blocks_of, change_counts_of,
    hunk_header_of, line_diff_of, partners_of, word_diff_of,
};
use self::parts::path_parts::path_parts_of;
use self::parts::use_container_width::use_container_width;

/// What the reader decided for a hunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HunkDecision {
    Accepted,
    Rejected,
}

/// One column of code with both line numbers, or the old and new versions
/// side by side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineDiffLayout {
    Unified,
    Split,
}

/// Which line numbers a line shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Numbers {
    Both,
    Old,
    New,
}

/// A row of the split view: the old line on the left, the new one on the
/// right, either missing when the other side has more lines.
#[derive(Clone, PartialEq, Eq)]
struct SplitRow {
    key: String,
    left: Option<DiffLine>,
    right: Option<DiffLine>,
}

/// What a hunk's body draws: the open diff in a layout, or the kept lines
/// of a decision.
#[derive(Clone, Copy, PartialEq, Eq)]
struct BodyState {
    decision: Option<HunkDecision>,
    layout: InlineDiffLayout,
}

/// Two columns of code need this much of the piece; below it the view
/// stays unified.
const SPLIT_MIN_WIDTH: f64 = 640.0;

const CONTEXT_LINES: usize = 2;

const MIN_FOLD: usize = 4;

const NUMBER_CELL: &str =
    "text-muted-foreground/70 w-8 shrink-0 pe-1.5 text-end tabular-nums select-none";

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

fn line_tone_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Removed => "bg-destructive/10",
        LineKind::Added => "bg-success/10",
    }
}

fn word_tone_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Removed => "bg-destructive/25 rounded-[3px]",
        LineKind::Added => "bg-success/30 rounded-[3px]",
    }
}

fn sign_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => " ",
        LineKind::Removed => "−",
        LineKind::Added => "+",
    }
}

fn sign_tone_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "text-muted-foreground",
        LineKind::Removed => "text-destructive-ink",
        LineKind::Added => "text-success-foreground",
    }
}

/// What screen readers hear before a changed line; nothing for a kept one.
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

/// A text to draw, or none when it is empty, as React draws nothing then.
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

/// Adds the rows of the pending change, removed lines facing added ones.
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

/// Context sits on both sides; each run of removed lines faces the added
/// lines that replace it.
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

/// A piece of a line's text, marked when it changed.
#[component]
fn PieceText(piece: WordPiece, tone: &'static str) -> Element {
    let text = text_of(&piece.text);
    if piece.is_changed {
        return rsx! {
            span { class: tone,
                if let Some(text) = text {
                    "{text}"
                }
            }
        };
    }
    rsx! {
        span {
            if let Some(text) = text {
                "{text}"
            }
        }
    }
}

/// The text of a line, with the words that changed against its partner marked.
#[component]
fn CodeText(line: DiffLine, #[props(!optional)] partner: Option<DiffLine>) -> Element {
    let pieces = pieces_of(&line, partner.as_ref());
    let tone = word_tone_of(line.kind);
    rsx! {
        code { class: "whitespace-pre",
            for (index, piece) in pieces.into_iter().enumerate() {
                PieceText { key: "{index}", piece, tone }
            }
        }
    }
}

/// A line of the diff with its numbers, its sign and its text.
#[component]
fn CodeLine(
    line: DiffLine,
    #[props(!optional)] partner: Option<DiffLine>,
    numbers: Numbers,
    is_resolved: bool,
) -> Element {
    let kind = line_kind_of(&line, is_resolved);
    let class = cn(&[
        "flex min-h-5 items-stretch pe-3 font-mono text-xs leading-5",
        line_tone_of(kind),
    ]);
    let sign_class = cn(&["w-4 shrink-0 text-center select-none", sign_tone_of(kind)]);
    let sign = sign_of(kind);
    let spoken = spoken_kind_of(kind);
    let shows_both = numbers == Numbers::Both;
    let side_number = side_number_of(&line, numbers);
    let text = text_of(&line.text);
    rsx! {
        div { class,
            if shows_both {
                span { class: NUMBER_CELL,
                    if let Some(number) = line.old_number {
                        "{number}"
                    }
                }
                span { class: NUMBER_CELL,
                    if let Some(number) = line.new_number {
                        "{number}"
                    }
                }
            } else {
                span { class: NUMBER_CELL,
                    if let Some(number) = side_number {
                        "{number}"
                    }
                }
            }
            span { aria_hidden: "true", class: sign_class, "{sign}" }
            span { class: "sr-only",
                if let Some(spoken) = spoken {
                    "{spoken}"
                }
            }
            if is_resolved {
                code { class: "whitespace-pre",
                    if let Some(text) = text {
                        "{text}"
                    }
                }
            } else {
                CodeText { line: line.clone(), partner: partner.clone() }
            }
        }
    }
}

/// The blank cell facing a line that has no match on the other side.
#[component]
fn EmptyCell() -> Element {
    rsx! {
        div {
            aria_hidden: "true",
            class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] min-h-5",
        }
    }
}

/// The open lines of a hunk, in one column or side by side.
#[component]
fn LinesView(
    lines: Vec<DiffLine>,
    partners: HashMap<String, DiffLine>,
    layout: InlineDiffLayout,
) -> Element {
    if layout == InlineDiffLayout::Split {
        let rows = split_rows_of(&lines);
        return rsx! {
            div { class: "grid w-max min-w-full grid-cols-[repeat(2,minmax(max-content,1fr))]",
                for row in rows {
                    div { key: "{row.key}", class: "contents",
                        if let Some(left) = row.left.clone() {
                            CodeLine {
                                line: left.clone(),
                                partner: partner_of(&partners, &left),
                                numbers: Numbers::Old,
                                is_resolved: false,
                            }
                        } else {
                            EmptyCell {}
                        }
                        if let Some(right) = row.right.clone() {
                            CodeLine {
                                line: right.clone(),
                                partner: partner_of(&partners, &right),
                                numbers: Numbers::New,
                                is_resolved: false,
                            }
                        } else {
                            EmptyCell {}
                        }
                    }
                }
            }
        };
    }
    rsx! {
        div { class: "w-max min-w-full",
            for line in lines.iter() {
                CodeLine {
                    key: "{line.key}",
                    line: line.clone(),
                    partner: partner_of(&partners, line),
                    numbers: Numbers::Both,
                    is_resolved: false,
                }
            }
        }
    }
}

/// The lines a decided hunk keeps, without signs to compare.
#[component]
fn ResolvedLines(lines: Vec<DiffLine>, decision: HunkDecision) -> Element {
    let kept = resolved_lines_of(&lines, decision);
    let numbers = resolved_numbers_of(decision);
    rsx! {
        div { class: "w-max min-w-full",
            for line in kept {
                CodeLine {
                    key: "{line.key}",
                    line: line.clone(),
                    partner: None,
                    numbers,
                    is_resolved: true,
                }
            }
        }
    }
}

/// Long lines scroll sideways inside their own block, so the header and its
/// buttons stay in view.
#[component]
fn CodeScroller(label: String, children: Element) -> Element {
    rsx! {
        div {
            role: "region",
            aria_label: "Code, {label}",
            tabindex: "0",
            class: "focus-visible:ring-ring/25 overflow-x-auto py-0.5 outline-none focus-visible:ring-[3px] focus-visible:ring-inset",
            {children}
        }
    }
}

/// The body of a hunk in one state, entering and leaving its place.
#[component]
fn HunkBody(
    body: BodyState,
    presence: PresenceRow,
    motion: PresenceMotion,
    lines: Vec<DiffLine>,
    partners: HashMap<String, DiffLine>,
    header: String,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            CodeScroller { label: header,
                if let Some(decision) = body.decision {
                    ResolvedLines { lines: lines.clone(), decision }
                } else {
                    LinesView {
                        lines: lines.clone(),
                        partners: partners.clone(),
                        layout: body.layout,
                    }
                }
            }
        }
    }
}

/// The chip of a decision, popping in beside the header.
#[component]
fn DecisionChip(decision: HunkDecision, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, CHIP_ENTER);
    let color = decision_color_of(decision);
    let word = decision_word_of(decision);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Chip { color, "{word}" }
        }
    }
}

/// A hunk with its header, its decision buttons and its code, which swaps
/// for the kept lines once decided.
#[component]
fn HunkView(
    lines: Vec<DiffLine>,
    partners: HashMap<String, DiffLine>,
    layout: InlineDiffLayout,
    #[props(!optional)] decision: Option<HunkDecision>,
    on_decide: EventHandler<HunkDecision>,
    on_undo: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let body_motion = body_motion_of(should_reduce_motion());
    let header = hunk_header_of(&lines);
    let label = hunk_label_of(&header, decision);
    let chips: Vec<HunkDecision> = decision.into_iter().collect();
    let chip_list = use_presence_list(
        &chips,
        |shown: &HunkDecision| *shown,
        PresenceMode::PopLayout,
    );
    let chip_rows = chip_list.rows();
    let body = BodyState { decision, layout };
    let bodies = use_swap(&body, body_key_of);
    let body_rows = bodies.rows();
    let is_decided = decision.is_some();
    rsx! {
        section { aria_label: label, class: "flex flex-col",
            header { class: "bg-foreground/[0.035] dark:bg-foreground/[0.05] flex min-h-8 items-center gap-2 ps-3 pe-1.5",
                span { class: "text-muted-foreground min-w-0 flex-1 truncate font-mono text-xs",
                    "{header}"
                }
                for row in chip_rows {
                    DecisionChip {
                        key: "{row.key:?}",
                        decision: row.item,
                        presence: row.presence,
                    }
                }
                if is_decided {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_undo.call(()),
                        class: "text-muted-foreground h-6 px-2",
                        RotateCcwIcon { class: "size-3.5" }
                        "Undo"
                    }
                } else {
                    span { class: "flex items-center gap-1",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_decide.call(HunkDecision::Accepted),
                            class: "h-6 px-2",
                            CheckIcon { class: "text-success-foreground size-3.5" }
                            "Accept"
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_decide.call(HunkDecision::Rejected),
                            class: "h-6 px-2",
                            XIcon { class: "text-destructive-ink size-3.5" }
                            "Reject"
                        }
                    }
                }
            }
            AnimatedSize {
                div { class: "relative",
                    for row in body_rows {
                        HunkBody {
                            key: "{row.key}",
                            body: row.item,
                            presence: row.presence,
                            motion: body_motion,
                            lines: lines.clone(),
                            partners: partners.clone(),
                            header: header.clone(),
                        }
                    }
                }
            }
        }
    }
}

/// A run of unchanged lines folded behind a button that shows them.
#[component]
fn FoldRow(lines: Vec<DiffLine>, is_open: bool, on_toggle: EventHandler<()>) -> Element {
    let label = fold_label_of(lines.len(), is_open);
    let swap_key = label.clone();
    let scroller_label = label.clone();
    rsx! {
        div { class: "flex flex-col",
            button {
                r#type: "button",
                aria_expanded: "{is_open}",
                onclick: move |_| on_toggle.call(()),
                class: "text-muted-foreground hover:bg-foreground/[0.04] hover:text-foreground focus-visible:ring-ring/25 flex h-7 w-full cursor-pointer items-center gap-2 ps-3 text-xs transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-inset",
                ChevronsUpDownIcon { class: "size-3.5" }
                Swap { swap_key, "{label}" }
            }
            Fold { open: is_open,
                CodeScroller { label: scroller_label,
                    div { class: "w-max min-w-full",
                        for line in lines.iter() {
                            CodeLine {
                                key: "{line.key}",
                                line: line.clone(),
                                partner: None,
                                numbers: Numbers::Both,
                                is_resolved: false,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A block of the diff: a fold of unchanged lines, or a hunk taking a
/// decision.
#[component]
fn BlockRow(
    block: DiffBlock,
    partners: HashMap<String, DiffLine>,
    layout: InlineDiffLayout,
    #[props(!optional)] decision: Option<HunkDecision>,
    is_open: bool,
    on_toggle: EventHandler<String>,
    on_decide: EventHandler<(String, Option<HunkDecision>)>,
) -> Element {
    let fold_key = block.key.clone();
    if block.kind == BlockKind::Fold {
        return rsx! {
            FoldRow {
                lines: block.lines,
                is_open,
                on_toggle: move |()| on_toggle.call(fold_key.clone()),
            }
        };
    }
    let decide_key = block.key.clone();
    let undo_key = block.key.clone();
    let decide = move |next: HunkDecision| {
        let hunk_key = decide_key.clone();
        on_decide.call((hunk_key, Some(next)));
    };
    let undo = move |()| {
        let hunk_key = undo_key.clone();
        on_decide.call((hunk_key, None));
    };
    rsx! {
        HunkView {
            lines: block.lines,
            partners,
            layout,
            decision,
            on_decide: decide,
            on_undo: undo,
        }
    }
}

fn toggle_fold(mut open_folds: Signal<Vec<String>>, key: &str) {
    let is_open = open_folds.read().iter().any(|candidate| candidate == key);
    if is_open {
        open_folds.write().retain(|candidate| candidate != key);
        return;
    }
    open_folds.write().push(key.to_string());
}

/// A file's diff, its hunks each taking a decision, the unchanged runs
/// between them folded.
#[component]
fn InlineDiff(
    path: &'static str,
    before: &'static str,
    after: &'static str,
    layout: InlineDiffLayout,
    decisions: HashMap<String, HunkDecision>,
    on_decide: EventHandler<(String, Option<HunkDecision>)>,
) -> Element {
    let open_folds = use_signal(Vec::<String>::new);
    let lines = diff_of(before, after);
    let partners = partners_of(&lines);
    let blocks = blocks_of(&lines, CONTEXT_LINES, MIN_FOLD);
    let counts = change_counts_of(&lines);
    let parts = path_parts_of(path);
    let folder = text_of(parts.folder);
    let name = parts.name;
    let open = open_folds();
    rsx! {
        div { class: "bg-foreground/[0.02] dark:bg-foreground/[0.035] flex flex-col overflow-hidden rounded-lg",
            div { class: "flex items-center gap-2 px-3 py-2",
                FileTextIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                span { class: "min-w-0 flex-1 truncate font-mono text-xs",
                    span { class: "text-muted-foreground",
                        if let Some(folder) = folder {
                            "{folder}"
                        }
                    }
                    "{name}"
                }
                span { class: "flex shrink-0 items-center gap-1.5 font-mono text-xs tabular-nums",
                    span { class: "text-success-foreground", "+{counts.additions}" }
                    span { class: "text-destructive-ink", "−{counts.deletions}" }
                }
            }
            div { aria_label: "Changes to {name}", role: "group",
                div { class: "flex min-w-0 flex-col gap-px",
                    for block in blocks {
                        BlockRow {
                            key: "{block.key}",
                            decision: decisions.get(&block.key).copied(),
                            is_open: open.contains(&block.key),
                            block: block.clone(),
                            partners: partners.clone(),
                            layout,
                            on_toggle: move |key: String| toggle_fold(open_folds, &key),
                            on_decide,
                        }
                    }
                }
            }
        }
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
        rsx! {
            MotionNumber { value }
        },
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
    mut decisions: Signal<HashMap<String, HunkDecision>>,
    hunk_key: String,
    decision: Option<HunkDecision>,
) {
    let Some(decision) = decision else {
        decisions.write().remove(&hunk_key);
        return;
    };
    decisions.write().insert(hunk_key, decision);
}

/// A file's diff split into hunks the reader accepts or rejects one by
/// one, each settling to the lines it keeps, with unchanged runs folded
/// and a split view when the piece is wide enough.
#[component]
pub fn Review05() -> Element {
    let mut layout_choice = use_signal(|| InlineDiffLayout::Unified);
    let decisions = use_signal(HashMap::<String, HunkDecision>::new);
    let mut notice = use_signal(String::new);
    let width_box = use_container_width(720.0);
    let is_wide = width_box.width() >= SPLIT_MIN_WIDTH;
    let choice = layout_choice();
    let layout = layout_of(choice, is_wide);
    let current = decisions();
    let hunk_count = use_hook(|| hunk_count_of(BEFORE, AFTER));
    let decided_words = decided_words_of(current.len(), hunk_count);
    let layout_presence = use_presence(is_wide, LAYOUT_FADE);
    let layout_value = layout_key_of(choice);
    let decide = move |(hunk_key, decision): (String, Option<HunkDecision>)| {
        apply_decision(decisions, hunk_key, decision);
        let message = notice_of(decision);
        notice.set(message.to_string());
    };
    rsx! {
        div {
            "data-ndekoui-width": width_box.mark(),
            onmounted: move |event| width_box.on_mounted(event),
            class: "bg-card hairline-ring ring-border flex w-full max-w-[52rem] flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex flex-wrap items-center justify-between gap-x-3 gap-y-2 px-1",
                span { class: "text-muted-foreground text-xs",
                    WordRoll { words: decided_words }
                }
                if layout_presence.is_mounted() {
                    span {
                        class: "flex",
                        style: layout_presence.style(),
                        "data-ndekoui-presence": layout_presence.mark(),
                        onmounted: move |event| layout_presence.on_mounted(event),
                        Segments {
                            value: layout_value,
                            segments: layouts(),
                            on_value_change: move |value: String| layout_choice.set(layout_from(&value)),
                            label: "Diff layout",
                            class: "w-40",
                        }
                    }
                }
            }
            InlineDiff {
                path: PATH,
                before: BEFORE,
                after: AFTER,
                layout,
                decisions: current,
                on_decide: decide,
            }
            LiveRegion { message: notice() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
