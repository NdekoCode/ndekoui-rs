use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon, FileIcon};
use ndekoui_dioxus::{cn, use_id};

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

const FILE_ROW: &str = "flex items-start gap-2 py-1 transition-[opacity,translate] duration-300 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0";

const FILE_TOGGLE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 text-muted-foreground flex h-6 w-full cursor-pointer items-center gap-1.5 rounded-md px-1.5 text-start text-xs outline-none focus-visible:ring-[3px]";

const CHEVRON: &str =
    "size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const STEP_ROW: &str =
    "relative flex gap-2.5 pb-3 transition-opacity duration-300 last:pb-0 starting:opacity-0";

const SUBLINE: &str = "text-muted-foreground min-w-0 flex-1 text-xs leading-5 transition-opacity duration-300 starting:opacity-0";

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

/// A file wears the strongest thing known about it: changed, then where the
/// bug is, then read.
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

#[component]
fn FileMarkView(mark: FileMark, hunks: Vec<Hunk>) -> Element {
    match mark {
        FileMark::Read => rsx! {
            CheckIcon { class: "text-muted-foreground size-3.5" }
            span { class: "sr-only", "Read" }
        },
        FileMark::Cause => rsx! {
            Badge { variant: BadgeVariant::Warning, "Cause" }
        },
        FileMark::Modified => rsx! {
            span { class: "flex items-center gap-1.5",
                ChangeCounts { hunks }
                ModifiedTile {}
            }
        },
    }
}

#[component]
fn FileRow(file_id: FileId, hunks_done: usize, is_cause_known: bool) -> Element {
    let file = file_of(file_id);
    let hunks = written_hunks_of(file_id, hunks_done);
    let mark = mark_of(file_id, &hunks, is_cause_known);
    let swap_key = mark_key_of(mark);
    let name_start = name_start_of(file.path);
    let (folder, name) = file.path.split_at(name_start);

    rsx! {
        li { class: FILE_ROW,
            FileIcon { class: "text-muted-foreground mt-0.5 size-3.5 shrink-0" }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate font-mono text-xs",
                    span { class: "text-muted-foreground", "{folder}" }
                    "{name}"
                }
                span { class: "text-muted-foreground text-xs leading-4", "{file.finding}" }
            }
            Swap { swap_key, class: "h-5 shrink-0",
                FileMarkView { mark, hunks }
            }
        }
    }
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// A choice holds only while the agent stays in the state it was made in:
/// once the agent starts or stops working, the list follows it again.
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

/// Open while the agent works, so each mark is seen as it changes, then
/// folded into one line.
#[component]
fn FileList(
    files_read: usize,
    hunks_done: usize,
    is_cause_known: bool,
    is_working: bool,
) -> Element {
    let mut open_choice = use_signal(|| None::<(bool, bool)>);
    let list_id = use_id();
    let is_open = open_of(open_choice(), is_working);
    let toggle = move |_| {
        let next = !is_open;
        open_choice.set(Some((is_working, next)));
    };
    let count_text = count_of(files_read, "file", None);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_open)]);
    let files = read_files_of(files_read);

    let controls = list_id.clone();

    rsx! {
        div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] mt-1.5 rounded-lg p-1",
            button {
                r#type: "button",
                "aria-expanded": "{is_open}",
                "aria-controls": controls,
                onclick: toggle,
                class: FILE_TOGGLE,
                span { class: "min-w-0 flex-1 truncate tabular-nums", "{count_text} read" }
                ChevronDownIcon { class: chevron_class }
            }
            Fold { open: is_open, id: list_id,
                ul {
                    "aria-label": "Files read",
                    class: "flex flex-col px-1.5 pb-0.5",
                    for file_id in files {
                        FileRow {
                            key: "{file_id:?}",
                            file_id,
                            hunks_done,
                            is_cause_known,
                        }
                    }
                }
            }
        }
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

/// One step of the run, with its time, what it found and, while reading,
/// the files it read. The line under the title fades in again when the
/// step ends.
#[component]
fn StepRow(
    run: StepRun,
    is_last: bool,
    files_read: usize,
    hunks_done: usize,
    is_cause_known: bool,
    is_working: bool,
    on_show: EventHandler<PanelTab>,
) -> Element {
    let step = step_of(run.id);
    let is_running = run.status == CallStatus::Running;
    let is_read_step = run.id == StepId::Read;
    let has_read_files = files_read > 0;
    let shows_files = is_read_step && has_read_files;
    let subline = subline_of(run.id, run.status);
    let current = std::iter::once(run.status);

    rsx! {
        li { class: STEP_ROW,
            if !is_last {
                span {
                    "aria-hidden": "true",
                    class: "bg-border absolute start-2 top-6 bottom-1 w-px",
                }
            }
            span { class: "flex h-5 shrink-0 items-center",
                CallStatusMark { status: run.status }
            }
            div { class: "flex min-w-0 flex-1 flex-col",
                p { class: "flex h-5 items-center gap-2 text-[13px]",
                    span { class: "min-w-0 flex-1 truncate font-medium", "{step.title}" }
                    LiveDuration {
                        item: run.timespan,
                        is_running,
                        class: "text-muted-foreground w-10 shrink-0 text-end text-xs",
                    }
                }
                div { class: "flex items-start gap-2",
                    for status in current {
                        p { key: "{status:?}", class: SUBLINE, "{subline}" }
                    }
                    if let Some(tab) = step.shown_in_tab {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_show.call(tab),
                            class: "text-muted-foreground -me-2 h-6 shrink-0 px-2",
                            {show_label_of(tab)}
                        }
                    }
                }
                if shows_files {
                    FileList {
                        files_read,
                        hunks_done,
                        is_cause_known,
                        is_working,
                    }
                }
            }
        }
    }
}

/// Steps arrive at the end of the list, where nothing sits under them yet,
/// so a fade is enough.
#[component]
pub fn WorkSteps(
    steps: Vec<StepRun>,
    files_read: usize,
    hunks_done: usize,
    is_working: bool,
    on_show: EventHandler<PanelTab>,
) -> Element {
    let is_cause_known = is_cause_known_in(&steps);
    let last_id = last_id_of(&steps);
    let runs = steps.into_iter();

    rsx! {
        ol { "aria-label": "What the agent did", class: "flex flex-col",
            for run in runs {
                StepRow {
                    key: "{run.id:?}",
                    run,
                    is_last: Some(run.id) == last_id,
                    files_read,
                    hunks_done,
                    is_cause_known,
                    is_working,
                    on_show,
                }
            }
        }
    }
}
