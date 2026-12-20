use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, FileIcon};
use ndekoui_leptos::{cn, use_id};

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

fn mark_view(mark: FileMark, hunks: Vec<Hunk>) -> AnyView {
    match mark {
        FileMark::Read => view! {
            <CheckIcon class="text-muted-foreground size-3.5" />
            <span class="sr-only">"Read"</span>
        }
        .into_any(),
        FileMark::Cause => {
            view! { <Badge variant=BadgeVariant::Warning>"Cause"</Badge> }.into_any()
        }
        FileMark::Modified => view! {
            <span class="flex items-center gap-1.5">
                <ChangeCounts hunks=hunks />
                <ModifiedTile />
            </span>
        }
        .into_any(),
    }
}

#[component]
fn FileRow(
    file_id: FileId,
    hunks_done: Signal<usize>,
    is_cause_known: Signal<bool>,
) -> impl IntoView {
    let file = file_of(file_id);
    let hunks = Memo::new(move |_| written_hunks_of(file_id, hunks_done.get()));
    let mark =
        Memo::new(move |_| hunks.with(|hunks| mark_of(file_id, hunks, is_cause_known.get())));
    let swap_key = Signal::derive(move || mark_key_of(mark.get()));
    let name_start = name_start_of(file.path);
    let (folder, name) = file.path.split_at(name_start);

    view! {
        <li class=FILE_ROW>
            <FileIcon class="text-muted-foreground mt-0.5 size-3.5 shrink-0" />
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate font-mono text-xs">
                    <span class="text-muted-foreground">{folder}</span>
                    {name}
                </span>
                <span class="text-muted-foreground text-xs leading-4">{file.finding}</span>
            </span>
            <Swap swap_key=swap_key class="h-5 shrink-0">
                {move || mark_view(mark.get(), hunks.get())}
            </Swap>
        </li>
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
    files_read: Signal<usize>,
    hunks_done: Signal<usize>,
    is_cause_known: Signal<bool>,
    is_working: Signal<bool>,
) -> impl IntoView {
    let open_choice = RwSignal::new(None::<(bool, bool)>);
    let list_id = use_id();
    let is_open = Signal::derive(move || open_of(open_choice.get(), is_working.get()));
    let toggle = move |_| {
        let was_working = is_working.get_untracked();
        let next = !is_open.get_untracked();
        open_choice.set(Some((was_working, next)));
    };
    let expanded = move || is_open.get().to_string();
    let count_text = move || count_of(files_read.get(), "file", None);
    let chevron_class = move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]);
    let files = move || read_files_of(files_read.get());

    view! {
        <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] mt-1.5 rounded-lg p-1">
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=list_id.clone()
                on:click=toggle
                class=FILE_TOGGLE
            >
                <span class="min-w-0 flex-1 truncate tabular-nums">{count_text} " read"</span>
                <ChevronDownIcon class=Signal::derive(chevron_class) />
            </button>
            <Fold open=is_open id=list_id>
                <ul aria-label="Files read" class="flex flex-col px-1.5 pb-0.5">
                    <For each=files key=|file_id| *file_id let:file_id>
                        <FileRow file_id=file_id hunks_done=hunks_done is_cause_known=is_cause_known />
                    </For>
                </ul>
            </Fold>
        </div>
    }
}

fn run_of(steps: &[StepRun], id: StepId) -> Option<StepRun> {
    let found = steps.iter().find(|run| run.id == id);
    found.copied()
}

fn is_last_of(steps: &[StepRun], id: StepId) -> bool {
    let last = steps.last();
    let last_id = last.map(|run| run.id);
    last_id == Some(id)
}

fn subline_of(id: StepId, status: CallStatus) -> &'static str {
    let step = step_of(id);
    if status == CallStatus::Done {
        return step.done_summary;
    }
    step.detail
}

/// One step of the run, with its time, what it found and, while reading,
/// the files it read. The line under the title fades in again when the
/// step ends.
#[component]
fn StepRow(
    id: StepId,
    steps: Signal<Vec<StepRun>>,
    files_read: Signal<usize>,
    hunks_done: Signal<usize>,
    is_cause_known: Signal<bool>,
    is_working: Signal<bool>,
    on_show: Callback<PanelTab>,
) -> impl IntoView {
    let step = step_of(id);
    let run = Memo::new(move |_| steps.with(|steps| run_of(steps, id)));
    let status = Signal::derive(move || {
        let found = run.get();
        found.map(|run| run.status).unwrap_or_default()
    });
    let timespan = Signal::derive(move || {
        let found = run.get();
        found.map(|run| run.timespan).unwrap_or_default()
    });
    let is_running = Signal::derive(move || status.get() == CallStatus::Running);
    let is_last = move || steps.with(|steps| is_last_of(steps, id));
    let is_read_step = id == StepId::Read;
    let shows_files = move || is_read_step && files_read.get() > 0;
    let show_button = move || {
        let tab = step.shown_in_tab?;
        let button = view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=move |_| on_show.run(tab)
                class="text-muted-foreground -me-2 h-6 shrink-0 px-2"
            >
                {show_label_of(tab)}
            </Button>
        };
        Some(button)
    };

    view! {
        <li class=STEP_ROW>
            <Show when=move || !is_last()>
                <span aria-hidden="true" class="bg-border absolute start-2 top-6 bottom-1 w-px"></span>
            </Show>
            <span class="flex h-5 shrink-0 items-center">
                <CallStatusMark status=status />
            </span>
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="flex h-5 items-center gap-2 text-[13px]">
                    <span class="min-w-0 flex-1 truncate font-medium">{step.title}</span>
                    <LiveDuration
                        item=timespan
                        is_running=is_running
                        class="text-muted-foreground w-10 shrink-0 text-end text-xs"
                    />
                </p>
                <div class="flex items-start gap-2">
                    <For each=move || [status.get()] key=|status| *status let:current>
                        <p class=SUBLINE>{subline_of(id, current)}</p>
                    </For>
                    {show_button}
                </div>
                <Show when=shows_files>
                    <FileList
                        files_read=files_read
                        hunks_done=hunks_done
                        is_cause_known=is_cause_known
                        is_working=is_working
                    />
                </Show>
            </div>
        </li>
    }
}

fn step_ids_of(steps: &[StepRun]) -> Vec<StepId> {
    let ids = steps.iter().map(|run| run.id);
    ids.collect()
}

fn is_cause_known_in(steps: &[StepRun]) -> bool {
    let read_step = run_of(steps, StepId::Read);
    let status = read_step.map(|run| run.status);
    status == Some(CallStatus::Done)
}

/// Steps arrive at the end of the list, where nothing sits under them yet,
/// so a fade is enough.
#[component]
pub fn WorkSteps(
    #[prop(into)] steps: Signal<Vec<StepRun>>,
    #[prop(into)] files_read: Signal<usize>,
    #[prop(into)] hunks_done: Signal<usize>,
    #[prop(into)] is_working: Signal<bool>,
    on_show: Callback<PanelTab>,
) -> impl IntoView {
    let is_cause_known = Signal::derive(move || steps.with(|steps| is_cause_known_in(steps)));
    let ids = move || steps.with(|steps| step_ids_of(steps));

    view! {
        <ol aria-label="What the agent did" class="flex flex-col">
            <For each=ids key=|id| *id let:id>
                <StepRow
                    id=id
                    steps=steps
                    files_read=files_read
                    hunks_done=hunks_done
                    is_cause_known=is_cause_known
                    is_working=is_working
                    on_show=on_show
                />
            </For>
        </ol>
    }
}
