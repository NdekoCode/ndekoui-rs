use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{HistoryIcon, RedoIcon, RotateCcwIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::radio_group::{Radio, RadioGroup};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileChange {
    pub path: &'static str,
    pub added: usize,
    pub removed: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub id: &'static str,
    pub turn: &'static str,
    pub time: &'static str,
    pub changes: &'static [FileChange],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RewindMode {
    #[default]
    Code,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RewindState {
    pub selected_id: Option<&'static str>,
    pub now_id: &'static str,
    pub redo_id: Option<&'static str>,
    pub mode: RewindMode,
    pub applied_mode: RewindMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckpointRewindPress {
    Rewind,
    Redo,
    Row(&'static str),
}

#[derive(Clone, PartialEq)]
struct RewindActions {
    select: Callback<&'static str>,
    set_mode: Callback<RewindMode>,
    rewind: Callback<()>,
    redo: Callback<()>,
}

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

#[track_caller]
fn use_checkpoint_rewind_handle(window: &mut Window, cx: &mut App) -> CheckpointRewindHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    CheckpointRewindHandle { actions }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CheckpointEntry {
    index: usize,
    checkpoint: Checkpoint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PanelFace {
    key: &'static str,
    turn: &'static str,
    files: Vec<FileChange>,
    mode: RewindMode,
}

const ROW_PX: usize = 48;

const MAX_FILES: usize = 5;

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_12()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .pl_2()
        .pr_24()
        .transition(
            Moves::COLORS | Moves::OPACITY | Moves::MOVE,
            150,
            Curve::OutStrong,
        )
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .has_data("disabled", |look| look.cursor_default())
}

fn dot_look() -> Look {
    Look::new()
        .ring(px(4.0), theme().card)
        .size_2()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn row_pressed_look() -> Look {
    Look::new()
        .scale(0.985)
        .bg(theme().foreground.opacity(0.06))
}

fn hint_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_1()
        .py_3()
        .text_xs()
        .line_height(rems(1.25))
}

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

fn row_pressed_of(is_pressed: bool) -> Look {
    if is_pressed {
        return row_pressed_look();
    }
    Look::new()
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

fn merge_change(merged: &mut Vec<FileChange>, change: FileChange) {
    let existing = merged.iter_mut().find(|kept| kept.path == change.path);
    let Some(existing) = existing else {
        merged.push(change);
        return;
    };
    existing.added += change.added;
    existing.removed += change.removed;
}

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

fn dot_tone_of(is_marked: bool, is_undone: bool) -> Look {
    if is_marked {
        return Look::new().bg(theme().primary);
    }
    if is_undone {
        return Look::new().bg(theme().foreground.opacity(0.15));
    }
    Look::new().bg(theme().foreground.opacity(0.35))
}

fn selected_tone_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().bg(theme().foreground.opacity(0.05));
    }
    Look::new()
}

fn undone_tone_of(is_undone: bool) -> Look {
    if is_undone {
        return Look::new().opacity(0.5);
    }
    Look::new()
}

fn is_after(index: usize, now_index: Option<usize>) -> bool {
    let Some(now) = now_index else {
        return false;
    };
    index > now
}

fn rail_style_of(count: usize) -> Look {
    let gaps = count.saturating_sub(1);
    let height = gaps * ROW_PX;
    if height == 0 {
        return Look::new().h_0();
    }
    Look::new().h(px(height as f32))
}

fn shown_files_of(files: &[FileChange]) -> Vec<FileChange> {
    let count = files.len().min(MAX_FILES);
    files[..count].to_vec()
}

#[allow(dead_code)]
struct CheckpointRow {
    key: Key,
    checkpoint: Checkpoint,
    is_selected: bool,
    is_now: bool,
    is_undone: bool,
    undone_word: &'static str,
    is_pressed: bool,
    can_rewind: bool,
    on_rewind: EventHandler<()>,
}

component!(CheckpointRow);

#[allow(dead_code)]
impl CheckpointRow {
    #[track_caller]
    pub fn new(checkpoint: Checkpoint) -> Self {
        Self {
            key: Key::here(),
            checkpoint,
            is_selected: false,
            is_now: false,
            is_undone: false,
            undone_word: "",
            is_pressed: false,
            can_rewind: false,
            on_rewind: Callback::new(|_| {}),
        }
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_now(mut self, is_now: bool) -> Self {
        self.is_now = is_now;
        self
    }

    pub fn is_undone(mut self, is_undone: bool) -> Self {
        self.is_undone = is_undone;
        self
    }

    pub fn undone_word(mut self, undone_word: &'static str) -> Self {
        self.undone_word = undone_word;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn can_rewind(mut self, can_rewind: bool) -> Self {
        self.can_rewind = can_rewind;
        self
    }

    pub fn on_rewind(mut self, on_rewind: impl Fn(()) + 'static) -> Self {
        self.on_rewind = Callback::new(on_rewind);
        self
    }
}

impl RenderOnce for CheckpointRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            checkpoint,
            is_selected,
            is_now,
            is_undone,
            undone_word,
            is_pressed,
            can_rewind,
            on_rewind,
            ..
        } = self;

        let file_count = count_of(checkpoint.changes.len(), "file", None);
        let selected = selected_tone_of(is_selected);
        let undone = undone_tone_of(is_undone);
        let pressed = row_pressed_of(is_pressed);
        let looks = cn([row_look(), selected, undone, pressed]);
        let is_marked = is_selected || is_now;
        let tone = dot_tone_of(is_marked, is_undone);
        let dot_looks = cn([dot_look(), tone]);
        let keep_enter = move |event: &KeyDownEvent| {
            let is_enter = html::key_of(event) == WebKey::Enter;
            let rewinds = is_enter && can_rewind;
            if rewinds {
                prevent_default();
                on_rewind.call(());
            }
        };
        div().look(Look::new().relative()).child(
            html::label()
                .look(looks)
                .child(
                    Radio::new()
                        .look(Look::new().sr_only())
                        .value(checkpoint.id)
                        .disabled(is_undone)
                        .data("hand-off", is_now)
                        .on_key_down(move |event, window, cx| {
                            control::handle(window, cx, || keep_enter(event));
                        }),
                )
                .child(
                    div()
                        .look(Look::new().flex().w_4().flex_shrink_0().justify_center())
                        .data("aria-hidden", true)
                        .child(div().look(dot_looks)),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            html::sentence()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .when(is_now, |parent| {
                                    parent.child(div().look(Look::new().sr_only()).child("Now, "))
                                })
                                .child(checkpoint.turn),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(format!("{}, {file_count}", checkpoint.time)),
                        ),
                )
                .when(is_undone, |parent| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .absolute()
                                    .right_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(undone_word),
                    )
                }),
        )
    }
}

struct CheckpointItem {
    key: Key,
    presence: PresenceRow,
    children: Vec<AnyElement>,
}

component!(CheckpointItem);

impl CheckpointItem {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            children: Vec::new(),
        }
    }
}

impl ParentElement for CheckpointItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CheckpointItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, children, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new().relative().z(10).overflow_hidden(),
                presence.look(),
            ]))
            .children(children)
            .carried(presence)
    }
}

struct FileLine {
    key: Key,
    file: FileChange,
}

component!(FileLine);

impl FileLine {
    #[track_caller]
    pub fn new(file: FileChange) -> Self {
        Self {
            key: Key::here(),
            file,
        }
    }
}

impl RenderOnce for FileLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { file, .. } = self;

        let parts = path_parts_of(file.path);
        let folder = parts.folder;
        let name = parts.name;
        let total = file.added + file.removed;
        let label = format!("{} lines added, {} removed", file.added, file.removed);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                html::sentence()
                    .look(Look::new().min_w_0().flex_1().truncate().font_family(MONO))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(folder.to_string()),
                    )
                    .child(name.to_string()),
            )
            .child(
                html::inline()
                    .look(Look::new().tabular())
                    .aria_label(label)
                    .child(
                        div()
                            .look(Look::new().text_color(theme().success_foreground))
                            .child(format!("+{}", file.added)),
                    )
                    .child(" ")
                    .child(
                        div()
                            .look(Look::new().text_color(theme().destructive_ink))
                            .child(format!("-{}", file.removed)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .flex()
                            .h_1p5()
                            .w_12()
                            .flex_shrink_0()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .child(div().look(cn([
                        Look::new().bg(theme().success.opacity(0.7)).h_full(),
                        Look::new().flex_grow(file.added as f32).flex_basis(px(0.0)),
                    ])))
                    .child(
                        div().look(cn([
                            Look::new().bg(theme().destructive.opacity(0.7)).h_full(),
                            Look::new()
                                .flex_grow(file.removed as f32)
                                .flex_basis(px(0.0)),
                        ])),
                    )
                    .child(div().look(Look::new().sr_only()).child(total.to_string())),
            )
    }
}

struct FileItem {
    key: Key,
    file: FileChange,
    presence: PresenceRow,
}

component!(FileItem);

impl FileItem {
    #[track_caller]
    pub fn new(file: FileChange, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            file,
            presence,
        }
    }
}

impl RenderOnce for FileItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { file, presence, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(FileLine::new(file))
            .carried(presence)
    }
}

struct PreviewPanel {
    key: Key,
    face: PanelFace,
    is_rewind_pressed: bool,
    on_mode_change: EventHandler<RewindMode>,
    on_rewind: EventHandler<()>,
}

component!(PreviewPanel);

impl PreviewPanel {
    #[track_caller]
    pub fn new(face: PanelFace) -> Self {
        Self {
            key: Key::here(),
            face,
            is_rewind_pressed: false,
            on_mode_change: Callback::new(|_| {}),
            on_rewind: Callback::new(|_| {}),
        }
    }

    pub fn is_rewind_pressed(mut self, is_rewind_pressed: bool) -> Self {
        self.is_rewind_pressed = is_rewind_pressed;
        self
    }

    pub fn on_mode_change(mut self, on_mode_change: impl Fn(RewindMode) + 'static) -> Self {
        self.on_mode_change = Callback::new(on_mode_change);
        self
    }

    pub fn on_rewind(mut self, on_rewind: impl Fn(()) + 'static) -> Self {
        self.on_rewind = Callback::new(on_rewind);
        self
    }
}

impl RenderOnce for PreviewPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            face,
            is_rewind_pressed,
            on_mode_change,
            on_rewind,
            ..
        } = self;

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
        let rewind_look = pressed_solid_of(is_rewind_pressed);
        let list = use_presence_list(
            window,
            cx,
            &shown,
            |file: &FileChange| file.path,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                html::inline()
                    .look(Look::new().text_xs().line_height(rems(1.25)))
                    .child("Rewinding to ")
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(face.turn),
                    )
                    .child(" undoes ")
                    .child(
                        MotionNumber::new()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .value(file_total),
                    )
                    .child(format!(" {file_noun}, "))
                    .child(
                        MotionNumber::new()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .value(line_total),
                    )
                    .child(format!(" {line_noun} changed.")),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .children(
                        rows.into_iter()
                            .map(|row| FileItem::new(row.item, row.presence).key(row.key)),
                    )
                    .when(hidden > 0, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .py_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(format!("and {more}")),
                        )
                    }),
            )
            .child(
                Segments::new()
                    .look(
                        Look::new()
                            .w_full()
                            .at_container(px(384.0), |look| look.w_fit()),
                    )
                    .value(mode_value)
                    .segments(modes())
                    .on_value_change(move |value: String| on_mode_change.call(mode_of(&value)))
                    .label("What to rewind"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        Button::new()
                            .look(rewind_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_rewind.call(()))
                            .child(RotateCcwIcon::new())
                            .child("Rewind"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Nothing is lost, Redo brings it back"),
                    ),
            )
    }
}

struct RewoundPanel {
    key: Key,
    face: PanelFace,
    is_redo_pressed: bool,
    on_redo: EventHandler<()>,
}

component!(RewoundPanel);

impl RewoundPanel {
    #[track_caller]
    pub fn new(face: PanelFace) -> Self {
        Self {
            key: Key::here(),
            face,
            is_redo_pressed: false,
            on_redo: Callback::new(|_| {}),
        }
    }

    pub fn is_redo_pressed(mut self, is_redo_pressed: bool) -> Self {
        self.is_redo_pressed = is_redo_pressed;
        self
    }

    pub fn on_redo(mut self, on_redo: impl Fn(()) + 'static) -> Self {
        self.on_redo = Callback::new(on_redo);
        self
    }
}

impl RenderOnce for RewoundPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            face,
            is_redo_pressed,
            on_redo,
            ..
        } = self;

        let words = mode_words_of(face.mode);
        let redo_look = pressed_solid_of(is_redo_pressed);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child("Rewound to ")
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(face.turn),
                    )
                    .child(format!(", {words}.")),
            )
            .child(
                Button::new()
                    .look(redo_look)
                    .r#type("button")
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_redo.call(()))
                    .child(RedoIcon::new())
                    .child("Redo"),
            )
    }
}

struct PanelRow {
    key: Key,
    content: AnyElement,
    presence: PresenceRow,
}

component!(PanelRow);

impl PanelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            content: Empty.into_any_element(),
            presence,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }
}

impl RenderOnce for PanelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div().look(presence.look()).child(content).carried(presence)
    }
}

struct CheckpointRewind {
    key: Key,
    checkpoints: &'static [Checkpoint],
    initial_state: RewindState,
    reset_token: u32,
    handle: CheckpointRewindHandle,
    pressed: Option<CheckpointRewindPress>,
    is_demonstrating: bool,
}

component!(CheckpointRewind);

impl CheckpointRewind {
    #[track_caller]
    pub fn new(
        checkpoints: &'static [Checkpoint],
        initial_state: RewindState,
        handle: CheckpointRewindHandle,
    ) -> Self {
        Self {
            key: Key::here(),
            checkpoints,
            initial_state,
            reset_token: 0,
            handle,
            pressed: None,
            is_demonstrating: false,
        }
    }

    pub fn reset_token(mut self, reset_token: u32) -> Self {
        self.reset_token = reset_token;
        self
    }

    pub fn pressed(mut self, pressed: CheckpointRewindPress) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_demonstrating(mut self, is_demonstrating: bool) -> Self {
        self.is_demonstrating = is_demonstrating;
        self
    }
}

impl RenderOnce for CheckpointRewind {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            checkpoints,
            initial_state,
            reset_token,
            handle,
            pressed,
            is_demonstrating,
            ..
        } = self;

        let state = use_signal(window, cx, || initial_state);
        let notice = use_signal(window, cx, String::new);
        let seen_token = use_signal(window, cx, || reset_token);
        let current = state();
        let hand_off = use_focus_hand_off(window, cx, current.now_id.to_string());
        let now_index = index_of_id(checkpoints, current.now_id);
        let can_rewind = previewed_of(checkpoints, &current).is_some();
        use_reactive_effect(window, cx, (reset_token,), {
            let state = state.clone();
            move |(reset_token,)| {
                let seen = *seen_token.peek();
                if seen == reset_token {
                    return;
                }
                seen_token.set(reset_token);
                state.set(initial_state);
            }
        });
        let select = use_callback(window, cx, {
            let checkpoints = checkpoints;
            let notice = notice.clone();
            let state = state.clone();
            move |checkpoint_id: &'static str| {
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
            }
        });
        let select_value = {
            let select = select.clone();
            move |value: String| {
                let found = checkpoints.iter().find(|checkpoint| checkpoint.id == value);
                if let Some(checkpoint) = found {
                    select.call(checkpoint.id);
                }
            }
        };
        let set_mode = use_callback(window, cx, {
            let state = state.clone();
            move |mode: RewindMode| state.write().mode = mode
        });
        let rewind = use_callback(window, cx, {
            let checkpoints = checkpoints;
            let hand_off = hand_off.clone();
            let notice = notice.clone();
            let state = state.clone();
            move |()| {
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
            }
        });
        let redo = use_callback(window, cx, {
            let checkpoints = checkpoints;
            let hand_off = hand_off.clone();
            let notice = notice.clone();
            let state = state.clone();
            move |()| {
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
            }
        });
        let kept = handle.actions;
        kept.set(Some(RewindActions {
            select: select.clone(),
            set_mode: set_mode.clone(),
            rewind: rewind.clone(),
            redo: redo.clone(),
        }));
        let handle_keys = move |event: KeyDownEvent| {
            let is_escape = html::key_of(&event) == WebKey::Escape;
            let has_selection = state.peek().selected_id.is_some();
            let clears = is_escape && has_selection;
            if clears {
                prevent_default();
                state.write().selected_id = None;
            }
        };
        let entries = entries_of(checkpoints);
        let list = use_presence_list(
            window,
            cx,
            &entries,
            |entry: &CheckpointEntry| entry.checkpoint.id,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let face = face_of(checkpoints, &current);
        let panels = use_swap(window, cx, &face, |face: &PanelFace| face.key);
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
        let panel_of = {
            let rewind = rewind.clone();
            move |face: PanelFace| match face.key {
                "preview" => PreviewPanel::new(face)
                    .is_rewind_pressed(is_rewind_pressed)
                    .on_mode_change({
                        let set_mode = set_mode.clone();
                        move |event| set_mode.call(event)
                    })
                    .on_rewind({
                        let rewind = rewind.clone();
                        move |event| rewind.call(event)
                    })
                    .into_any_element(),
                "rewound" => RewoundPanel::new(face)
                    .is_redo_pressed(is_redo_pressed)
                    .on_redo({
                        let redo = redo.clone();
                        move |event| redo.call(event)
                    })
                    .into_any_element(),
                "empty" => div()
                    .look(hint_look())
                    .child("No checkpoints yet. One is saved at the start of every turn.")
                    .into_any_element(),
                _ => div()
                    .look(hint_look())
                    .child("Pick a checkpoint to see what rewinding to it would undo")
                    .into_any_element(),
            }
        };
        html::tag()
            .look(
                Look::new()
                    .surface_raised()
                    .container()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4(),
            )
            .on_key_down(handle_keys)
            .track_focus(&hand_off.focus_scope())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(
                                HistoryIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_4(),
                                ),
                            )
                            .child("Checkpoints"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(turns),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative().min_w_0())
                    .role(Role::Group)
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child("Pick a checkpoint to rewind to"),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .bg(theme().border)
                                    .absolute()
                                    .left_4()
                                    .top_6()
                                    .w(theme().hairline),
                                rail_style,
                            ]))
                            .data("aria-hidden", true),
                    )
                    .when(!is_empty, |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().translate_y(px(offset as f32)),
                                    Look::new()
                                        .bg(theme().primary.opacity(0.05))
                                        .ring(theme().hairline, theme().primary.opacity(0.4))
                                        .absolute()
                                        .left_0()
                                        .right_0()
                                        .top_0()
                                        .h_12()
                                        .rounded(theme().radius_lg)
                                        .transition(Moves::MOVE, 500, Curve::InOutStrong),
                                ]))
                                .data("aria-hidden", true)
                                .child(
                                    Chip::new()
                                        .look(
                                            Look::new()
                                                .absolute()
                                                .right_2()
                                                .top_1_2()
                                                .translate_y(relative(-0.5)),
                                        )
                                        .color(theme().primary)
                                        .child("Now"),
                                ),
                        )
                    })
                    .child(
                        RadioGroup::new()
                            .look(Look::new().relative().flex().flex_col())
                            .value(current.selected_id.unwrap_or_default())
                            .on_value_change(select_value)
                            .children(rows.into_iter().map(|row| {
                                CheckpointItem::new(row.presence).key(row.key).child(
                                    CheckpointRow::new(row.item.checkpoint)
                                        .is_selected(
                                            current.selected_id == Some(row.item.checkpoint.id),
                                        )
                                        .is_now(now_index == Some(row.item.index))
                                        .is_undone(is_after(row.item.index, now_index))
                                        .undone_word(undone_word)
                                        .is_pressed(
                                            pressed
                                                == Some(CheckpointRewindPress::Row(
                                                    row.item.checkpoint.id,
                                                )),
                                        )
                                        .can_rewind(can_rewind)
                                        .on_rewind({
                                            let rewind = rewind.clone();
                                            move |event| rewind.call(event)
                                        }),
                                )
                            })),
                    ),
            )
            .child(
                AnimatedSize::new().children(panel_rows.into_iter().map(|row| {
                    PanelRow::new(row.presence)
                        .key(row.key)
                        .content(panel_of(row.item))
                })),
            )
            .child(LiveRegion::new().message(message))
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

struct RewindDemo {
    key: Key,
    is_resting: bool,
}

component!(RewindDemo);

impl RewindDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_resting: false,
        }
    }

    pub fn is_resting(mut self, is_resting: bool) -> Self {
        self.is_resting = is_resting;
        self
    }
}

impl RenderOnce for RewindDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_resting, .. } = self;

        let round = use_signal(window, cx, || 0_u32);
        let card = use_checkpoint_rewind_handle(window, cx);
        let (pressed, press) = use_press::<CheckpointRewindPress>(window, cx);
        let reset_demo = {
            let round = round.clone();
            move || *round.write() += 1
        };
        let steps = vec![
            AutoplayStep::new(1500.0, {
                let press = press.clone();
                move || press.call(CheckpointRewindPress::Row("rounding"))
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let card = card.clone();
                move || card.select("rounding")
            }),
            AutoplayStep::new(2000.0, {
                let card = card.clone();
                move || card.set_mode(RewindMode::Both)
            }),
            AutoplayStep::new(1600.0, {
                let press = press.clone();
                move || press.call(CheckpointRewindPress::Rewind)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let card = card.clone();
                move || card.rewind()
            }),
            AutoplayStep::new(2800.0, move || press.call(CheckpointRewindPress::Redo)),
            AutoplayStep::new(PRESS_LEAD, {
                let card = card.clone();
                move || card.redo()
            }),
            AutoplayStep::new(2400.0, hold),
        ];
        let options = AutoplayOptions::new()
            .loop_after(1800.0)
            .on_reset(reset_demo);
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(39.0))
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                CheckpointRewind::new(CHECKPOINTS, initial_state_of(is_resting), card)
                    .reset_token(round())
                    .when_some(pressed(), |parent, pressed| parent.pressed(pressed))
                    .is_demonstrating(demo.is_autoplaying()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Illustrative session, no file was touched"),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}

pub struct Review16 {
    key: Key,
}

component!(Review16);
ndekoui_gpui::default_new!(Review16);

#[allow(dead_code)]
impl Review16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_resting = should_reduce_motion();
        RewindDemo::new()
            .key(is_resting.to_string())
            .is_resting(is_resting)
    }
}
