use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, FileIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::CallStatus;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::live_duration::LiveDuration;

use super::data::{CAUSE_FILE, FILES, FileId, HUNKS, Hunk, PanelTab, StepId, file_of, step_of};
use super::diff_view::{ChangeCounts, ModifiedTile};
use super::session::StepRun;

fn file_row_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .gap_2()
        .py_1()
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

fn file_toggle_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_6()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn step_row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .gap_2p5()
        .pb_3()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .last(|look| look.pb_0())
        .starting(|look| look.opacity(0.0))
}

fn subline_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .min_w_0()
        .flex_1()
        .text_xs()
        .line_height(rems(1.25))
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn show_label_of(tab: PanelTab) -> &'static str {
    match tab {
        PanelTab::Diff => "Open the diff",
        PanelTab::Tests => "Open the tests",
        PanelTab::Preview => "Open the preview",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FileMark {
    Read,
    Cause,
    Modified,
}

fn mark_key_of(mark: FileMark) -> String {
    let key = match mark {
        FileMark::Read => "read",
        FileMark::Cause => "cause",
        FileMark::Modified => "modified",
    };
    key.to_string()
}

fn written_hunks_of(file_id: FileId, hunks_done: usize) -> Vec<Hunk> {
    let written = HUNKS.iter().copied().take(hunks_done);
    let own = written.filter(|hunk| hunk.file_id == file_id);
    own.collect()
}

fn mark_of(file_id: FileId, hunks: &[Hunk], is_cause_known: bool) -> FileMark {
    if !hunks.is_empty() {
        return FileMark::Modified;
    }
    let is_cause = file_id == CAUSE_FILE;
    if is_cause && is_cause_known {
        return FileMark::Cause;
    }
    FileMark::Read
}

fn name_start_of(path: &str) -> usize {
    let Some(slash) = path.rfind('/') else {
        return 0;
    };
    slash + 1
}

struct FileMarkView {
    key: Key,
    mark: FileMark,
    hunks: Vec<Hunk>,
}

roots!(FileMarkView);

impl FileMarkView {
    #[track_caller]
    pub fn new(mark: FileMark, hunks: Vec<Hunk>) -> Self {
        Self {
            key: Key::here(),
            mark,
            hunks,
        }
    }
}

impl RenderRoots for FileMarkView {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { mark, hunks, .. } = self;

        match mark {
            FileMark::Read => Roots::new()
                .child(
                    CheckIcon::new()
                        .look(Look::new().text_color(theme().muted_foreground).size_3p5()),
                )
                .child(div().look(Look::new().sr_only()).child("Read")),
            FileMark::Cause => {
                Roots::new().child(Badge::new().variant(BadgeVariant::Warning).child("Cause"))
            }
            FileMark::Modified => Roots::new().child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5())
                    .child(ChangeCounts::new(hunks))
                    .child(ModifiedTile::new()),
            ),
        }
    }
}

struct FileRow {
    key: Key,
    file_id: FileId,
    hunks_done: usize,
    is_cause_known: bool,
}

component!(FileRow);

impl FileRow {
    #[track_caller]
    pub fn new(file_id: FileId) -> Self {
        Self {
            key: Key::here(),
            file_id,
            hunks_done: 0,
            is_cause_known: false,
        }
    }

    pub fn hunks_done(mut self, hunks_done: usize) -> Self {
        self.hunks_done = hunks_done;
        self
    }

    pub fn is_cause_known(mut self, is_cause_known: bool) -> Self {
        self.is_cause_known = is_cause_known;
        self
    }
}

impl RenderOnce for FileRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            file_id,
            hunks_done,
            is_cause_known,
            ..
        } = self;

        let file = file_of(file_id);
        let hunks = written_hunks_of(file_id, hunks_done);
        let mark = mark_of(file_id, &hunks, is_cause_known);
        let swap_key = mark_key_of(mark);
        let name_start = name_start_of(file.path);
        let (folder, name) = file.path.split_at(name_start);

        div()
            .look(file_row_look())
            .child(
                FileIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .mt_0p5()
                        .size_3p5()
                        .flex_shrink_0(),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        html::sentence()
                            .look(
                                Look::new()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(folder.to_string()),
                            )
                            .child(name.to_string()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(file.finding),
                    ),
            )
            .child(
                Swap::new()
                    .look(Look::new().h_5().flex_shrink_0())
                    .swap_key(swap_key)
                    .content(move || FileMarkView::new(mark, hunks.clone())),
            )
    }
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn open_of(choice: Option<(bool, bool)>, is_working: bool) -> bool {
    let Some((was_working, is_open)) = choice else {
        return is_working;
    };
    if was_working != is_working {
        return is_working;
    }
    is_open
}

fn read_files_of(files_read: usize) -> Vec<FileId> {
    let read = FILES.iter().take(files_read);
    let ids = read.map(|file| file.id);
    ids.collect()
}

struct FileList {
    key: Key,
    files_read: usize,
    hunks_done: usize,
    is_cause_known: bool,
    is_working: bool,
}

component!(FileList);

impl FileList {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            files_read: 0,
            hunks_done: 0,
            is_cause_known: false,
            is_working: false,
        }
    }

    pub fn files_read(mut self, files_read: usize) -> Self {
        self.files_read = files_read;
        self
    }

    pub fn hunks_done(mut self, hunks_done: usize) -> Self {
        self.hunks_done = hunks_done;
        self
    }

    pub fn is_cause_known(mut self, is_cause_known: bool) -> Self {
        self.is_cause_known = is_cause_known;
        self
    }

    pub fn is_working(mut self, is_working: bool) -> Self {
        self.is_working = is_working;
        self
    }
}

impl RenderOnce for FileList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            files_read,
            hunks_done,
            is_cause_known,
            is_working,
            ..
        } = self;

        let open_choice = use_signal(window, cx, || None::<(bool, bool)>);
        let list_id = use_id(window, cx);
        let is_open = open_of(open_choice(), is_working);
        let toggle = {
            let is_open = is_open.clone();
            move |_| {
                let next = !is_open;
                open_choice.set(Some((is_working, next)));
            }
        };
        let count_text = count_of(files_read, "file", None);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_open)]);
        let files = read_files_of(files_read);

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .mt_1p5()
                    .rounded(theme().radius_lg)
                    .p_1()
                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            )
            .child(
                html::button()
                    .look(file_toggle_look())
                    .aria_expanded(is_open)
                    .on_click(toggle)
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate().tabular())
                            .child(format!("{count_text} read")),
                    )
                    .child(ChevronDownIcon::new().look(own_chevron_look)),
            )
            .child(
                Fold::new().open(is_open).id(list_id).child(
                    div()
                        .look(Look::new().flex().flex_col().px_1p5().pb_0p5())
                        .role(Role::List)
                        .aria_label("Files read")
                        .children(files.into_iter().map(|file_id| {
                            FileRow::new(file_id)
                                .key(format!("{file_id:?}"))
                                .hunks_done(hunks_done)
                                .is_cause_known(is_cause_known)
                        })),
                ),
            )
    }
}

fn run_of(steps: &[StepRun], id: StepId) -> Option<StepRun> {
    let found = steps.iter().find(|run| run.id == id);
    found.copied()
}

fn last_id_of(steps: &[StepRun]) -> Option<StepId> {
    let last = steps.last();
    last.map(|run| run.id)
}

fn subline_of(id: StepId, status: CallStatus) -> &'static str {
    let step = step_of(id);
    if status == CallStatus::Done {
        return step.done_summary;
    }
    step.detail
}

fn is_cause_known_in(steps: &[StepRun]) -> bool {
    let read_step = run_of(steps, StepId::Read);
    let status = read_step.map(|run| run.status);
    status == Some(CallStatus::Done)
}

struct StepRow {
    key: Key,
    run: StepRun,
    is_last: bool,
    files_read: usize,
    hunks_done: usize,
    is_cause_known: bool,
    is_working: bool,
    on_show: EventHandler<PanelTab>,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(run: StepRun) -> Self {
        Self {
            key: Key::here(),
            run,
            is_last: false,
            files_read: 0,
            hunks_done: 0,
            is_cause_known: false,
            is_working: false,
            on_show: Callback::new(|_| {}),
        }
    }

    pub fn is_last(mut self, is_last: bool) -> Self {
        self.is_last = is_last;
        self
    }

    pub fn files_read(mut self, files_read: usize) -> Self {
        self.files_read = files_read;
        self
    }

    pub fn hunks_done(mut self, hunks_done: usize) -> Self {
        self.hunks_done = hunks_done;
        self
    }

    pub fn is_cause_known(mut self, is_cause_known: bool) -> Self {
        self.is_cause_known = is_cause_known;
        self
    }

    pub fn is_working(mut self, is_working: bool) -> Self {
        self.is_working = is_working;
        self
    }

    pub fn on_show(mut self, on_show: impl Fn(PanelTab) + 'static) -> Self {
        self.on_show = Callback::new(on_show);
        self
    }
}

impl RenderOnce for StepRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            is_last,
            files_read,
            hunks_done,
            is_cause_known,
            is_working,
            on_show,
            ..
        } = self;

        let step = step_of(run.id);
        let is_running = run.status == CallStatus::Running;
        let is_read_step = run.id == StepId::Read;
        let has_read_files = files_read > 0;
        let shows_files = is_read_step && has_read_files;
        let subline = subline_of(run.id, run.status);
        let current = std::iter::once(run.status);

        div()
            .look(step_row_look())
            .when(!is_last, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().border)
                                .absolute()
                                .left_2()
                                .top_6()
                                .bottom_1()
                                .w_px(),
                        )
                        .data("aria-hidden", true),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().h_5().flex_shrink_0().items_center())
                    .child(CallStatusMark::new().status(run.status)),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_5()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(step.title),
                            )
                            .child(
                                LiveDuration::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_10()
                                            .flex_shrink_0()
                                            .text_right()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .item(run.timespan)
                                    .is_running(is_running),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_start().gap_2())
                            .children(current.map(|status| {
                                div()
                                    .id(format!("{status:?}"))
                                    .look(subline_look())
                                    .child(subline)
                            }))
                            .when_some(step.shown_in_tab, |parent, tab| {
                                parent.child(
                                    Button::new()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .mr_neg_2()
                                                .h_6()
                                                .flex_shrink_0()
                                                .px_2(),
                                        )
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click({
                                            let tab = tab.clone();
                                            move |_| on_show.call(tab)
                                        })
                                        .child(show_label_of(tab)),
                                )
                            }),
                    )
                    .when(shows_files, |parent| {
                        parent.child(
                            FileList::new()
                                .files_read(files_read)
                                .hunks_done(hunks_done)
                                .is_cause_known(is_cause_known)
                                .is_working(is_working),
                        )
                    }),
            )
    }
}

pub struct WorkSteps {
    key: Key,
    steps: Vec<StepRun>,
    files_read: usize,
    hunks_done: usize,
    is_working: bool,
    on_show: EventHandler<PanelTab>,
}

component!(WorkSteps);

#[allow(dead_code)]
impl WorkSteps {
    #[track_caller]
    pub fn new(steps: Vec<StepRun>) -> Self {
        Self {
            key: Key::here(),
            steps,
            files_read: 0,
            hunks_done: 0,
            is_working: false,
            on_show: Callback::new(|_| {}),
        }
    }

    pub fn files_read(mut self, files_read: usize) -> Self {
        self.files_read = files_read;
        self
    }

    pub fn hunks_done(mut self, hunks_done: usize) -> Self {
        self.hunks_done = hunks_done;
        self
    }

    pub fn is_working(mut self, is_working: bool) -> Self {
        self.is_working = is_working;
        self
    }

    pub fn on_show(mut self, on_show: impl Fn(PanelTab) + 'static) -> Self {
        self.on_show = Callback::new(on_show);
        self
    }
}

impl RenderOnce for WorkSteps {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            steps,
            files_read,
            hunks_done,
            is_working,
            on_show,
            ..
        } = self;

        let is_cause_known = is_cause_known_in(&steps);
        let last_id = last_id_of(&steps);
        let runs = steps.into_iter();

        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label("What the agent did")
            .children(runs.map(|run| {
                StepRow::new(run)
                    .key(format!("{:?}", run.id))
                    .is_last(Some(run.id) == last_id)
                    .files_read(files_read)
                    .hunks_done(hunks_done)
                    .is_cause_known(is_cause_known)
                    .is_working(is_working)
                    .on_show({
                        let on_show = on_show.clone();
                        move |event| on_show.call(event)
                    })
            }))
    }
}
