use std::collections::HashMap;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronsUpDownIcon, FileTextIcon, RotateCcwIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

fn piece_view_of(piece: WordPiece, kind: LineKind) -> AnyView {
    let text = text_of(&piece.text);
    if piece.is_changed {
        let tone = word_tone_of(kind);
        return view! { <span class=tone>{text}</span> }.into_any();
    }
    view! { <span>{text}</span> }.into_any()
}

/// The text of a line, with the words that changed against its partner marked.
#[component]
fn CodeText(line: DiffLine, partner: Option<DiffLine>) -> impl IntoView {
    let pieces = pieces_of(&line, partner.as_ref());
    let kind = line.kind;
    let shown = pieces
        .into_iter()
        .map(|piece| piece_view_of(piece, kind))
        .collect_view();
    view! { <code class="whitespace-pre">{shown}</code> }
}

fn number_cells_of(line: &DiffLine, numbers: Numbers) -> AnyView {
    if numbers == Numbers::Both {
        let old_number = line.old_number;
        let new_number = line.new_number;
        return view! {
            <span class=NUMBER_CELL>{old_number}</span>
            <span class=NUMBER_CELL>{new_number}</span>
        }
        .into_any();
    }
    let side_number = side_number_of(line, numbers);
    view! { <span class=NUMBER_CELL>{side_number}</span> }.into_any()
}

fn code_view_of(line: DiffLine, partner: Option<DiffLine>, is_resolved: bool) -> AnyView {
    if is_resolved {
        let text = text_of(&line.text);
        return view! { <code class="whitespace-pre">{text}</code> }.into_any();
    }
    view! { <CodeText line=line partner=partner /> }.into_any()
}

/// A line of the diff with its numbers, its sign and its text.
#[component]
fn CodeLine(
    line: DiffLine,
    partner: Option<DiffLine>,
    numbers: Numbers,
    is_resolved: bool,
) -> impl IntoView {
    let kind = line_kind_of(&line, is_resolved);
    let class = cn(&[
        "flex min-h-5 items-stretch pe-3 font-mono text-xs leading-5",
        line_tone_of(kind),
    ]);
    let sign_class = cn(&["w-4 shrink-0 text-center select-none", sign_tone_of(kind)]);
    let numbers_view = number_cells_of(&line, numbers);
    let spoken = spoken_kind_of(kind);
    let code = code_view_of(line, partner, is_resolved);
    view! {
        <div class=class>
            {numbers_view}
            <span aria-hidden="true" class=sign_class>
                {sign_of(kind)}
            </span>
            <span class="sr-only">{spoken}</span>
            {code}
        </div>
    }
}

/// The blank cell facing a line that has no match on the other side.
#[component]
fn EmptyCell() -> impl IntoView {
    view! {
        <div
            aria-hidden="true"
            class="bg-foreground/[0.03] dark:bg-foreground/[0.05] min-h-5"
        ></div>
    }
}

fn side_view_of(
    line: Option<DiffLine>,
    partners: &HashMap<String, DiffLine>,
    numbers: Numbers,
) -> AnyView {
    let Some(line) = line else {
        return view! { <EmptyCell /> }.into_any();
    };
    let partner = partners.get(&line.key).cloned();
    view! { <CodeLine line=line partner=partner numbers=numbers is_resolved=false /> }.into_any()
}

fn split_view_of(lines: &[DiffLine], partners: &HashMap<String, DiffLine>) -> AnyView {
    let rows = split_rows_of(lines);
    let shown = rows
        .into_iter()
        .map(|row| {
            let left = side_view_of(row.left, partners, Numbers::Old);
            let right = side_view_of(row.right, partners, Numbers::New);
            view! { <div class="contents">{left} {right}</div> }
        })
        .collect_view();
    view! {
        <div class="grid w-max min-w-full grid-cols-[repeat(2,minmax(max-content,1fr))]">
            {shown}
        </div>
    }
    .into_any()
}

fn lines_view_of(
    lines: &[DiffLine],
    partners: &HashMap<String, DiffLine>,
    layout: InlineDiffLayout,
) -> AnyView {
    if layout == InlineDiffLayout::Split {
        return split_view_of(lines, partners);
    }
    let shown = lines
        .iter()
        .map(|line| {
            let partner = partners.get(&line.key).cloned();
            let line = line.clone();
            view! { <CodeLine line=line partner=partner numbers=Numbers::Both is_resolved=false /> }
        })
        .collect_view();
    view! { <div class="w-max min-w-full">{shown}</div> }.into_any()
}

fn resolved_view_of(lines: &[DiffLine], decision: HunkDecision) -> AnyView {
    let kept = resolved_lines_of(lines, decision);
    let numbers = resolved_numbers_of(decision);
    let shown = kept
        .into_iter()
        .map(|line| {
            view! { <CodeLine line=line partner=None numbers=numbers is_resolved=true /> }
        })
        .collect_view();
    view! { <div class="w-max min-w-full">{shown}</div> }.into_any()
}

/// Long lines scroll sideways inside their own block, so the header and its
/// buttons stay in view.
#[component]
fn CodeScroller(#[prop(into)] label: Signal<String>, children: Children) -> impl IntoView {
    let region_label = move || format!("Code, {}", label.get());
    view! {
        <div
            role="region"
            aria-label=region_label
            tabindex="0"
            class="focus-visible:ring-ring/25 overflow-x-auto py-0.5 outline-none focus-visible:ring-[3px] focus-visible:ring-inset"
        >
            {children()}
        </div>
    }
}

/// The body of a hunk in one state, entering and leaving its place.
#[component]
fn HunkBody(
    body: BodyState,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    lines: StoredValue<Vec<DiffLine>>,
    partners: StoredValue<HashMap<String, DiffLine>>,
    header: StoredValue<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let shown = lines.with_value(|all| {
        let Some(decision) = body.decision else {
            return partners.with_value(|pairs| lines_view_of(all, pairs, body.layout));
        };
        resolved_view_of(all, decision)
    });
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <CodeScroller label=header.get_value()>{shown}</CodeScroller>
        </div>
    }
}

/// The chip of a decision, popping in beside the header.
#[component]
fn DecisionChip(decision: HunkDecision, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, CHIP_ENTER);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <Chip color=decision_color_of(decision)>{decision_word_of(decision)}</Chip>
        </span>
    }
}

/// A hunk with its header, its decision buttons and its code, which swaps
/// for the kept lines once decided.
#[component]
fn HunkView(
    lines: Vec<DiffLine>,
    partners: StoredValue<HashMap<String, DiffLine>>,
    #[prop(into)] layout: Signal<InlineDiffLayout>,
    #[prop(into)] decision: Signal<Option<HunkDecision>>,
    on_decide: Callback<HunkDecision>,
    on_undo: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let body_motion = Signal::derive(move || body_motion_of(should_reduce_motion.get()));
    let header = hunk_header_of(&lines);
    let header_text = header.clone();
    let header_store = StoredValue::new(header.clone());
    let lines = StoredValue::new(lines);
    let label = move || hunk_label_of(&header, decision.get());
    let chips = Signal::derive(move || decision.get().into_iter().collect::<Vec<_>>());
    let chip_rows = use_presence_list(
        chips,
        |shown: &HunkDecision| *shown,
        PresenceMode::PopLayout,
    );
    let body = Signal::derive(move || BodyState {
        decision: decision.get(),
        layout: layout.get(),
    });
    let bodies = use_swap(body, body_key_of);
    let is_decided = move || decision.get().is_some();
    let undo = move |_: ev::MouseEvent| on_undo.run(());
    let accept = move |_: ev::MouseEvent| on_decide.run(HunkDecision::Accepted);
    let reject = move |_: ev::MouseEvent| on_decide.run(HunkDecision::Rejected);
    let choices = move || {
        view! {
            <span class="flex items-center gap-1">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=accept
                    class="h-6 px-2"
                >
                    <CheckIcon class="text-success-foreground size-3.5" />
                    "Accept"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=reject
                    class="h-6 px-2"
                >
                    <XIcon class="text-destructive-ink size-3.5" />
                    "Reject"
                </Button>
            </span>
        }
    };
    view! {
        <section aria-label=label class="flex flex-col">
            <header class="bg-foreground/[0.035] dark:bg-foreground/[0.05] flex min-h-8 items-center gap-2 ps-3 pe-1.5">
                <span class="text-muted-foreground min-w-0 flex-1 truncate font-mono text-xs">
                    {header_text}
                </span>
                <For each=move || chip_rows.rows() key=|row| row.key let:row>
                    <DecisionChip decision=row.item presence=row.presence />
                </For>
                <Show when=is_decided fallback=choices>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=undo
                        class="text-muted-foreground h-6 px-2"
                    >
                        <RotateCcwIcon class="size-3.5" />
                        "Undo"
                    </Button>
                </Show>
            </header>
            <AnimatedSize>
                <div class="relative">
                    <For each=move || bodies.rows() key=|row| row.key.clone() let:row>
                        <HunkBody
                            body=row.item
                            presence=row.presence
                            motion=body_motion
                            lines=lines
                            partners=partners
                            header=header_store
                        />
                    </For>
                </div>
            </AnimatedSize>
        </section>
    }
    .into_any()
}

/// A run of unchanged lines folded behind a button that shows them.
#[component]
fn FoldRow(
    lines: Vec<DiffLine>,
    #[prop(into)] is_open: Signal<bool>,
    on_toggle: Callback<()>,
) -> impl IntoView {
    let count = lines.len();
    let label = Signal::derive(move || fold_label_of(count, is_open.get()));
    let expanded = move || is_open.get().to_string();
    let toggle = move |_: ev::MouseEvent| on_toggle.run(());
    let shown = lines
        .into_iter()
        .map(|line| {
            view! { <CodeLine line=line partner=None numbers=Numbers::Both is_resolved=false /> }
        })
        .collect_view();
    view! {
        <div class="flex flex-col">
            <button
                type="button"
                aria-expanded=expanded
                on:click=toggle
                class="text-muted-foreground hover:bg-foreground/[0.04] hover:text-foreground focus-visible:ring-ring/25 flex h-7 w-full cursor-pointer items-center gap-2 ps-3 text-xs transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-inset"
            >
                <ChevronsUpDownIcon class="size-3.5" />
                <Swap swap_key=label>{move || label.get()}</Swap>
            </button>
            <Fold open=is_open>
                <CodeScroller label=label>
                    <div class="w-max min-w-full">{shown}</div>
                </CodeScroller>
            </Fold>
        </div>
    }
    .into_any()
}

fn block_view_of(
    block: DiffBlock,
    partners: StoredValue<HashMap<String, DiffLine>>,
    layout: Signal<InlineDiffLayout>,
    decisions: RwSignal<HashMap<String, HunkDecision>>,
    open_folds: RwSignal<Vec<String>>,
    on_decide: Callback<(String, Option<HunkDecision>)>,
) -> AnyView {
    let key = block.key;
    if block.kind == BlockKind::Fold {
        let fold_key = key.clone();
        let is_open = Signal::derive(move || open_folds.with(|open| open.contains(&fold_key)));
        let toggle = Callback::new(move |()| toggle_fold(open_folds, &key));
        return view! { <FoldRow lines=block.lines is_open=is_open on_toggle=toggle /> }.into_any();
    }
    let decided_key = key.clone();
    let undo_key = key.clone();
    let decision = Signal::derive(move || decisions.with(|all| all.get(&decided_key).copied()));
    let decide = Callback::new(move |decision: HunkDecision| {
        let hunk_key = key.clone();
        on_decide.run((hunk_key, Some(decision)));
    });
    let undo = Callback::new(move |()| {
        let hunk_key = undo_key.clone();
        on_decide.run((hunk_key, None));
    });
    view! {
        <HunkView
            lines=block.lines
            partners=partners
            layout=layout
            decision=decision
            on_decide=decide
            on_undo=undo
        />
    }
    .into_any()
}

fn toggle_fold(open_folds: RwSignal<Vec<String>>, key: &str) {
    let is_open = open_folds.with(|open| open.iter().any(|candidate| candidate == key));
    if is_open {
        open_folds.update(|open| open.retain(|candidate| candidate != key));
        return;
    }
    open_folds.update(|open| open.push(key.to_string()));
}

/// A file's diff, its hunks each taking a decision, the unchanged runs
/// between them folded.
#[component]
fn InlineDiff(
    path: &'static str,
    before: &'static str,
    after: &'static str,
    #[prop(into)] layout: Signal<InlineDiffLayout>,
    decisions: RwSignal<HashMap<String, HunkDecision>>,
    on_decide: Callback<(String, Option<HunkDecision>)>,
) -> impl IntoView {
    let open_folds = RwSignal::new(Vec::<String>::new());
    let lines = diff_of(before, after);
    let partners = StoredValue::new(partners_of(&lines));
    let blocks = blocks_of(&lines, CONTEXT_LINES, MIN_FOLD);
    let counts = change_counts_of(&lines);
    let parts = path_parts_of(path);
    let folder = text_of(parts.folder);
    let name = parts.name;
    let group_label = format!("Changes to {name}");
    let shown = blocks
        .into_iter()
        .map(|block| block_view_of(block, partners, layout, decisions, open_folds, on_decide))
        .collect_view();
    view! {
        <div class="bg-foreground/[0.02] dark:bg-foreground/[0.035] flex flex-col overflow-hidden rounded-lg">
            <div class="flex items-center gap-2 px-3 py-2">
                <FileTextIcon class="text-muted-foreground size-3.5 shrink-0" />
                <span class="min-w-0 flex-1 truncate font-mono text-xs">
                    <span class="text-muted-foreground">{folder}</span>
                    {name}
                </span>
                <span class="flex shrink-0 items-center gap-1.5 font-mono text-xs tabular-nums">
                    <span class="text-success-foreground">"+" {counts.additions}</span>
                    <span class="text-destructive-ink">"−" {counts.deletions}</span>
                </span>
            </div>
            <div aria-label=group_label role="group">
                <div class="flex min-w-0 flex-col gap-px">{shown}</div>
            </div>
        </div>
    }
    .into_any()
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

fn decided_words_of(decided: Memo<usize>, total: usize) -> Vec<WordRollWord> {
    let count = decided.get();
    let value = Signal::derive(move || decided.get() as f64);
    let count_word = WordRollWord::node("decided", count.to_string(), move || {
        view! { <MotionNumber value=value /> }
    });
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

/// A file's diff split into hunks the reader accepts or rejects one by
/// one, each settling to the lines it keeps, with unchanged runs folded
/// and a split view when the piece is wide enough.
#[component]
pub fn Review05() -> impl IntoView {
    let layout_choice = RwSignal::new(InlineDiffLayout::Unified);
    let decisions = RwSignal::new(HashMap::<String, HunkDecision>::new());
    let notice = RwSignal::new(String::new());
    let frame = NodeRef::<Div>::new();
    let width = use_container_width(frame, 720.0);
    let is_wide = Memo::new(move |_| width.get() >= SPLIT_MIN_WIDTH);
    let layout = Signal::derive(move || layout_of(layout_choice.get(), is_wide.get()));
    let hunk_count = hunk_count_of(BEFORE, AFTER);
    let decided_count = Memo::new(move |_| decisions.with(HashMap::len));
    let decided_words = Signal::derive(move || decided_words_of(decided_count, hunk_count));
    let layout_presence = use_presence(is_wide, LAYOUT_FADE);
    let layout_value = Signal::derive(move || layout_key_of(layout_choice.get()).to_string());
    let change_layout = Callback::new(move |value: String| layout_choice.set(layout_from(&value)));
    let decide = Callback::new(
        move |(hunk_key, decision): (String, Option<HunkDecision>)| {
            decisions.update(|current| {
                let Some(decision) = decision else {
                    current.remove(&hunk_key);
                    return;
                };
                current.insert(hunk_key, decision);
            });
            notice.set(notice_of(decision).to_string());
        },
    );
    view! {
        <div
            node_ref=frame
            class="bg-card hairline-ring ring-border flex w-full max-w-[52rem] flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 px-1">
                <span class="text-muted-foreground text-xs">
                    <WordRoll words=decided_words />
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
            </div>
            <InlineDiff
                path=PATH
                before=BEFORE
                after=AFTER
                layout=layout
                decisions=decisions
                on_decide=decide
            />
            <LiveRegion message=notice />
        </div>
    }
}
