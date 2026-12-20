use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, FileTextIcon, GripVerticalIcon};
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, MeasuredSize, PresenceMotion, PresenceRow, Target, Transition, use_measured_size,
    use_presence, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::use_timeouts::use_timeouts;
use crate::components::motion_presets::EASE_OUT_STRONG;
use crate::components::animated_size::AnimatedSize;
use crate::components::brand_tile::BrandTileSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::{Fold, Swap};
use crate::components::copy_button::CopyButton;
use crate::components::live_region::LiveRegion;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::switch::Switch;
use crate::components::toggle::ToggleSize;
use crate::components::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::parts::lab_tile::LabTile;
use self::parts::labs::LabId;
use self::parts::use_container_width::container_width_of;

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
fn key_target_of(key: &Key, percent: f64, step: f64, bounds: Bounds) -> Option<f64> {
    match key {
        Key::ArrowLeft => Some(percent + step),
        Key::ArrowRight => Some(percent - step),
        Key::Home => Some(bounds.min),
        Key::End => Some(bounds.max),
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

/// Where the pointer scripts take the id of the panel the handle sizes.
const PANEL_SLOT: &str = "__PANEL__";

const POINTER_SLOT: &str = "__POINTER__";

/// Keeps the pointer on the handle while it drags, even off its edges.
const CAPTURE: &str = r#"
const handle = document.querySelector(`[role="separator"][aria-controls="__PANEL__"]`);
handle?.setPointerCapture(__POINTER__);
"#;

/// Lets go of a pointer the handle holds.
const RELEASE: &str = r#"
const handle = document.querySelector(`[role="separator"][aria-controls="__PANEL__"]`);
if (handle?.hasPointerCapture(__POINTER__)) {
  handle.releasePointerCapture(__POINTER__);
}
"#;

fn run_pointer_script(script: &str, panel_id: &str, pointer_id: i32) {
    let pointer = pointer_id.to_string();
    let with_panel = script.replace(PANEL_SLOT, panel_id);
    let filled = with_panel.replace(POINTER_SLOT, &pointer);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&filled);
}

/// The share of the split right of the pointer, in percent.
async fn share_of(split: Option<Rc<MountedData>>, client_x: f64) -> Option<f64> {
    let split = split?;
    let rect = split.get_client_rect().await.ok()?;
    let right = rect.origin.x + rect.size.width;
    let from_right = right - client_x;
    let share = from_right / rect.size.width * 100.0;
    Some(share)
}

/// A line of the document, with its mark when changes show.
#[component]
fn DocumentLine(line: DiffLine, shows_gutter: bool) -> Element {
    let tone = line_tone_of(line.kind);
    let line_class = cn(&[LINE, tone]);
    let gutter_tone = gutter_tone_of(line.kind);
    let gutter_class = cn(&[GUTTER_MARK, gutter_tone]);
    let gutter = gutter_of(line.kind);
    let spoken = spoken_kind_of(line.kind);
    let heading = heading_text_of(line.text);
    let is_plain = heading.is_none();
    rsx! {
        li { class: line_class,
            if shows_gutter {
                span { "aria-hidden": "true", class: gutter_class, "{gutter}" }
            }
            span { class: "sr-only", "{spoken}" }
            if let Some(heading) = heading {
                span { class: "min-w-0 text-[15px] leading-6 font-semibold text-balance",
                    "{heading}"
                }
            }
            if is_plain {
                span { class: "min-w-0 text-[13px] leading-6", "{line.text}" }
            }
        }
    }
}

/// The document of one version, swapped in when the version or the
/// changes view changes.
#[component]
fn DocumentLines(content: PanelContent, presence: PresenceRow, reduces_motion: bool) -> Element {
    let motion = content_motion_of(reduces_motion);
    let presence = use_row_presence(presence, motion);
    let lines = lines_of(content);
    let shows_gutter = content.is_diffing;
    rsx! {
        ol {
            class: CONTENT_LIST,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            for (index, line) in lines.into_iter().enumerate() {
                DocumentLine { key: "{index}", line, shows_gutter }
            }
        }
    }
}

/// The check beside the version that was applied.
#[component]
fn AppliedCheck(is_applied: bool) -> Element {
    let presence = use_presence(is_applied, CHECK_POP);
    rsx! {
        if presence.is_mounted() {
            span {
                class: "text-success-foreground inline-flex",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                CheckIcon { class: "size-3", stroke_width: 2.5 }
            }
        }
    }
}

/// The artifact: its versions, a way to apply one, and its lines, marked
/// against the version before when changes show.
#[component]
fn ArtifactPanel(
    id: String,
    version_id: &'static str,
    on_version_change: EventHandler<&'static str>,
    #[props(!optional)] applied_id: Option<&'static str>,
    #[props(!optional)] applying_id: Option<&'static str>,
    on_apply: EventHandler<&'static str>,
    shows_changes: bool,
    on_shows_changes_change: EventHandler<bool>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let index = version_index_of(version_id);
    let version = version_at(index);
    let previous = previous_of(index);
    let has_previous = previous.is_some();
    let is_diffing = shows_changes && has_previous;
    let content = PanelContent {
        version,
        previous,
        is_diffing,
    };
    let documents = use_swap(&content, content_key_of);
    let rows = documents.rows();
    let apply_state = apply_state_of(version.id, applied_id, applying_id);
    let copy_text = version.lines.join("\n");
    let label = version.label;
    let copy_label = format!("Copy {label}");
    let section_label = format!("{TITLE}, {label}");
    let pressed_values = vec![version.id.to_string()];
    let change_version = move |values: Vec<String>| {
        let Some(next) = values.first() else {
            return;
        };
        let Some(found) = version_of(next) else {
            return;
        };
        on_version_change.call(found.id);
    };
    let apply = move |_: MouseEvent| on_apply.call(version.id);
    let is_switch_disabled = !has_previous;
    rsx! {
        section {
            id,
            aria_label: section_label,
            class: "flex min-w-0 flex-col gap-3",
            header { class: "flex flex-col gap-2.5",
                div { class: "flex min-w-0 items-center gap-2",
                    span { class: "keycap-3d text-muted-foreground inline-flex size-6 shrink-0 items-center justify-center rounded-md",
                        FileTextIcon { class: "size-3.5" }
                    }
                    h3 { class: "min-w-0 flex-1 truncate font-mono text-[13px]", "{TITLE}" }
                    CopyButton { text: copy_text, label: copy_label }
                    MorphButton {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        state: apply_state,
                        labels: MorphLabels::new("Apply", "Applying", "Applied"),
                        onclick: apply,
                    }
                }
                div { class: "flex flex-wrap items-center justify-between gap-2",
                    ToggleGroup {
                        aria_label: "Versions",
                        value: pressed_values,
                        on_value_change: change_version,
                        travel: true,
                        size: ToggleSize::Sm,
                        indicator_class: THUMB,
                        class: "bg-foreground/[0.05] rounded-lg p-0.5",
                        for candidate in VERSIONS {
                            VersionItem {
                                key: "{candidate.id}",
                                version: candidate,
                                applied_id,
                            }
                        }
                    }
                    label { class: "text-muted-foreground flex cursor-pointer items-center gap-2 text-xs",
                        "Changes"
                        Switch {
                            checked: is_diffing,
                            disabled: is_switch_disabled,
                            on_checked_change: on_shows_changes_change,
                        }
                    }
                }
            }
            AnimatedSize {
                div { class: "relative",
                    for row in rows {
                        DocumentLines {
                            key: "{row.key}",
                            content: row.item,
                            presence: row.presence,
                            reduces_motion,
                        }
                    }
                }
            }
            if !has_previous {
                p { class: "text-muted-foreground text-xs",
                    "The first version has nothing to compare with"
                }
            }
        }
    }
}

/// A version to pick, marked once applied.
#[component]
fn VersionItem(
    version: ArtifactVersion,
    #[props(!optional)] applied_id: Option<&'static str>,
) -> Element {
    let is_applied = applied_id == Some(version.id);
    let label = version_label_of(version, is_applied);
    rsx! {
        ToggleGroupItem {
            value: version.id,
            aria_label: label,
            class: "h-6 gap-1 rounded-md px-2.5 text-xs",
            "{version.label}"
            AppliedCheck { is_applied }
        }
    }
}

/// One turn of the conversation: a question, or an answer with the chip
/// of the version it wrote.
#[component]
fn TurnRow(
    turn: ChatTurn,
    version_id: &'static str,
    on_open_version: EventHandler<&'static str>,
) -> Element {
    let Some(turn_version_id) = turn.version_id else {
        return rsx! {
            li { class: "flex justify-end",
                p { class: USER_BUBBLE, "{turn.text}" }
            }
        };
    };
    let version = version_of(turn_version_id);
    let is_open = version_id == turn_version_id;
    let pressed = is_open.to_string();
    let tone = chip_tone_of(is_open);
    let chip_class = cn(&[CHIP, tone]);
    rsx! {
        li { class: "flex items-start gap-2",
            LabTile {
                lab: LabId::Anthropic,
                size: BrandTileSize::Sm,
                class: "mt-1",
            }
            div { class: "flex min-w-0 flex-col gap-1.5",
                p { class: "text-[13px] leading-relaxed", "{turn.text}" }
                if let Some(version) = version {
                    button {
                        r#type: "button",
                        aria_pressed: pressed,
                        onclick: move |_| on_open_version.call(version.id),
                        class: chip_class,
                        FileTextIcon { class: "size-3.5 shrink-0" }
                        span { class: "min-w-0 truncate font-mono", "{TITLE}" }
                        span { class: "text-muted-foreground shrink-0", "{version.label}" }
                    }
                }
            }
        }
    }
}

/// The conversation that wrote the artifact.
#[component]
fn ChatColumn(
    version_id: &'static str,
    on_open_version: EventHandler<&'static str>,
    class: &'static str,
) -> Element {
    let classes = cn(&[CHAT_COLUMN, class]);
    rsx! {
        ol { aria_label: "Conversation", class: classes,
            for turn in TURNS {
                TurnRow {
                    key: "{turn.id}",
                    turn,
                    version_id,
                    on_open_version,
                }
            }
        }
    }
}

/// A separator in the window splitter pattern: its value is the width of
/// the artifact panel.
#[component]
fn ResizeHandle(
    percent: f64,
    bounds: Bounds,
    panel_id: String,
    is_dragging: bool,
    on_resize: EventHandler<f64>,
    on_resize_end: EventHandler<()>,
    on_drag_start: EventHandler<()>,
    on_drag_move: EventHandler<f64>,
    on_reset: EventHandler<()>,
) -> Element {
    let value = percent.round();
    let value_text = format!("Artifact panel {value}% wide");
    let line_class = dragging_class_of(is_dragging, HANDLE_LINE, "bg-primary");
    let grip_class = dragging_class_of(is_dragging, HANDLE_GRIP, "scale-110");
    let capture_id = panel_id.clone();
    let release_id = panel_id.clone();
    let handle_keys = move |event: KeyboardEvent| {
        let modifiers = event.modifiers();
        let is_shift = modifiers.shift();
        let step = step_of(is_shift);
        let key = event.key();
        let target = key_target_of(&key, percent, step, bounds);
        let Some(target) = target else {
            return;
        };
        event.prevent_default();
        on_resize.call(target);
    };
    let start_drag = move |event: PointerEvent| {
        let pointer_id = event.pointer_id();
        run_pointer_script(CAPTURE, &capture_id, pointer_id);
        on_drag_start.call(());
    };
    let move_drag = move |event: PointerEvent| {
        if !is_dragging {
            return;
        }
        let client_x = event.client_coordinates().x;
        on_drag_move.call(client_x);
    };
    let end_drag = move |event: PointerEvent| {
        let pointer_id = event.pointer_id();
        run_pointer_script(RELEASE, &release_id, pointer_id);
        on_resize_end.call(());
    };
    rsx! {
        div {
            role: "separator",
            tabindex: "0",
            aria_orientation: "vertical",
            aria_controls: panel_id,
            aria_label: "Resize the artifact panel",
            aria_valuenow: "{value}",
            aria_valuemin: "{bounds.min}",
            aria_valuemax: "{bounds.max}",
            aria_valuetext: value_text,
            onkeydown: handle_keys,
            onkeyup: move |_| on_resize_end.call(()),
            onpointerdown: start_drag,
            onpointermove: move_drag,
            onpointerup: end_drag.clone(),
            onpointercancel: end_drag,
            ondoubleclick: move |_| on_reset.call(()),
            class: HANDLE,
            span { "aria-hidden": "true", class: line_class }
            span { "aria-hidden": "true", class: grip_class,
                GripVerticalIcon { class: "size-3" }
            }
        }
    }
}

/// A chat beside the artifact it writes, split by a handle that resizes
/// the panel; on a narrow piece the panel opens under the chat.
#[component]
pub fn Answer06() -> Element {
    let mut version_id = use_signal(|| "v3");
    let mut shows_changes = use_signal(|| true);
    let mut applied_id = use_signal(|| None::<&'static str>);
    let mut applying_id = use_signal(|| None::<&'static str>);
    let mut panel_percent = use_signal(|| DEFAULT_PANEL_PERCENT);
    let mut is_dragging = use_signal(|| false);
    let mut is_sheet_open = use_signal(|| false);
    let mut notice = use_signal(String::new);
    let mut split = use_signal(|| None::<Rc<MountedData>>);
    let root = use_measured_size();
    let panel_id = use_id();
    let timeouts = use_timeouts();
    let width = content_width_of(root.size());
    let is_split = width >= SPLIT_MIN_WIDTH;
    let bounds = bounds_of(width);
    let percent = clamp_percent(panel_percent(), bounds);
    let panel_style = format!("width:{percent}%");
    let root_class = dragging_class_of(is_dragging(), ROOT, "select-none");
    let current_version_id = version_id();
    let current_applied_id = applied_id();
    let current_applying_id = applying_id();
    let current_shows_changes = shows_changes();
    let is_open = is_sheet_open();
    let sheet_label = sheet_label_of(is_open);
    let sheet_expanded = is_open.to_string();
    let open_version = move |next_id: &'static str| {
        version_id.set(next_id);
        is_sheet_open.set(true);
        let message = showing_notice_of(next_id);
        notice.set(message);
    };
    let change_version = move |next_id: &'static str| {
        version_id.set(next_id);
        let message = showing_notice_of(next_id);
        notice.set(message);
    };
    let change_shows_changes = move |next: bool| {
        shows_changes.set(next);
        let message = shows_changes_notice_of(next);
        notice.set(message);
    };
    let apply = move |next_id: &'static str| {
        applying_id.set(Some(next_id));
        let finish = move || {
            applying_id.set(None);
            applied_id.set(Some(next_id));
            let label = version_label_for(next_id);
            notice.set(format!("Applied {label}"));
        };
        timeouts.schedule(finish, APPLYING_MS);
    };
    let resize = move |next: f64| {
        let clamped = clamp_percent(next, bounds);
        panel_percent.set(clamped);
    };
    let start_drag = move |_: ()| is_dragging.set(true);
    let move_drag = move |client_x: f64| {
        let element = split.cloned();
        spawn(async move {
            let share = share_of(element, client_x).await;
            let Some(share) = share else {
                return;
            };
            let clamped = clamp_percent(share, bounds);
            panel_percent.set(clamped);
        });
    };
    let end_resize = move |_: ()| {
        is_dragging.set(false);
        let rounded = percent.round();
        notice.set(format!("Artifact panel {rounded}% wide"));
    };
    let reset_size = move |_: ()| {
        let clamped = clamp_percent(DEFAULT_PANEL_PERCENT, bounds);
        panel_percent.set(clamped);
    };
    let toggle_sheet = move |_: MouseEvent| {
        let was_open = is_sheet_open();
        is_sheet_open.set(!was_open);
    };
    let split_panel_id = panel_id.clone();
    let handle_panel_id = panel_id.clone();
    let sheet_panel_id = panel_id.clone();
    let button_panel_id = panel_id;
    rsx! {
        div { class: root_class, onresize: move |event| root.measure(event),
            if is_split {
                div {
                    class: "flex h-[28rem] gap-1",
                    onmounted: move |event| split.set(Some(event.data())),
                    ChatColumn {
                        version_id: current_version_id,
                        on_open_version: open_version,
                        class: "min-h-0 flex-1 overflow-y-auto p-2",
                    }
                    ResizeHandle {
                        percent,
                        bounds,
                        panel_id: handle_panel_id,
                        is_dragging: is_dragging(),
                        on_resize: resize,
                        on_resize_end: end_resize,
                        on_drag_start: start_drag,
                        on_drag_move: move_drag,
                        on_reset: reset_size,
                    }
                    div { style: panel_style, class: PANEL_FRAME,
                        ArtifactPanel {
                            id: split_panel_id,
                            version_id: current_version_id,
                            on_version_change: change_version,
                            applied_id: current_applied_id,
                            applying_id: current_applying_id,
                            on_apply: apply,
                            shows_changes: current_shows_changes,
                            on_shows_changes_change: change_shows_changes,
                        }
                    }
                }
            }
            if !is_split {
                div { class: "flex flex-col gap-3",
                    ChatColumn {
                        version_id: current_version_id,
                        on_open_version: open_version,
                        class: "p-1",
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        aria_expanded: sheet_expanded,
                        aria_controls: button_panel_id,
                        onclick: toggle_sheet,
                        class: "self-center",
                        FileTextIcon {}
                        Swap { swap_key: sheet_label, "{sheet_label}" }
                    }
                    Fold { open: is_open,
                        div { class: "surface-raised flex flex-col gap-3 rounded-2xl p-3 pt-2",
                            span {
                                "aria-hidden": "true",
                                class: "bg-foreground/15 mx-auto h-1 w-9 rounded-full",
                            }
                            ArtifactPanel {
                                id: sheet_panel_id,
                                version_id: current_version_id,
                                on_version_change: change_version,
                                applied_id: current_applied_id,
                                applying_id: current_applying_id,
                                on_apply: apply,
                                shows_changes: current_shows_changes,
                                on_shows_changes_change: change_shows_changes,
                            }
                        }
                    }
                }
            }
            LiveRegion { message: notice() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
