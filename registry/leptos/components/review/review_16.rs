use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlInputElement;
use ndekoui_leptos::icons::{HistoryIcon, RedoIcon, RotateCcwIcon};
use ndekoui_leptos::motion::{
    PresenceItem, PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::{fade_presence, row_presence_of};
use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::path_parts::path_parts_of;
use super::parts::use_focus_hand_off::use_focus_hand_off;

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

#[derive(Clone, Copy)]
struct RewindActions {
    select: Callback<&'static str>,
    set_mode: Callback<RewindMode>,
    rewind: Callback<()>,
    redo: Callback<()>,
}

/// Picks, rewinds and redoes from outside, for a demonstration.
#[derive(Clone, Copy)]
pub struct CheckpointRewindHandle {
    actions: StoredValue<Option<RewindActions>>,
}

impl Default for CheckpointRewindHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl CheckpointRewindHandle {
    pub fn select(&self, checkpoint_id: &'static str) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.select.run(checkpoint_id);
    }

    pub fn set_mode(&self, mode: RewindMode) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.set_mode.run(mode);
    }

    pub fn rewind(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.rewind.run(());
    }

    pub fn redo(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.redo.run(());
    }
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

fn folder_of(folder: &'static str) -> Option<&'static str> {
    if folder.is_empty() {
        return None;
    }
    Some(folder)
}

/// The latest item of the row keyed `key`, the last one while it leaves.
fn latest_of<T>(rows: Vec<PresenceItem<&'static str, T>>, key: &'static str, fallback: T) -> T {
    let row = rows.into_iter().find(|row| row.key == key);
    let Some(row) = row else {
        return fallback;
    };
    row.item
}

fn is_input_target(event: &ev::KeyboardEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    target.dyn_ref::<HtmlInputElement>().is_some()
}

/// One checkpoint: a radio row with its dot on the line.
#[component]
fn CheckpointRow(
    checkpoint: Checkpoint,
    name: String,
    is_selected: Signal<bool>,
    is_now: Signal<bool>,
    is_undone: Signal<bool>,
    undone_word: Signal<&'static str>,
    is_pressed: Signal<bool>,
    on_select: Callback<&'static str>,
) -> impl IntoView {
    let file_count = count_of(checkpoint.changes.len(), "file", None);
    let classes = move || {
        let selected = selected_tone_of(is_selected.get());
        let undone = undone_tone_of(is_undone.get());
        let pressed = row_pressed_of(is_pressed.get());
        cn(&[ROW, selected, undone, pressed])
    };
    let dot_classes = move || {
        let is_marked = is_selected.get() || is_now.get();
        let tone = dot_tone_of(is_marked, is_undone.get());
        cn(&[DOT, tone])
    };
    let hand_off = move || hand_off_of(is_now.get());
    let select = move |_: ev::Event| on_select.run(checkpoint.id);
    view! {
        <div class="relative">
            <label class=classes>
                <input
                    r#type="radio"
                    name=name
                    prop:checked=move || is_selected.get()
                    disabled=move || is_undone.get()
                    data-hand-off=hand_off
                    on:change=select
                    class="sr-only"
                />
                <span aria-hidden="true" class="flex w-4 shrink-0 justify-center">
                    <span class=dot_classes></span>
                </span>
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] font-medium">
                        <Show when=move || is_now.get()>
                            <span class="sr-only">"Now, "</span>
                        </Show>
                        {checkpoint.turn}
                    </span>
                    <span class="text-muted-foreground truncate text-xs tabular-nums">
                        {checkpoint.time}
                        ", "
                        {file_count}
                    </span>
                </span>
                <Show when=move || is_undone.get()>
                    <span class="text-muted-foreground absolute end-2 text-xs">
                        {move || undone_word.get()}
                    </span>
                </Show>
            </label>
        </div>
    }
}

/// A row of the list, with its presence.
#[component]
fn CheckpointItem(
    entry: CheckpointEntry,
    presence: PresenceRow,
    name: String,
    state: RwSignal<RewindState>,
    now_index: Memo<Option<usize>>,
    pressed: Signal<Option<CheckpointRewindPress>>,
    on_select: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let id = entry.checkpoint.id;
    let index = entry.index;
    let is_selected = Signal::derive(move || state.with(|current| current.selected_id == Some(id)));
    let is_now = Signal::derive(move || now_index.get() == Some(index));
    let is_undone = Signal::derive(move || is_after(index, now_index.get()));
    let undone_word = Signal::derive(move || {
        let applied = state.with(|current| current.applied_mode);
        undone_word_of(applied)
    });
    let is_pressed = Signal::derive(move || pressed.get() == Some(CheckpointRewindPress::Row(id)));
    view! {
        <li class="relative z-10 overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <CheckpointRow
                checkpoint=entry.checkpoint
                name=name
                is_selected=is_selected
                is_now=is_now
                is_undone=is_undone
                undone_word=undone_word
                is_pressed=is_pressed
                on_select=on_select
            />
        </li>
    }
}

/// A file the rewind undoes, with its counts and a bar of added and
/// removed lines.
#[component]
fn FileLine(file: Signal<FileChange>) -> impl IntoView {
    let path = file.with_untracked(|current| current.path);
    let parts = path_parts_of(path);
    let folder = folder_of(parts.folder);
    let name = parts.name;
    let added = move || file.with(|current| current.added);
    let removed = move || file.with(|current| current.removed);
    let total = move || added() + removed();
    let label = move || format!("{} lines added, {} removed", added(), removed());
    let added_style = move || format!("flex-grow:{};flex-basis:0", added());
    let removed_style = move || format!("flex-grow:{};flex-basis:0", removed());
    view! {
        <div class="flex items-center gap-3 py-1 text-xs">
            <span class="min-w-0 flex-1 truncate font-mono">
                <span class="text-muted-foreground">{folder}</span>
                {name}
            </span>
            <span class="tabular-nums" aria-label=label>
                <span class="text-success-foreground">"+" {added}</span>
                " "
                <span class="text-destructive-ink">"-" {removed}</span>
            </span>
            <span
                aria-hidden="true"
                class="bg-foreground/[0.06] flex h-1.5 w-12 shrink-0 overflow-hidden rounded-full"
            >
                <span class="bg-success/70 h-full" style=added_style></span>
                <span class="bg-destructive/70 h-full" style=removed_style></span>
                <span class="sr-only">{total}</span>
            </span>
        </div>
    }
}

/// A file row of the preview, entering and leaving as the pick changes.
#[component]
fn FileItem(file: Signal<FileChange>, presence: PresenceRow) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <FileLine file=file />
        </div>
    }
}

/// What rewinding to the picked checkpoint undoes, the mode, and Rewind.
#[component]
fn PreviewPanel(
    face: Signal<PanelFace>,
    is_rewind_pressed: Signal<bool>,
    on_mode_change: Callback<RewindMode>,
    on_rewind: Callback<()>,
) -> impl IntoView {
    let files = Memo::new(move |_| face.with(|current| current.files.clone()));
    let shown = Memo::new(move |_| files.with(|all| shown_files_of(all)));
    let file_count = move || files.with(Vec::len);
    let line_count = move || files.with(|all| lines_of(all));
    let hidden = move || file_count().saturating_sub(MAX_FILES);
    let has_hidden = move || hidden() > 0;
    let more = move || count_of(hidden(), "more file", None);
    let file_total = Signal::derive(move || file_count() as f64);
    let line_total = Signal::derive(move || line_count() as f64);
    let file_noun = move || noun_of(file_count(), "file", None);
    let line_noun = move || noun_of(line_count(), "line", None);
    let turn = move || face.with(|current| current.turn);
    let mode_value = Signal::derive(move || {
        let mode = face.with(|current| current.mode);
        mode_key_of(mode).to_string()
    });
    let change_mode = Callback::new(move |value: String| on_mode_change.run(mode_of(&value)));
    let rows = use_presence_list(shown, |file: &FileChange| file.path, PresenceMode::Sync);
    let file_item = move |row: PresenceItem<&'static str, FileChange>| {
        let key = row.key;
        let first = row.item;
        let file = Signal::derive(move || latest_of(rows.rows(), key, first));
        view! { <FileItem file=file presence=row.presence /> }
    };
    let rewind_class =
        Signal::derive(move || pressed_solid_of(is_rewind_pressed.get()).to_string());
    let rewind = Callback::new(move |_: ev::MouseEvent| on_rewind.run(()));
    view! {
        <div class="bg-foreground/[0.04] flex flex-col gap-3 rounded-lg p-3">
            <p class="text-xs leading-5">
                "Rewinding to "
                <span class="font-medium">{turn}</span>
                " undoes"
                " "
                <MotionNumber value=file_total class="font-medium" />
                " "
                {file_noun}
                ", "
                <MotionNumber value=line_total class="font-medium" />
                " "
                {line_noun}
                " "
                "changed."
            </p>
            <div class="flex flex-col">
                <For each=move || rows.rows() key=|row| row.key children=file_item />
                <Show when=has_hidden>
                    <p class="text-muted-foreground py-1 text-xs">"and " {more}</p>
                </Show>
            </div>
            <Segments
                value=mode_value
                segments=modes()
                on_value_change=change_mode
                label="What to rewind"
                class="w-full @sm:w-fit"
            />
            <div class="flex items-center gap-3">
                <Button r#type="button" size=ButtonSize::Sm on_click=rewind class=rewind_class>
                    <RotateCcwIcon />
                    "Rewind"
                </Button>
                <p class="text-muted-foreground text-xs">"Nothing is lost, Redo brings it back"</p>
            </div>
        </div>
    }
}

/// Where the card was rewound to, with Redo.
#[component]
fn RewoundPanel(
    face: Signal<PanelFace>,
    is_redo_pressed: Signal<bool>,
    on_redo: Callback<()>,
) -> impl IntoView {
    let turn = move || face.with(|current| current.turn);
    let words = move || face.with(|current| mode_words_of(current.mode));
    let redo_class = Signal::derive(move || pressed_solid_of(is_redo_pressed.get()).to_string());
    let redo = Callback::new(move |_: ev::MouseEvent| on_redo.run(()));
    view! {
        <div class="bg-foreground/[0.04] flex items-center gap-3 rounded-lg p-3">
            <p class="min-w-0 flex-1 text-xs leading-5">
                "Rewound to "
                <span class="font-medium">{turn}</span>
                ", "
                {words}
                "."
            </p>
            <Button
                r#type="button"
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                on_click=redo
                class=redo_class
            >
                <RedoIcon />
                "Redo"
            </Button>
        </div>
    }
}

/// One face of the panel, fading in or out as the next takes its place.
#[component]
fn PanelRow(presence: PresenceRow, children: Children) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {children()}
        </div>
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
    reset_token: Signal<u32>,
    handle: CheckpointRewindHandle,
    pressed: Signal<Option<CheckpointRewindPress>>,
    /// A demonstration is not read aloud.
    is_demonstrating: Signal<bool>,
) -> impl IntoView {
    let state = RwSignal::new(initial_state);
    let notice = RwSignal::new(String::new());
    let group_name = use_id();
    let now_id = Signal::derive(move || state.with(|current| current.now_id.to_string()));
    let hand_off = use_focus_hand_off(now_id);
    let now_index = Memo::new(move |_| {
        let now = state.with(|current| current.now_id);
        index_of_id(checkpoints, now)
    });
    let face = Memo::new(move |_| state.with(|current| face_of(checkpoints, current)));
    let is_empty = checkpoints.is_empty();
    let turns = count_of(checkpoints.len(), "turn", None);
    let rail_style = rail_style_of(checkpoints.len());
    Effect::watch(
        move || reset_token.get(),
        move |_, _, _| state.set(initial_state),
        false,
    );
    let select = Callback::new(move |checkpoint_id: &'static str| {
        let Some(index) = index_of_id(checkpoints, checkpoint_id) else {
            return;
        };
        let now = now_index.get_untracked();
        let is_undone = is_after(index, now);
        if is_undone {
            return;
        }
        state.update(|current| current.selected_id = Some(checkpoint_id));
        let Some(now) = now.filter(|now| *now != index) else {
            notice.set("You are here".to_string());
            return;
        };
        let undone = revert_of(checkpoints, now, index);
        let turn = checkpoints[index].turn;
        let files = count_of(undone.len(), "file", None);
        notice.set(format!("Rewinding to {turn} undoes {files}"));
    });
    let set_mode =
        Callback::new(move |mode: RewindMode| state.update(|current| current.mode = mode));
    let rewind = Callback::new(move |()| {
        let current = state.get_untracked();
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
    let redo = Callback::new(move |()| {
        let current = state.get_untracked();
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
    handle.actions.set_value(Some(RewindActions {
        select,
        set_mode,
        rewind,
        redo,
    }));
    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_escape = key == "Escape";
        let is_enter = key == "Enter";
        let is_on_radio = is_input_target(&event);
        let has_selection = state.with_untracked(|current| current.selected_id.is_some());
        if is_escape && has_selection {
            event.prevent_default();
            state.update(|current| current.selected_id = None);
            return;
        }
        let is_previewing =
            state.with_untracked(|current| previewed_of(checkpoints, current).is_some());
        let can_rewind = is_enter && is_on_radio && is_previewing;
        if can_rewind {
            event.prevent_default();
            rewind.run(());
        }
    };
    let entries = Signal::derive(move || entries_of(checkpoints));
    let rows = use_presence_list(
        entries,
        |entry: &CheckpointEntry| entry.checkpoint.id,
        PresenceMode::Sync,
    );
    let row_of = move |row: PresenceItem<&'static str, CheckpointEntry>| {
        view! {
            <CheckpointItem
                entry=row.item
                presence=row.presence
                name=group_name.clone()
                state=state
                now_index=now_index
                pressed=pressed
                on_select=select
            />
        }
    };
    let marker_style = move || {
        let now = now_index.get().unwrap_or_default();
        let offset = now * ROW_PX;
        format!("transform:translateY({offset}px)")
    };
    let marker = move || {
        let has_marker = !is_empty;
        has_marker.then(|| {
            view! {
                <span
                    aria-hidden="true"
                    style=marker_style
                    class="bg-primary/[0.05] hairline-ring ring-primary/40 absolute inset-x-0 top-0 h-12 rounded-lg transition-transform duration-500 ease-(--ease-in-out-strong)"
                >
                    <Chip color="var(--primary)" class="absolute end-2 top-1/2 -translate-y-1/2">
                        "Now"
                    </Chip>
                </span>
            }
        })
    };
    let panels = use_swap(face, |face: &PanelFace| face.key);
    let is_rewind_pressed =
        Signal::derive(move || pressed.get() == Some(CheckpointRewindPress::Rewind));
    let is_redo_pressed =
        Signal::derive(move || pressed.get() == Some(CheckpointRewindPress::Redo));
    let panel_of = move |key: &'static str, face: Signal<PanelFace>| -> AnyView {
        match key {
            "preview" => view! {
                <PreviewPanel
                    face=face
                    is_rewind_pressed=is_rewind_pressed
                    on_mode_change=set_mode
                    on_rewind=rewind
                />
            }
            .into_any(),
            "rewound" => view! { <RewoundPanel face=face is_redo_pressed=is_redo_pressed on_redo=redo /> }
                .into_any(),
            "empty" => view! { <p class=HINT>"No checkpoints yet. One is saved at the start of every turn."</p> }
                .into_any(),
            _ => view! { <p class=HINT>"Pick a checkpoint to see what rewinding to it would undo"</p> }
                .into_any(),
        }
    };
    let panel_row = move |row: PresenceItem<&'static str, PanelFace>| {
        let key = row.key;
        let first = row.item;
        let face = Signal::derive(move || latest_of(panels.rows(), key, first.clone()));
        view! { <PanelRow presence=row.presence>{panel_of(key, face)}</PanelRow> }
    };
    let message = Signal::derive(move || {
        let current = notice.get();
        spoken_unless(is_demonstrating.get(), &current).to_string()
    });
    view! {
        <div
            node_ref=hand_off.root
            on:keydown=handle_keys
            class="surface-raised @container flex flex-col gap-3 rounded-xl p-4"
        >
            <div class="flex items-center justify-between gap-3">
                <h3 class="flex items-center gap-2 text-sm font-medium">
                    <HistoryIcon class="text-muted-foreground size-4" />
                    "Checkpoints"
                </h3>
                <p class="text-muted-foreground text-xs tabular-nums">{turns}</p>
            </div>
            <fieldset class="relative min-w-0">
                <legend class="sr-only">"Pick a checkpoint to rewind to"</legend>
                <span
                    aria-hidden="true"
                    class="bg-border absolute start-4 top-6 w-(--hairline)"
                    style=rail_style
                ></span>
                {marker}
                <ul class="relative flex flex-col">
                    <For each=move || rows.rows() key=|row| row.key children=row_of />
                </ul>
            </fieldset>
            <AnimatedSize>
                <For each=move || panels.rows() key=|row| row.key children=panel_row />
            </AnimatedSize>
            <LiveRegion message=message />
        </div>
    }
    .into_any()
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
fn RewindDemo(is_resting: bool) -> impl IntoView {
    let round = RwSignal::new(0_u32);
    let card = CheckpointRewindHandle::default();
    let (pressed, press) = use_press::<CheckpointRewindPress>();
    let reset_demo = move || round.update(|current| *current += 1);
    let steps = vec![
        AutoplayStep::new(1500.0, move || {
            press.run(CheckpointRewindPress::Row("rounding"))
        }),
        AutoplayStep::new(PRESS_LEAD, move || card.select("rounding")),
        AutoplayStep::new(2000.0, move || card.set_mode(RewindMode::Both)),
        AutoplayStep::new(1600.0, move || press.run(CheckpointRewindPress::Rewind)),
        AutoplayStep::new(PRESS_LEAD, move || card.rewind()),
        AutoplayStep::new(2800.0, move || press.run(CheckpointRewindPress::Redo)),
        AutoplayStep::new(PRESS_LEAD, move || card.redo()),
        AutoplayStep::new(2400.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1800.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[39rem] w-full max-w-[30rem] flex-col gap-2">
            <CheckpointRewind
                checkpoints=CHECKPOINTS
                initial_state=initial_state_of(is_resting)
                reset_token=round.into()
                handle=card
                pressed=pressed
                is_demonstrating=demo.is_autoplaying
            />
            <p class="text-muted-foreground px-1 text-xs">"Illustrative session, no file was touched"</p>
        </div>
    }
}

/// The checkpoints of an agent session, each turn on a line: picking one
/// shows the files rewinding to it would undo, Rewind goes back in code
/// only or with the conversation, and Redo returns. Under reduced motion
/// the card rests rewound.
#[component]
pub fn Review16() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    move || {
        let is_resting = should_reduce_motion.get();
        view! { <RewindDemo is_resting=is_resting /> }
    }
}
