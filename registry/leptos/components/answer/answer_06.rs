use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{CheckIcon, FileTextIcon, GripVerticalIcon};
use ndekoui_leptos::motion::{
    EASE_IN_OUT, MeasuredSize, PresenceMotion, PresenceRow, Target, Transition, use_measured_size,
    use_presence, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::brand_tile::BrandTileSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::switch::Switch;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;
use super::parts::use_container_width::container_width_of;

/// Below this width of the piece, the panel opens under the chat instead
/// of beside it.
const SPLIT_MIN_WIDTH: f64 = 640.0;

const CHAT_MIN_PX: f64 = 200.0;

const PANEL_MIN_PX: f64 = 300.0;

const DEFAULT_PANEL_PERCENT: f64 = 58.0;

const KEY_STEP: f64 = 2.0;

const SHIFT_STEP: f64 = 10.0;

const APPLYING_MS: u64 = 800;

/// The root's border box until it is measured: the 880 px the piece is
/// laid out for, plus the root's padding.
const FALLBACK_WIDTH: f64 = 904.0;

/// The root's `p-3` on both sides: the measure reads its border box, and
/// the layout follows its content box.
const ROOT_PADDING_PX: f64 = 24.0;

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const ROOT: &str = "bg-card hairline-ring ring-border w-full max-w-[60rem] rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PANEL_FRAME: &str = "bg-foreground/[0.02] dark:bg-foreground/[0.035] min-h-0 shrink-0 overflow-y-auto rounded-lg p-3";

const CONTENT_LIST: &str =
    "bg-foreground/[0.025] dark:bg-foreground/[0.04] flex flex-col rounded-lg p-2";

const LINE: &str = "flex gap-2 rounded-md px-1.5 py-0.5";

const GUTTER_MARK: &str = "w-3 shrink-0 text-center font-mono text-xs leading-6";

const CHAT_COLUMN: &str = "flex min-w-0 flex-col gap-3";

const USER_BUBBLE: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] max-w-[90%] rounded-xl px-3 py-1.5 text-[13px] leading-relaxed";

const CHIP: &str = "focus-visible:ring-ring/25 flex h-7 w-fit max-w-full cursor-pointer items-center gap-1.5 rounded-lg px-2 text-xs transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const HANDLE: &str = "group/handle focus-visible:ring-ring/25 relative flex w-3 shrink-0 cursor-col-resize touch-none items-center justify-center rounded-full outline-none focus-visible:ring-[3px]";

const HANDLE_LINE: &str = "bg-border group-hover/handle:bg-foreground/25 absolute inset-y-2 w-px transition-colors duration-150";

const HANDLE_GRIP: &str = "keycap-3d text-muted-foreground relative flex h-7 w-3.5 items-center justify-center rounded-full transition-[scale] duration-150 ease-(--ease-out-strong)";

const TITLE: &str = "pallet-fee-notice.md";

/// A version of the artifact: its lines of Markdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ArtifactVersion {
    id: &'static str,
    label: &'static str,
    lines: &'static [&'static str],
}

const VERSIONS: [ArtifactVersion; 3] = [
    ArtifactVersion {
        id: "v1",
        label: "v1",
        lines: &[
            "# A new pallet fee from 1 October",
            "Dear customer,",
            "From 1 October, Brightmoor bills bulk orders a flat fee of 18.40 EUR per pallet.",
            "This replaces the tiered pricing that applied to all orders until now.",
            "We made this change to keep bulk pricing simple and predictable.",
            "If you have questions, reply to this email or call your account manager.",
            "The Brightmoor team",
        ],
    },
    ArtifactVersion {
        id: "v2",
        label: "v2",
        lines: &[
            "# A new pallet fee from 1 October",
            "Dear customer,",
            "From 1 October, orders of 40 pallets or more are billed a flat 18.40 EUR per pallet.",
            "Orders under 40 pallets keep the tiered rate, from 15.90 EUR.",
            "Questions? Reply to this email or call your account manager.",
            "The Brightmoor team",
        ],
    },
    ArtifactVersion {
        id: "v3",
        label: "v3",
        lines: &[
            "# A new pallet fee from 1 October",
            "Dear customer,",
            "As announced on 2 September, orders of 40 pallets or more are billed a flat 18.40 EUR per pallet from 1 October.",
            "Orders under 40 pallets keep the tiered rate, from 15.90 EUR.",
            "Questions? Reply to this email or call your account manager.",
            "The Brightmoor team",
        ],
    },
];

/// A turn of the conversation. An answer names the version it wrote; a
/// question of the user names none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChatTurn {
    id: &'static str,
    text: &'static str,
    version_id: Option<&'static str>,
}

const TURNS: [ChatTurn; 6] = [
    ChatTurn {
        id: "ask-1",
        text: "Draft a short notice for customers about the pallet fee change.",
        version_id: None,
    },
    ChatTurn {
        id: "draft-1",
        text: "Here is a first draft.",
        version_id: Some("v1"),
    },
    ChatTurn {
        id: "ask-2",
        text: "Shorter, and say which orders keep the old rate.",
        version_id: None,
    },
    ChatTurn {
        id: "draft-2",
        text: "Shorter now, and it names the orders that keep the tiers.",
        version_id: Some("v2"),
    },
    ChatTurn {
        id: "ask-3",
        text: "Mention when we announced it.",
        version_id: None,
    },
    ChatTurn {
        id: "draft-3",
        text: "Added the announcement date to the first line.",
        version_id: Some("v3"),
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LineKind {
    Same,
    Added,
    Removed,
}

/// A line of the document, marked as kept, added or removed against the
/// version before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DiffLine {
    kind: LineKind,
    text: &'static str,
}

/// What the document shows: a version, plainly or against the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PanelContent {
    version: ArtifactVersion,
    previous: Option<ArtifactVersion>,
    is_diffing: bool,
}

/// The share of the split the panel may take, in percent.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    min: f64,
    max: f64,
}

const CONTENT_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FADE_TRANSITION: Transition = Transition::tween(0.15, EASE_IN_OUT);

const CONTENT_SWAP: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: CONTENT_TRANSITION,
    delay: 0.0,
    exit_transition: CONTENT_TRANSITION,
    exit_delay: 0.0,
};

const CONTENT_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

const CHECK_POP: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        ..Target::NONE
    },
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

fn content_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CONTENT_FADE;
    }
    CONTENT_SWAP
}

fn diff_line(kind: LineKind, text: &'static str) -> DiffLine {
    DiffLine { kind, text }
}

/// For each pair of positions, how many lines the rest of both versions
/// have in common.
fn common_lengths(before: &[&str], after: &[&str]) -> Vec<Vec<usize>> {
    let width = after.len() + 1;
    let height = before.len() + 1;
    let mut table = vec![vec![0; width]; height];
    for row in (0..before.len()).rev() {
        for column in (0..after.len()).rev() {
            let is_same = before[row] == after[column];
            if is_same {
                let diagonal = table[row + 1][column + 1];
                table[row][column] = diagonal + 1;
                continue;
            }
            let below = table[row + 1][column];
            let right = table[row][column + 1];
            table[row][column] = below.max(right);
        }
    }
    table
}

/// The lines of `after` against `before`: kept, added or removed, along
/// their longest common run.
fn line_diff_of(before: &[&'static str], after: &[&'static str]) -> Vec<DiffLine> {
    let table = common_lengths(before, after);
    let mut lines = Vec::new();
    let mut row = 0;
    let mut column = 0;
    while row < before.len() && column < after.len() {
        let is_same = before[row] == after[column];
        if is_same {
            lines.push(diff_line(LineKind::Same, after[column]));
            row += 1;
            column += 1;
            continue;
        }
        let kept_by_removing = table[row + 1][column];
        let kept_by_adding = table[row][column + 1];
        let removes_first = kept_by_removing >= kept_by_adding;
        if removes_first {
            lines.push(diff_line(LineKind::Removed, before[row]));
            row += 1;
            continue;
        }
        lines.push(diff_line(LineKind::Added, after[column]));
        column += 1;
    }
    while row < before.len() {
        lines.push(diff_line(LineKind::Removed, before[row]));
        row += 1;
    }
    while column < after.len() {
        lines.push(diff_line(LineKind::Added, after[column]));
        column += 1;
    }
    lines
}

fn plain_lines_of(version: ArtifactVersion) -> Vec<DiffLine> {
    let texts = version.lines.iter().copied();
    let lines = texts.map(|text| diff_line(LineKind::Same, text));
    lines.collect()
}

fn lines_of(content: PanelContent) -> Vec<DiffLine> {
    if !content.is_diffing {
        return plain_lines_of(content.version);
    }
    let Some(previous) = content.previous else {
        return plain_lines_of(content.version);
    };
    line_diff_of(previous.lines, content.version.lines)
}

/// The text of a `# heading` line, without its mark.
fn heading_text_of(text: &'static str) -> Option<&'static str> {
    let rest = text.strip_prefix('#')?;
    let trimmed = rest.trim_start();
    let has_space = trimmed.len() < rest.len();
    if !has_space {
        return None;
    }
    Some(trimmed)
}

fn line_tone_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Added => "bg-success/10",
        LineKind::Removed => "text-muted-foreground line-through decoration-muted-foreground/60",
    }
}

fn gutter_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Added => "+",
        LineKind::Removed => "−",
    }
}

fn gutter_tone_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Added => "text-success-foreground",
        LineKind::Removed => "text-destructive-ink",
    }
}

fn spoken_kind_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Added => "Added: ",
        LineKind::Removed => "Removed: ",
    }
}

fn apply_state_of(
    version_id: &str,
    applied_id: Option<&str>,
    applying_id: Option<&str>,
) -> MorphState {
    if applying_id == Some(version_id) {
        return MorphState::Busy;
    }
    if applied_id == Some(version_id) {
        return MorphState::Done;
    }
    MorphState::Idle
}

fn version_index_of(id: &str) -> Option<usize> {
    VERSIONS.iter().position(|version| version.id == id)
}

fn version_of(id: &str) -> Option<ArtifactVersion> {
    VERSIONS.into_iter().find(|version| version.id == id)
}

/// The version at `index`, or the first one when there is none.
fn version_at(index: Option<usize>) -> ArtifactVersion {
    let found = index.and_then(|index| VERSIONS.get(index));
    found.copied().unwrap_or(VERSIONS[0])
}

fn previous_of(index: Option<usize>) -> Option<ArtifactVersion> {
    let index = index?;
    let before = index.checked_sub(1)?;
    VERSIONS.get(before).copied()
}

fn content_key_of(content: &PanelContent) -> String {
    let id = content.version.id;
    let is_diffing = content.is_diffing;
    format!("{id}-{is_diffing}")
}

fn version_label_of(version: ArtifactVersion, is_applied: bool) -> String {
    let label = version.label;
    if is_applied {
        return format!("{label}, applied");
    }
    label.to_string()
}

fn version_label_for(version_id: &'static str) -> &'static str {
    let found = version_of(version_id);
    found.map_or(version_id, |version| version.label)
}

fn bounds_of(width: f64) -> Bounds {
    let safe_width = width.max(1.0);
    let panel_min = PANEL_MIN_PX / safe_width * 100.0;
    let chat_min = CHAT_MIN_PX / safe_width * 100.0;
    let panel_max = 100.0 - chat_min;
    let min = panel_min.ceil();
    let max = panel_max.floor();
    let kept_max = max.max(min);
    Bounds { min, max: kept_max }
}

fn clamp_percent(percent: f64, bounds: Bounds) -> f64 {
    let capped = bounds.max.min(percent);
    bounds.min.max(capped)
}

fn step_of(is_shift: bool) -> f64 {
    if is_shift {
        return SHIFT_STEP;
    }
    KEY_STEP
}

/// The width a key asks the panel for, or none for a key the handle does
/// not take.
fn key_target_of(key: &str, percent: f64, step: f64, bounds: Bounds) -> Option<f64> {
    match key {
        "ArrowLeft" => Some(percent + step),
        "ArrowRight" => Some(percent - step),
        "Home" => Some(bounds.min),
        "End" => Some(bounds.max),
        _ => None,
    }
}

/// The width the layout follows: the root's content box, or the fallback
/// until the root is measured.
fn content_width_of(size: Option<MeasuredSize>) -> f64 {
    let border_width = container_width_of(size, FALLBACK_WIDTH);
    border_width - ROOT_PADDING_PX
}

fn chip_tone_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-primary/10 text-primary-ink";
    }
    "bg-foreground/[0.05] hover:bg-foreground/[0.08]"
}

fn sheet_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide artifact";
    }
    "Show artifact"
}

fn dragging_class_of(is_dragging: bool, base: &str, dragging: &str) -> String {
    if is_dragging {
        return cn(&[base, dragging]);
    }
    base.to_string()
}

fn showing_notice_of(version_id: &'static str) -> String {
    let label = version_label_for(version_id);
    format!("Showing {label}")
}

fn shows_changes_notice_of(shows_changes: bool) -> String {
    if shows_changes {
        return "Changes against the previous version are marked".to_string();
    }
    "Changes hidden".to_string()
}

fn handle_of(event: &ev::PointerEvent) -> Option<HtmlElement> {
    let target = event.current_target()?;
    target.dyn_into::<HtmlElement>().ok()
}

/// Lets go of a pointer the handle holds.
fn release_pointer(event: &ev::PointerEvent) {
    let Some(handle) = handle_of(event) else {
        return;
    };
    let pointer_id = event.pointer_id();
    let has_capture = handle.has_pointer_capture(pointer_id);
    if has_capture {
        let _ = handle.release_pointer_capture(pointer_id);
    }
}

/// The text of a line: a heading without its mark, or a plain line.
fn line_text_of(text: &'static str) -> AnyView {
    if let Some(heading) = heading_text_of(text) {
        return view! {
            <span class="min-w-0 text-[15px] leading-6 font-semibold text-balance">{heading}</span>
        }
        .into_any();
    }
    view! { <span class="min-w-0 text-[13px] leading-6">{text}</span> }.into_any()
}

/// A text, or none when it is empty, so the element holds no text at all,
/// as React draws an empty string.
fn text_of(text: &'static str) -> Option<&'static str> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

/// A line of the document, with its mark when changes show.
#[component]
fn DocumentLine(line: DiffLine, shows_gutter: bool) -> impl IntoView {
    let tone = line_tone_of(line.kind);
    let line_class = cn(&[LINE, tone]);
    let gutter_tone = gutter_tone_of(line.kind);
    let gutter_class = cn(&[GUTTER_MARK, gutter_tone]);
    let gutter_text = gutter_of(line.kind);
    let gutter_mark = text_of(gutter_text);
    let spoken_text = spoken_kind_of(line.kind);
    let spoken = text_of(spoken_text);
    let gutter = shows_gutter.then(|| {
        view! {
            <span aria-hidden="true" class=gutter_class>
                {gutter_mark}
            </span>
        }
    });
    let text = line_text_of(line.text);
    view! {
        <li class=line_class>
            {gutter}
            <span class="sr-only">{spoken}</span>
            {text}
        </li>
    }
}

/// The document of one version, swapped in when the version or the
/// changes view changes.
#[component]
fn DocumentLines(
    content: PanelContent,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let lines = lines_of(content);
    let shows_gutter = content.is_diffing;
    let rows = lines
        .into_iter()
        .map(|line| view! { <DocumentLine line=line shows_gutter=shows_gutter /> })
        .collect_view();
    view! {
        <ol class=CONTENT_LIST style=move || presence.style() node_ref=presence.node()>
            {rows}
        </ol>
    }
}

/// The check beside the version that was applied.
#[component]
fn AppliedCheck(is_applied: Signal<bool>) -> impl IntoView {
    let presence = use_presence(is_applied, CHECK_POP);
    view! {
        <Show when=move || presence.is_mounted()>
            <span
                class="text-success-foreground inline-flex"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <CheckIcon class="size-3" stroke_width=2.5 />
            </span>
        </Show>
    }
}

/// A version to pick, marked once applied.
#[component]
fn VersionItem(
    version: ArtifactVersion,
    applied_id: Signal<Option<&'static str>>,
) -> impl IntoView {
    let is_applied = Signal::derive(move || applied_id.get() == Some(version.id));
    let label = move || version_label_of(version, is_applied.get());
    view! {
        <ToggleGroupItem
            value=version.id
            attr:aria-label=label
            class="h-6 gap-1 rounded-md px-2.5 text-xs"
        >
            {version.label}
            <AppliedCheck is_applied=is_applied />
        </ToggleGroupItem>
    }
}

/// The artifact: its versions, a way to apply one, and its lines, marked
/// against the version before when changes show.
#[component]
fn ArtifactPanel(
    id: String,
    version_id: Signal<&'static str>,
    on_version_change: Callback<&'static str>,
    applied_id: Signal<Option<&'static str>>,
    applying_id: Signal<Option<&'static str>>,
    on_apply: Callback<&'static str>,
    shows_changes: Signal<bool>,
    on_shows_changes_change: Callback<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let content_motion = Signal::derive(move || content_motion_of(should_reduce_motion.get()));
    let index = Memo::new(move |_| version_index_of(version_id.get()));
    let version = Memo::new(move |_| version_at(index.get()));
    let previous = Memo::new(move |_| previous_of(index.get()));
    let has_previous = Signal::derive(move || previous.with(Option::is_some));
    let is_diffing = Signal::derive(move || {
        let shows = shows_changes.get();
        let can_compare = has_previous.get();
        shows && can_compare
    });
    let content = Signal::derive(move || {
        let shown = version.get();
        let before = previous.get();
        let diffing = is_diffing.get();
        PanelContent {
            version: shown,
            previous: before,
            is_diffing: diffing,
        }
    });
    let documents = use_swap(content, content_key_of);
    let apply_state = Signal::derive(move || {
        let shown = version.get();
        let applied = applied_id.get();
        let applying = applying_id.get();
        apply_state_of(shown.id, applied, applying)
    });
    let copy_text = Signal::derive(move || {
        let shown = version.get();
        shown.lines.join("\n")
    });
    let copy_label = Signal::derive(move || {
        let label = version.get().label;
        format!("Copy {label}")
    });
    let section_label = move || {
        let label = version.get().label;
        format!("{TITLE}, {label}")
    };
    let pressed_values = Signal::derive(move || {
        let shown_id = version.get().id;
        vec![shown_id.to_string()]
    });
    let change_version = Callback::new(move |values: Vec<String>| {
        let Some(next) = values.first() else {
            return;
        };
        let Some(found) = version_of(next) else {
            return;
        };
        on_version_change.run(found.id);
    });
    let apply = Callback::new(move |_: ev::MouseEvent| {
        let shown_id = version.get_untracked().id;
        on_apply.run(shown_id);
    });
    let is_switch_disabled = Signal::derive(move || !has_previous.get());
    let has_no_previous = move || !has_previous.get();
    let items = move || {
        VERSIONS
            .into_iter()
            .map(|candidate| view! { <VersionItem version=candidate applied_id=applied_id /> })
            .collect_view()
    };
    view! {
        <section id=id aria-label=section_label class="flex min-w-0 flex-col gap-3">
            <header class="flex flex-col gap-2.5">
                <div class="flex min-w-0 items-center gap-2">
                    <span class="keycap-3d text-muted-foreground inline-flex size-6 shrink-0 items-center justify-center rounded-md">
                        <FileTextIcon class="size-3.5" />
                    </span>
                    <h3 class="min-w-0 flex-1 truncate font-mono text-[13px]">{TITLE}</h3>
                    <CopyButton text=copy_text label=copy_label />
                    <MorphButton
                        r#type="button"
                        size=ButtonSize::Sm
                        state=apply_state
                        labels=MorphLabels::new("Apply", "Applying", "Applied")
                        on_click=apply
                    />
                </div>
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <ToggleGroup
                        attr:aria-label="Versions"
                        value=pressed_values
                        on_value_change=change_version
                        travel=true
                        size=ToggleSize::Sm
                        indicator_class=THUMB
                        class="bg-foreground/[0.05] rounded-lg p-0.5"
                    >
                        {items}
                    </ToggleGroup>
                    <label class="text-muted-foreground flex cursor-pointer items-center gap-2 text-xs">
                        "Changes"
                        <Switch
                            checked=is_diffing
                            disabled=is_switch_disabled
                            on_checked_change=on_shows_changes_change
                        />
                    </label>
                </div>
            </header>
            <AnimatedSize>
                <div class="relative">
                    <For each=move || documents.rows() key=|row| row.key.clone() let:row>
                        <DocumentLines
                            content=row.item
                            presence=row.presence
                            motion=content_motion
                        />
                    </For>
                </div>
            </AnimatedSize>
            <Show when=has_no_previous>
                <p class="text-muted-foreground text-xs">
                    "The first version has nothing to compare with"
                </p>
            </Show>
        </section>
    }
}

/// One turn of the conversation: a question, or an answer with the chip
/// of the version it wrote.
#[component]
fn TurnRow(
    turn: ChatTurn,
    version_id: Signal<&'static str>,
    on_open_version: Callback<&'static str>,
) -> impl IntoView {
    let Some(turn_version_id) = turn.version_id else {
        return view! {
            <li class="flex justify-end">
                <p class=USER_BUBBLE>{turn.text}</p>
            </li>
        }
        .into_any();
    };
    let chip = version_of(turn_version_id).map(|version| {
        let is_open = Signal::derive(move || version_id.get() == turn_version_id);
        let pressed = move || is_open.get().to_string();
        let chip_class = move || {
            let tone = chip_tone_of(is_open.get());
            cn(&[CHIP, tone])
        };
        view! {
            <button
                type="button"
                aria-pressed=pressed
                on:click=move |_| on_open_version.run(version.id)
                class=chip_class
            >
                <FileTextIcon class="size-3.5 shrink-0" />
                <span class="min-w-0 truncate font-mono">{TITLE}</span>
                <span class="text-muted-foreground shrink-0">{version.label}</span>
            </button>
        }
    });
    view! {
        <li class="flex items-start gap-2">
            <LabTile lab=LabId::Anthropic size=BrandTileSize::Sm class="mt-1" />
            <div class="flex min-w-0 flex-col gap-1.5">
                <p class="text-[13px] leading-relaxed">{turn.text}</p>
                {chip}
            </div>
        </li>
    }
    .into_any()
}

/// The conversation that wrote the artifact.
#[component]
fn ChatColumn(
    version_id: Signal<&'static str>,
    on_open_version: Callback<&'static str>,
    class: &'static str,
) -> impl IntoView {
    let classes = cn(&[CHAT_COLUMN, class]);
    let turns = move || {
        TURNS
            .into_iter()
            .map(|turn| {
                view! {
                    <TurnRow turn=turn version_id=version_id on_open_version=on_open_version />
                }
            })
            .collect_view()
    };
    view! {
        <ol aria-label="Conversation" class=classes>
            {turns}
        </ol>
    }
}

/// A separator in the window splitter pattern: its value is the width of
/// the artifact panel.
#[component]
fn ResizeHandle(
    percent: Signal<f64>,
    bounds: Signal<Bounds>,
    panel_id: String,
    is_dragging: Signal<bool>,
    on_resize: Callback<f64>,
    on_resize_end: Callback<()>,
    on_drag_start: Callback<()>,
    on_drag_move: Callback<f64>,
    on_reset: Callback<()>,
) -> impl IntoView {
    let value = Signal::derive(move || percent.get().round());
    let value_now = move || value.get().to_string();
    let value_min = move || bounds.get().min.to_string();
    let value_max = move || bounds.get().max.to_string();
    let value_text = move || {
        let rounded = value.get();
        format!("Artifact panel {rounded}% wide")
    };
    let line_class = move || dragging_class_of(is_dragging.get(), HANDLE_LINE, "bg-primary");
    let grip_class = move || dragging_class_of(is_dragging.get(), HANDLE_GRIP, "scale-110");
    let handle_keys = move |event: ev::KeyboardEvent| {
        let is_shift = event.shift_key();
        let step = step_of(is_shift);
        let key = event.key();
        let current = percent.get_untracked();
        let current_bounds = bounds.get_untracked();
        let target = key_target_of(&key, current, step, current_bounds);
        let Some(target) = target else {
            return;
        };
        event.prevent_default();
        on_resize.run(target);
    };
    let start_drag = move |event: ev::PointerEvent| {
        if let Some(handle) = handle_of(&event) {
            let _ = handle.set_pointer_capture(event.pointer_id());
        }
        on_drag_start.run(());
    };
    let move_drag = move |event: ev::PointerEvent| {
        if !is_dragging.get_untracked() {
            return;
        }
        let client_x = f64::from(event.client_x());
        on_drag_move.run(client_x);
    };
    let end_drag = move |event: ev::PointerEvent| {
        release_pointer(&event);
        on_resize_end.run(());
    };
    view! {
        <div
            role="separator"
            tabindex="0"
            aria-orientation="vertical"
            aria-controls=panel_id
            aria-label="Resize the artifact panel"
            aria-valuenow=value_now
            aria-valuemin=value_min
            aria-valuemax=value_max
            aria-valuetext=value_text
            on:keydown=handle_keys
            on:keyup=move |_| on_resize_end.run(())
            on:pointerdown=start_drag
            on:pointermove=move_drag
            on:pointerup=end_drag
            on:pointercancel=end_drag
            on:dblclick=move |_| on_reset.run(())
            class=HANDLE
        >
            <span aria-hidden="true" class=line_class />
            <span aria-hidden="true" class=grip_class>
                <GripVerticalIcon class="size-3" />
            </span>
        </div>
    }
}

/// A chat beside the artifact it writes, split by a handle that resizes
/// the panel; on a narrow piece the panel opens under the chat.
#[component]
pub fn Answer06() -> impl IntoView {
    let version_id = RwSignal::new("v3");
    let shows_changes = RwSignal::new(true);
    let applied_id = RwSignal::new(None::<&'static str>);
    let applying_id = RwSignal::new(None::<&'static str>);
    let panel_percent = RwSignal::new(DEFAULT_PANEL_PERCENT);
    let is_dragging = RwSignal::new(false);
    let is_sheet_open = RwSignal::new(false);
    let notice = RwSignal::new(String::new());
    let root = use_measured_size();
    let split_ref = NodeRef::<Div>::new();
    let panel_id = StoredValue::new(use_id());
    let timeouts = use_timeouts();
    let width = Signal::derive(move || content_width_of(root.size()));
    let is_split = move || width.get() >= SPLIT_MIN_WIDTH;
    let bounds = Signal::derive(move || bounds_of(width.get()));
    let percent = Signal::derive(move || clamp_percent(panel_percent.get(), bounds.get()));
    let panel_style = move || {
        let width_percent = percent.get();
        format!("width:{width_percent}%")
    };
    let root_class = move || dragging_class_of(is_dragging.get(), ROOT, "select-none");
    let open_version = Callback::new(move |next_id: &'static str| {
        version_id.set(next_id);
        is_sheet_open.set(true);
        notice.set(showing_notice_of(next_id));
    });
    let change_version = Callback::new(move |next_id: &'static str| {
        version_id.set(next_id);
        notice.set(showing_notice_of(next_id));
    });
    let change_shows_changes = Callback::new(move |next: bool| {
        shows_changes.set(next);
        notice.set(shows_changes_notice_of(next));
    });
    let apply = Callback::new(move |next_id: &'static str| {
        applying_id.set(Some(next_id));
        let finish = move || {
            applying_id.set(None);
            applied_id.set(Some(next_id));
            let label = version_label_for(next_id);
            notice.set(format!("Applied {label}"));
        };
        timeouts.schedule(finish, APPLYING_MS);
    });
    let resize = Callback::new(move |next: f64| {
        let clamped = clamp_percent(next, bounds.get_untracked());
        panel_percent.set(clamped);
    });
    let start_drag = Callback::new(move |()| is_dragging.set(true));
    let move_drag = Callback::new(move |client_x: f64| {
        let Some(split) = split_ref.get_untracked() else {
            return;
        };
        let rect = split.get_bounding_client_rect();
        let from_right = rect.right() - client_x;
        let share = from_right / rect.width() * 100.0;
        resize.run(share);
    });
    let end_resize = Callback::new(move |()| {
        is_dragging.set(false);
        let rounded = percent.get_untracked().round();
        notice.set(format!("Artifact panel {rounded}% wide"));
    });
    let reset_size = Callback::new(move |()| resize.run(DEFAULT_PANEL_PERCENT));
    let toggle_sheet = Callback::new(move |_: ev::MouseEvent| {
        is_sheet_open.update(|is_open| *is_open = !*is_open);
    });
    let sheet_label = Signal::derive(move || {
        let label = sheet_label_of(is_sheet_open.get());
        label.to_string()
    });
    let sheet_expanded = move || is_sheet_open.get().to_string();
    let panel = move || {
        view! {
            <ArtifactPanel
                id=panel_id.get_value()
                version_id=version_id.into()
                on_version_change=change_version
                applied_id=applied_id.into()
                applying_id=applying_id.into()
                on_apply=apply
                shows_changes=shows_changes.into()
                on_shows_changes_change=change_shows_changes
            />
        }
        .into_any()
    };
    let sheet = move || {
        view! {
            <div class="flex flex-col gap-3">
                <ChatColumn
                    version_id=version_id.into()
                    on_open_version=open_version
                    class="p-1"
                />
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:aria-expanded=sheet_expanded
                    attr:aria-controls=panel_id.get_value()
                    on_click=toggle_sheet
                    class="self-center"
                >
                    <FileTextIcon />
                    <Swap swap_key=sheet_label>{move || sheet_label.get()}</Swap>
                </Button>
                <Fold open=is_sheet_open>
                    <div class="surface-raised flex flex-col gap-3 rounded-2xl p-3 pt-2">
                        <span
                            aria-hidden="true"
                            class="bg-foreground/15 mx-auto h-1 w-9 rounded-full"
                        />
                        {panel}
                    </div>
                </Fold>
            </div>
        }
        .into_any()
    };
    view! {
        <div node_ref=root.node() class=root_class>
            <Show when=is_split fallback=sheet>
                <div node_ref=split_ref class="flex h-[28rem] gap-1">
                    <ChatColumn
                        version_id=version_id.into()
                        on_open_version=open_version
                        class="min-h-0 flex-1 overflow-y-auto p-2"
                    />
                    <ResizeHandle
                        percent=percent
                        bounds=bounds
                        panel_id=panel_id.get_value()
                        is_dragging=is_dragging.into()
                        on_resize=resize
                        on_resize_end=end_resize
                        on_drag_start=start_drag
                        on_drag_move=move_drag
                        on_reset=reset_size
                    />
                    <div style=panel_style class=PANEL_FRAME>
                        {panel}
                    </div>
                </div>
            </Show>
            <LiveRegion message=notice />
        </div>
    }
}
