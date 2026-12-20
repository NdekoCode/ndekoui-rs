use dioxus::prelude::*;
use ndekoui_dioxus::icons::{HistoryIcon, RedoIcon, RotateCcwIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{
    PRESS_LEAD_MS, hold, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::motion_presets::{fade_presence, row_presence_of};
use crate::components::words::{count_of, noun_of};
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chip::Chip;
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

use self::parts::path_parts::path_parts_of;
use self::parts::use_focus_hand_off::use_focus_hand_off;

/// A file a turn changed, with its line counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileChange {
    pub path: &'static str,
    pub added: usize,
    pub removed: usize,
}

/// The checkpoint saved at the start of a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub id: &'static str,
    /// The turn that made the checkpoint, as the person asked it.
    pub turn: &'static str,
    pub time: &'static str,
    /// The files that turn changed.
    pub changes: &'static [FileChange],
}

/// What a rewind puts back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RewindMode {
    #[default]
    Code,
    Both,
}

/// Where the card stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RewindState {
    pub selected_id: Option<&'static str>,
    pub now_id: &'static str,
    /// Where Now was before the first rewind, so Redo can go back there.
    pub redo_id: Option<&'static str>,
    pub mode: RewindMode,
    /// The mode the last rewind used.
    pub applied_mode: RewindMode,
}

/// The control a demonstration holds down: a row by its id, Rewind or Redo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckpointRewindPress {
    Rewind,
    Redo,
    Row(&'static str),
}

#[derive(Clone, Copy, PartialEq)]
struct RewindActions {
    select: Callback<&'static str>,
    set_mode: Callback<RewindMode>,
    rewind: Callback<()>,
    redo: Callback<()>,
}

/// Picks, rewinds and redoes from outside, for a demonstration.
#[derive(Clone, Copy, PartialEq)]
pub struct CheckpointRewindHandle {
    actions: CopyValue<Option<RewindActions>>,
}

impl CheckpointRewindHandle {
    pub fn select(&self, checkpoint_id: &'static str) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.select.call(checkpoint_id);
    }

    pub fn set_mode(&self, mode: RewindMode) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.set_mode.call(mode);
    }

    pub fn rewind(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.rewind.call(());
    }

    pub fn redo(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.redo.call(());
    }
}

/// A handle for a rewind card, kept for the life of the component.
fn use_checkpoint_rewind_handle() -> CheckpointRewindHandle {
    let actions = use_hook(|| CopyValue::new(None));
    CheckpointRewindHandle { actions }
}

/// A checkpoint and its place in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CheckpointEntry {
    index: usize,
    checkpoint: Checkpoint,
}

/// What the panel under the list shows.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PanelFace {
    key: &'static str,
    turn: &'static str,
    files: Vec<FileChange>,
    mode: RewindMode,
}

const ROW_PX: usize = 48;

const MAX_FILES: usize = 5;

const ROW: &str = "hover:bg-foreground/[0.03] has-[:focus-visible]:ring-ring/25 flex h-12 cursor-pointer items-center gap-2 rounded-lg ps-2 pe-24 transition-[background-color,opacity,scale] duration-150 ease-(--ease-out-strong) has-[:disabled]:cursor-default has-[:focus-visible]:ring-[3px] has-[:focus-visible]:ring-inset";

const DOT: &str = "ring-card size-2 rounded-full ring-4 transition-colors duration-150";

const ROW_PRESSED: &str = "scale-[0.985] bg-foreground/[0.06]";

const HINT: &str = "text-muted-foreground px-1 py-3 text-xs leading-5";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn modes() -> Vec<Segment> {
    vec![
        Segment::new("code", "Code only"),
        Segment::new("both", "Code and conversation"),
    ]
}

fn mode_key_of(mode: RewindMode) -> &'static str {
    match mode {
        RewindMode::Code => "code",
        RewindMode::Both => "both",
    }
}

fn mode_of(key: &str) -> RewindMode {
    if key == "both" {
        return RewindMode::Both;
    }
    RewindMode::Code
}

fn mode_words_of(mode: RewindMode) -> &'static str {
    match mode {
        RewindMode::Code => "code only",
        RewindMode::Both => "code and conversation",
    }
}

fn undone_word_of(mode: RewindMode) -> &'static str {
    match mode {
        RewindMode::Code => "Code reverted",
        RewindMode::Both => "Removed",
    }
}

fn row_pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return ROW_PRESSED;
    }
    ""
}

fn start_state_of(checkpoints: &[Checkpoint]) -> RewindState {
    let last = checkpoints.last();
    let now_id = last.map(|checkpoint| checkpoint.id);
    RewindState {
        selected_id: None,
        now_id: now_id.unwrap_or_default(),
        redo_id: None,
        mode: RewindMode::Code,
        applied_mode: RewindMode::Code,
    }
}

fn index_of_id(checkpoints: &[Checkpoint], id: &str) -> Option<usize> {
    checkpoints.iter().position(|entry| entry.id == id)
}

/// Adds `change` to the file it touches, or lists it.
fn merge_change(merged: &mut Vec<FileChange>, change: FileChange) {
    let existing = merged.iter_mut().find(|kept| kept.path == change.path);
    let Some(existing) = existing else {
        merged.push(change);
        return;
    };
    existing.added += change.added;
    existing.removed += change.removed;
}

/// The files the turns after `target_index`, up to Now, changed.
fn revert_of(checkpoints: &[Checkpoint], now_index: usize, target_index: usize) -> Vec<FileChange> {
    let mut merged = Vec::new();
    let first = target_index + 1;
    for checkpoint in checkpoints.iter().take(now_index + 1).skip(first) {
        for change in checkpoint.changes {
            merge_change(&mut merged, *change);
        }
    }
    merged
}

fn lines_of(files: &[FileChange]) -> usize {
    let mut lines = 0;
    for file in files {
        lines += file.added + file.removed;
    }
    lines
}

/// The picked checkpoint, when it comes before Now.
fn previewed_of(checkpoints: &[Checkpoint], state: &RewindState) -> Option<usize> {
    let now = index_of_id(checkpoints, state.now_id)?;
    let selected_id = state.selected_id?;
    let selected = index_of_id(checkpoints, selected_id)?;
    let is_before = selected < now;
    if !is_before {
        return None;
    }
    Some(selected)
}

fn is_rewound_of(checkpoints: &[Checkpoint], state: &RewindState) -> bool {
    let Some(now) = index_of_id(checkpoints, state.now_id) else {
        return false;
    };
    now + 1 < checkpoints.len()
}

fn panel_key_of(is_empty: bool, is_previewing: bool, is_rewound: bool) -> &'static str {
    if is_empty {
        return "empty";
    }
    if is_previewing {
        return "preview";
    }
    if is_rewound {
        return "rewound";
    }
    "hint"
}

/// The panel for `state`: what a rewind would undo, the rewind made, or a
/// hint.
fn face_of(checkpoints: &[Checkpoint], state: &RewindState) -> PanelFace {
    let now_index = index_of_id(checkpoints, state.now_id);
    let previewed = previewed_of(checkpoints, state);
    let is_previewing = previewed.is_some();
    let is_rewound = is_rewound_of(checkpoints, state);
    let shows_rewound = is_rewound && !is_previewing;
    let is_empty = checkpoints.is_empty();
    let key = panel_key_of(is_empty, is_previewing, shows_rewound);
    let mut face = PanelFace {
        key,
        turn: "",
        files: Vec::new(),
        mode: state.mode,
    };
    let Some(now) = now_index else {
        return face;
    };
    if let Some(target) = previewed {
        face.turn = checkpoints[target].turn;
        face.files = revert_of(checkpoints, now, target);
        return face;
    }
    if shows_rewound {
        face.turn = checkpoints[now].turn;
        face.mode = state.applied_mode;
    }
    face
}

fn entries_of(checkpoints: &[Checkpoint]) -> Vec<CheckpointEntry> {
    let mut entries = Vec::new();
    for (index, checkpoint) in checkpoints.iter().enumerate() {
        let checkpoint = *checkpoint;
        entries.push(CheckpointEntry { index, checkpoint });
    }
    entries
}

fn dot_tone_of(is_marked: bool, is_undone: bool) -> &'static str {
    if is_marked {
        return "bg-primary";
    }
    if is_undone {
        return "bg-foreground/15";
    }
    "bg-foreground/35"
}

fn selected_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.05]";
    }
    ""
}

fn undone_tone_of(is_undone: bool) -> &'static str {
    if is_undone {
        return "opacity-50";
    }
    ""
}

fn hand_off_of(is_now: bool) -> Option<&'static str> {
    if is_now {
        return Some("");
    }
    None
}

fn is_after(index: usize, now_index: Option<usize>) -> bool {
    let Some(now) = now_index else {
        return false;
    };
    index > now
}

fn rail_style_of(count: usize) -> String {
    let gaps = count.saturating_sub(1);
    let height = gaps * ROW_PX;
    if height == 0 {
        return "height:0".to_string();
    }
    format!("height:{height}px")
}

fn shown_files_of(files: &[FileChange]) -> Vec<FileChange> {
    let count = files.len().min(MAX_FILES);
    files[..count].to_vec()
}

/// One checkpoint: a radio row with its dot on the line. Enter on a
/// previewed pick rewinds.
#[component]
fn CheckpointRow(
    checkpoint: Checkpoint,
    name: String,
    is_selected: bool,
    is_now: bool,
    is_undone: bool,
    undone_word: &'static str,
    is_pressed: bool,
    can_rewind: bool,
    on_select: EventHandler<&'static str>,
    on_rewind: EventHandler<()>,
) -> Element {
    let file_count = count_of(checkpoint.changes.len(), "file", None);
    let selected = selected_tone_of(is_selected);
    let undone = undone_tone_of(is_undone);
    let pressed = row_pressed_of(is_pressed);
    let classes = cn(&[ROW, selected, undone, pressed]);
    let is_marked = is_selected || is_now;
    let tone = dot_tone_of(is_marked, is_undone);
    let dot_classes = cn(&[DOT, tone]);
    let keep_enter = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        let rewinds = is_enter && can_rewind;
        if rewinds {
            event.prevent_default();
            on_rewind.call(());
        }
    };
    rsx! {
        div { class: "relative",
            label { class: classes,
                input {
                    r#type: "radio",
                    name,
                    checked: is_selected,
                    disabled: is_undone,
                    "data-hand-off": hand_off_of(is_now),
                    onchange: move |_| on_select.call(checkpoint.id),
                    onkeydown: keep_enter,
                    class: "sr-only",
                }
                span {
                    "aria-hidden": "true",
                    class: "flex w-4 shrink-0 justify-center",
                    span { class: dot_classes }
                }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] font-medium",
                        if is_now {
                            span { class: "sr-only", "Now, " }
                        }
                        "{checkpoint.turn}"
                    }
                    span { class: "text-muted-foreground truncate text-xs tabular-nums",
                        "{checkpoint.time}"
                        ", "
                        "{file_count}"
                    }
                }
                if is_undone {
                    span { class: "text-muted-foreground absolute end-2 text-xs", "{undone_word}" }
                }
            }
        }
    }
}

/// A row of the list, with its presence.
#[component]
fn CheckpointItem(presence: PresenceRow, children: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "relative z-10 overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}

/// A file the rewind undoes, with its counts and a bar of added and
/// removed lines.
#[component]
fn FileLine(file: FileChange) -> Element {
    let parts = path_parts_of(file.path);
    let folder = parts.folder;
    let name = parts.name;
    let total = file.added + file.removed;
    let label = format!("{} lines added, {} removed", file.added, file.removed);
    rsx! {
        div { class: "flex items-center gap-3 py-1 text-xs",
            span { class: "min-w-0 flex-1 truncate font-mono",
                span { class: "text-muted-foreground", "{folder}" }
                "{name}"
            }
            span { class: "tabular-nums", "aria-label": label,
                span { class: "text-success-foreground", "+{file.added}" }
                " "
                span { class: "text-destructive-ink", "-{file.removed}" }
            }
            span {
                "aria-hidden": "true",
                class: "bg-foreground/[0.06] flex h-1.5 w-12 shrink-0 overflow-hidden rounded-full",
                span {
                    class: "bg-success/70 h-full",
                    style: "flex-grow:{file.added};flex-basis:0",
                }
                span {
                    class: "bg-destructive/70 h-full",
                    style: "flex-grow:{file.removed};flex-basis:0",
                }
                span { class: "sr-only", "{total}" }
            }
        }
    }
}

/// A file row of the preview, entering and leaving as the pick changes.
#[component]
fn FileItem(file: FileChange, presence: PresenceRow) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            FileLine { file }
        }
    }
}

/// What rewinding to the picked checkpoint undoes, the mode, and Rewind.
#[component]
fn PreviewPanel(
    face: PanelFace,
    is_rewind_pressed: bool,
    on_mode_change: EventHandler<RewindMode>,
    on_rewind: EventHandler<()>,
) -> Element {
    let files = face.files.clone();
    let shown = shown_files_of(&files);
    let file_count = files.len();
    let line_count = lines_of(&files);
    let hidden = file_count.saturating_sub(MAX_FILES);
    let more = count_of(hidden, "more file", None);
    let file_total = file_count as f64;
    let line_total = line_count as f64;
    let file_noun = noun_of(file_count, "file", None);
    let line_noun = noun_of(line_count, "line", None);
    let mode_value = mode_key_of(face.mode);
    let rewind_class = pressed_solid_of(is_rewind_pressed);
    let list = use_presence_list(&shown, |file: &FileChange| file.path, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        div { class: "bg-foreground/[0.04] flex flex-col gap-3 rounded-lg p-3",
            p { class: "text-xs leading-5",
                "Rewinding to "
                span { class: "font-medium", "{face.turn}" }
                " undoes"
                " "
                MotionNumber { value: file_total, class: "font-medium" }
                " "
                "{file_noun}"
                ", "
                MotionNumber { value: line_total, class: "font-medium" }
                " "
                "{line_noun}"
                " "
                "changed."
            }
            div { class: "flex flex-col",
                for row in rows {
                    FileItem {
                        key: "{row.key}",
                        file: row.item,
                        presence: row.presence,
                    }
                }
                if hidden > 0 {
                    p { class: "text-muted-foreground py-1 text-xs",
                        "and "
                        "{more}"
                    }
                }
            }
            Segments {
                value: mode_value,
                segments: modes(),
                on_value_change: move |value: String| on_mode_change.call(mode_of(&value)),
                label: "What to rewind",
                class: "w-full @sm:w-fit",
            }
            div { class: "flex items-center gap-3",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_rewind.call(()),
                    class: rewind_class,
                    RotateCcwIcon {}
                    "Rewind"
                }
                p { class: "text-muted-foreground text-xs", "Nothing is lost, Redo brings it back" }
            }
        }
    }
}

/// Where the card was rewound to, with Redo.
#[component]
fn RewoundPanel(face: PanelFace, is_redo_pressed: bool, on_redo: EventHandler<()>) -> Element {
    let words = mode_words_of(face.mode);
    let redo_class = pressed_solid_of(is_redo_pressed);
    rsx! {
        div { class: "bg-foreground/[0.04] flex items-center gap-3 rounded-lg p-3",
            p { class: "min-w-0 flex-1 text-xs leading-5",
                "Rewound to "
                span { class: "font-medium", "{face.turn}" }
                ", "
                "{words}"
                "."
            }
            Button {
                r#type: "button",
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                onclick: move |_| on_redo.call(()),
                class: redo_class,
                RedoIcon {}
                "Redo"
            }
        }
    }
}

/// One face of the panel, fading in or out as the next takes its place.
#[component]
fn PanelRow(content: Element, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

/// The checkpoints of a session on a line, Now marked: picking one shows
/// what rewinding to it undoes, Rewind goes back, Redo returns.
#[component]
fn CheckpointRewind(
    checkpoints: &'static [Checkpoint],
    /// The state the card first shows. Rewinding and redoing are kept in it.
    initial_state: RewindState,
    /// Putting the card back to its first state: change this number.
    reset_token: u32,
    handle: CheckpointRewindHandle,
    pressed: Option<CheckpointRewindPress>,
    /// A demonstration is not read aloud.
    is_demonstrating: bool,
) -> Element {
    let mut state = use_signal(|| initial_state);
    let mut notice = use_signal(String::new);
    let mut seen_token = use_signal(|| reset_token);
    let group_name = use_id();
    let current = state();
    let hand_off = use_focus_hand_off(current.now_id.to_string());
    let now_index = index_of_id(checkpoints, current.now_id);
    let can_rewind = previewed_of(checkpoints, &current).is_some();
    use_effect(use_reactive!(|reset_token| {
        let seen = *seen_token.peek();
        if seen == reset_token {
            return;
        }
        seen_token.set(reset_token);
        state.set(initial_state);
    }));
    let select = use_callback(move |checkpoint_id: &'static str| {
        let Some(index) = index_of_id(checkpoints, checkpoint_id) else {
            return;
        };
        let now_id = state.peek().now_id;
        let now = index_of_id(checkpoints, now_id);
        let is_undone = is_after(index, now);
        if is_undone {
            return;
        }
        state.write().selected_id = Some(checkpoint_id);
        let Some(now) = now.filter(|now| *now != index) else {
            notice.set("You are here".to_string());
            return;
        };
        let undone = revert_of(checkpoints, now, index);
        let turn = checkpoints[index].turn;
        let files = count_of(undone.len(), "file", None);
        notice.set(format!("Rewinding to {turn} undoes {files}"));
    });
    let set_mode = use_callback(move |mode: RewindMode| state.write().mode = mode);
    let rewind = use_callback(move |()| {
        let current = *state.peek();
        let Some(target_index) = previewed_of(checkpoints, &current) else {
            return;
        };
        hand_off.mark_if_focus_inside();
        let target = checkpoints[target_index];
        let redo_id = current.redo_id.unwrap_or(current.now_id);
        state.set(RewindState {
            now_id: target.id,
            selected_id: None,
            redo_id: Some(redo_id),
            applied_mode: current.mode,
            ..current
        });
        let words = mode_words_of(current.mode);
        notice.set(format!("Rewound to {}, {words}", target.turn));
    });
    let redo = use_callback(move |()| {
        let current = *state.peek();
        let is_rewound = is_rewound_of(checkpoints, &current);
        let Some(back_to) = current.redo_id.filter(|_| is_rewound) else {
            return;
        };
        hand_off.mark_if_focus_inside();
        state.set(RewindState {
            now_id: back_to,
            selected_id: None,
            redo_id: None,
            ..current
        });
        notice.set("Redone, back at the latest checkpoint".to_string());
    });
    let mut kept = handle.actions;
    kept.set(Some(RewindActions {
        select,
        set_mode,
        rewind,
        redo,
    }));
    let handle_keys = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let has_selection = state.peek().selected_id.is_some();
        let clears = is_escape && has_selection;
        if clears {
            event.prevent_default();
            state.write().selected_id = None;
        }
    };
    let entries = entries_of(checkpoints);
    let list = use_presence_list(
        &entries,
        |entry: &CheckpointEntry| entry.checkpoint.id,
        PresenceMode::Sync,
    );
    let rows = list.rows();
    let face = face_of(checkpoints, &current);
    let panels = use_swap(&face, |face: &PanelFace| face.key);
    let panel_rows = panels.rows();
    let is_empty = checkpoints.is_empty();
    let turns = count_of(checkpoints.len(), "turn", None);
    let rail_style = rail_style_of(checkpoints.len());
    let offset = now_index.unwrap_or_default() * ROW_PX;
    let undone_word = undone_word_of(current.applied_mode);
    let is_rewind_pressed = pressed == Some(CheckpointRewindPress::Rewind);
    let is_redo_pressed = pressed == Some(CheckpointRewindPress::Redo);
    let current_notice = notice();
    let message = spoken_unless(is_demonstrating, &current_notice).to_string();
    let panel_of = move |face: PanelFace| match face.key {
        "preview" => rsx! {
            PreviewPanel {
                face,
                is_rewind_pressed,
                on_mode_change: set_mode,
                on_rewind: rewind,
            }
        },
        "rewound" => rsx! {
            RewoundPanel { face, is_redo_pressed, on_redo: redo }
        },
        "empty" => rsx! {
            p { class: HINT, "No checkpoints yet. One is saved at the start of every turn." }
        },
        _ => rsx! {
            p { class: HINT, "Pick a checkpoint to see what rewinding to it would undo" }
        },
    };
    rsx! {
        div {
            class: "surface-raised @container flex flex-col gap-3 rounded-xl p-4",
            onkeydown: handle_keys,
            "data-ndekoui-hand-off": hand_off.mark(),
            onmounted: move |event| hand_off.on_mounted(event),
            div { class: "flex items-center justify-between gap-3",
                h3 { class: "flex items-center gap-2 text-sm font-medium",
                    HistoryIcon { class: "text-muted-foreground size-4" }
                    "Checkpoints"
                }
                p { class: "text-muted-foreground text-xs tabular-nums", "{turns}" }
            }
            fieldset { class: "relative min-w-0",
                legend { class: "sr-only", "Pick a checkpoint to rewind to" }
                span {
                    "aria-hidden": "true",
                    class: "bg-border absolute start-4 top-6 w-(--hairline)",
                    style: rail_style,
                }
                if !is_empty {
                    span {
                        "aria-hidden": "true",
                        style: "transform:translateY({offset}px)",
                        class: "bg-primary/[0.05] hairline-ring ring-primary/40 absolute inset-x-0 top-0 h-12 rounded-lg transition-transform duration-500 ease-(--ease-in-out-strong)",
                        Chip {
                            color: "var(--primary)",
                            class: "absolute end-2 top-1/2 -translate-y-1/2",
                            "Now"
                        }
                    }
                }
                ul { class: "relative flex flex-col",
                    for row in rows {
                        CheckpointItem { key: "{row.key}", presence: row.presence,
                            CheckpointRow {
                                checkpoint: row.item.checkpoint,
                                name: group_name.clone(),
                                is_selected: current.selected_id == Some(row.item.checkpoint.id),
                                is_now: now_index == Some(row.item.index),
                                is_undone: is_after(row.item.index, now_index),
                                undone_word,
                                is_pressed: pressed == Some(CheckpointRewindPress::Row(row.item.checkpoint.id)),
                                can_rewind,
                                on_select: select,
                                on_rewind: rewind,
                            }
                        }
                    }
                }
            }
            AnimatedSize {
                for row in panel_rows {
                    PanelRow {
                        key: "{row.key}",
                        content: panel_of(row.item),
                        presence: row.presence,
                    }
                }
            }
            LiveRegion { message }
        }
    }
}

const CHECKPOINTS: &[Checkpoint] = &[
    Checkpoint {
        id: "scaffold",
        turn: "Scaffold the invoice page",
        time: "11:02",
        changes: &[
            FileChange {
                path: "src/app/invoice/page.tsx",
                added: 64,
                removed: 0,
            },
            FileChange {
                path: "src/lib/invoice.ts",
                added: 38,
                removed: 0,
            },
        ],
    },
    Checkpoint {
        id: "table",
        turn: "Add the line items table",
        time: "11:09",
        changes: &[
            FileChange {
                path: "components/line-items.tsx",
                added: 72,
                removed: 0,
            },
            FileChange {
                path: "src/app/invoice/page.tsx",
                added: 18,
                removed: 6,
            },
        ],
    },
    Checkpoint {
        id: "rounding",
        turn: "Round totals to cents",
        time: "11:21",
        changes: &[
            FileChange {
                path: "src/lib/invoice.ts",
                added: 21,
                removed: 9,
            },
            FileChange {
                path: "tests/invoice.test.ts",
                added: 34,
                removed: 0,
            },
        ],
    },
    Checkpoint {
        id: "tax",
        turn: "Add the Kinshasa tax rule",
        time: "11:34",
        changes: &[
            FileChange {
                path: "src/lib/tax.ts",
                added: 46,
                removed: 3,
            },
            FileChange {
                path: "src/lib/invoice.ts",
                added: 12,
                removed: 2,
            },
            FileChange {
                path: "tests/tax.test.ts",
                added: 40,
                removed: 0,
            },
        ],
    },
    Checkpoint {
        id: "rename",
        turn: "Rename the totals component",
        time: "11:48",
        changes: &[
            FileChange {
                path: "components/totals.tsx",
                added: 8,
                removed: 8,
            },
            FileChange {
                path: "src/lib/tax.ts",
                added: 2,
                removed: 2,
            },
        ],
    },
];

const RESTING_STATE: RewindState = RewindState {
    selected_id: None,
    now_id: "rounding",
    redo_id: Some("rename"),
    mode: RewindMode::Both,
    applied_mode: RewindMode::Both,
};

fn initial_state_of(is_resting: bool) -> RewindState {
    if is_resting {
        return RESTING_STATE;
    }
    start_state_of(CHECKPOINTS)
}

/// The card and its demonstration: Round totals to cents is picked, the
/// mode turns to code and conversation, Rewind goes back, Redo returns.
#[component]
fn RewindDemo(is_resting: bool) -> Element {
    let mut round = use_signal(|| 0_u32);
    let card = use_checkpoint_rewind_handle();
    let (pressed, press) = use_press::<CheckpointRewindPress>();
    let reset_demo = move || round += 1;
    let steps = vec![
        AutoplayStep::new(1500.0, move || {
            press.call(CheckpointRewindPress::Row("rounding"))
        }),
        AutoplayStep::new(PRESS_LEAD, move || card.select("rounding")),
        AutoplayStep::new(2000.0, move || card.set_mode(RewindMode::Both)),
        AutoplayStep::new(1600.0, move || press.call(CheckpointRewindPress::Rewind)),
        AutoplayStep::new(PRESS_LEAD, move || card.rewind()),
        AutoplayStep::new(2800.0, move || press.call(CheckpointRewindPress::Redo)),
        AutoplayStep::new(PRESS_LEAD, move || card.redo()),
        AutoplayStep::new(2400.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1800.0)
        .on_reset(reset_demo);
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    rsx! {
        div {
            class: "flex min-h-[39rem] w-full max-w-[30rem] flex-col gap-2",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            CheckpointRewind {
                checkpoints: CHECKPOINTS,
                initial_state: initial_state_of(is_resting),
                reset_token: round(),
                handle: card,
                pressed: pressed(),
                is_demonstrating: demo.is_autoplaying(),
            }
            p { class: "text-muted-foreground px-1 text-xs",
                "Illustrative session, no file was touched"
            }
        }
    }
}

/// The checkpoints of an agent session, each turn on a line: picking one
/// shows the files rewinding to it would undo, Rewind goes back in code
/// only or with the conversation, and Redo returns. Under reduced motion
/// the card rests rewound.
#[component]
pub fn Review16() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_resting = should_reduce_motion();
    rsx! {
        RewindDemo { key: "{is_resting}", is_resting }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
