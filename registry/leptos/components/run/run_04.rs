use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, RotateCcwIcon, TriangleAlertIcon};
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::run_session::resting_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::spinner::Spinner;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TerminalStatus {
    Waiting,
    Running,
    Done,
    Skipped,
}

impl TerminalStatus {
    const fn key(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Running => "running",
            Self::Done => "done",
            Self::Skipped => "skipped",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct TerminalCommand {
    id: &'static str,
    command: &'static str,
    status: TerminalStatus,
    lines: Vec<&'static str>,
    exit_code: Option<i32>,
    /// Why the command waits for a person before it runs.
    reason: Option<&'static str>,
}

/// Long output folds to its first lines once the command finishes.
const FOLD_AFTER_LINES: usize = 8;

const FOLDED_LINES: usize = 6;

fn is_finished_status(status: TerminalStatus) -> bool {
    let is_done = status == TerminalStatus::Done;
    let is_skipped = status == TerminalStatus::Skipped;
    is_done || is_skipped
}

fn is_foldable(command: &TerminalCommand) -> bool {
    let is_finished = is_finished_status(command.status);
    let is_long = command.lines.len() > FOLD_AFTER_LINES;
    is_finished && is_long
}

fn hidden_count_label_of(count: usize) -> String {
    if count == 1 {
        return "Show 1 more line".to_string();
    }
    format!("Show {count} more lines")
}

fn line_tone_of(line: &str) -> &'static str {
    let trimmed = line.trim_start();
    if trimmed.starts_with("FAIL") {
        return "text-destructive-ink";
    }
    if trimmed.starts_with("npm ERR!") {
        return "text-destructive-ink";
    }
    if trimmed.starts_with('>') {
        return "text-muted-foreground";
    }
    if trimmed.starts_with("PASS") {
        return "text-success-foreground";
    }
    "text-foreground/85"
}

fn copy_text_of(command: &TerminalCommand) -> String {
    let output = command.lines.join("\n");
    format!("$ {}\n{output}", command.command)
}

fn exit_code_text_of(exit_code: Option<i32>) -> String {
    let Some(code) = exit_code else {
        return String::new();
    };
    code.to_string()
}

fn status_key_of(command: &TerminalCommand) -> String {
    let code = exit_code_text_of(command.exit_code);
    format!("{}-{code}", command.status.key())
}

fn command_status_of(command: &TerminalCommand) -> AnyView {
    if command.status == TerminalStatus::Running {
        let label = format!("{} is running", command.command);
        return view! {
            <span class="text-muted-foreground inline-flex items-center gap-1.5 font-sans text-xs">
                <Spinner label=label class="[&_svg]:size-3.5" />
                "Running"
            </span>
        }
        .into_any();
    }
    if command.status == TerminalStatus::Waiting {
        return view! { <Badge variant=BadgeVariant::Warning>"Needs approval"</Badge> }.into_any();
    }
    if command.status == TerminalStatus::Skipped {
        return view! { <Badge variant=BadgeVariant::Secondary>"Skipped"</Badge> }.into_any();
    }
    let code = command.exit_code.unwrap_or(0);
    if code == 0 {
        return view! {
            <Badge variant=BadgeVariant::Secondary class="font-mono">
                "exit 0"
            </Badge>
        }
        .into_any();
    }
    let text = format!("exit {code}");
    view! {
        <Badge variant=BadgeVariant::Destructive class="font-mono">
            {text}
        </Badge>
    }
    .into_any()
}

/// The command a person answers: Enter on the bar runs it, Escape skips it.
#[component]
fn ApprovalBar(
    command: Memo<TerminalCommand>,
    is_approve_pressed: Signal<bool>,
    on_approve: Callback<&'static str>,
    on_skip: Callback<&'static str>,
) -> impl IntoView {
    let id = command.get_untracked().id;
    let label = move || {
        let text = command.get().command;
        format!("{text} needs your approval. Enter runs it, Escape skips it.")
    };
    let reason = move || command.get().reason.unwrap_or_default();
    let decide_from_keys = move |event: ev::KeyboardEvent| {
        let is_on_group = event.target() == event.current_target();
        let key = event.key();
        let is_enter = key == "Enter";
        let is_enter_on_group = is_enter && is_on_group;
        if is_enter_on_group {
            event.prevent_default();
            on_approve.run(id);
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            on_skip.run(id);
        }
    };
    let run_class = Signal::derive(move || pressed_solid_of(is_approve_pressed.get()).to_string());
    view! {
        <div class="@container">
            <div
                role="group"
                tabindex="0"
                aria-label=label
                on:keydown=decide_from_keys
                class="bg-warning/10 focus-visible:ring-ring/25 mt-2 flex flex-col gap-2.5 rounded-lg p-2.5 font-sans outline-none focus-visible:ring-[3px] @lg:flex-row @lg:items-center"
            >
                <p class="text-warning-foreground flex min-w-0 flex-1 items-start gap-2 text-xs leading-5">
                    <TriangleAlertIcon class="mt-0.5 size-3.5 shrink-0" />
                    {reason}
                </p>
                <div class="flex shrink-0 items-center gap-2">
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| on_approve.run(id)
                        class=run_class
                    >
                        "Run"
                        <Kbd class="ms-0.5">"Enter"</Kbd>
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| on_skip.run(id)
                    >
                        "Skip"
                        <Kbd class="ms-0.5">"Esc"</Kbd>
                    </Button>
                </div>
            </div>
        </div>
    }
}

const LINE_CLASS: &str = "block min-h-[1lh] break-words whitespace-pre-wrap transition-opacity duration-150 starting:opacity-0";

fn line_class_of(line: &str) -> String {
    cn(&[LINE_CLASS, line_tone_of(line)])
}

fn numbered_of(lines: Vec<&'static str>) -> Vec<(usize, &'static str)> {
    lines.into_iter().enumerate().collect()
}

/// Lines keep their place: only a new line fades in.
#[component]
fn OutputLines(#[prop(into)] lines: Signal<Vec<&'static str>>) -> impl IntoView {
    view! {
        <For each=move || numbered_of(lines.get()) key=|entry| *entry let:entry>
            <span class=line_class_of(entry.1)>{entry.1}</span>
        </For>
    }
}

fn fold_toggle_label_of(is_expanded: bool, hidden_count: usize) -> String {
    if is_expanded {
        return "Show fewer lines".to_string();
    }
    hidden_count_label_of(hidden_count)
}

fn first_lines_of(lines: &[&'static str]) -> Vec<&'static str> {
    let end = lines.len().min(FOLDED_LINES);
    lines[..end].to_vec()
}

fn later_lines_of(lines: &[&'static str]) -> Vec<&'static str> {
    let start = lines.len().min(FOLDED_LINES);
    lines[start..].to_vec()
}

fn command_in_list(commands: &[TerminalCommand], id: &str) -> Option<TerminalCommand> {
    commands.iter().find(|command| command.id == id).cloned()
}

/// Lines stream straight into the block: nothing resizes it line by line.
/// Only what a person or the end of the command changes at once is
/// animated, the lines that fold away and the approval bar.
#[component]
fn CommandBlock(
    first: TerminalCommand,
    commands: Signal<Vec<TerminalCommand>>,
    is_approve_pressed: Signal<bool>,
    on_approve: Callback<&'static str>,
    on_skip: Callback<&'static str>,
    on_rerun: Callback<&'static str>,
) -> impl IntoView {
    let id = first.id;
    let first = StoredValue::new(first);
    let command = Memo::new(move |_| {
        let current = commands.with(|commands| command_in_list(commands, id));
        current.unwrap_or_else(|| first.get_value())
    });
    let is_expanded = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let foldable = Signal::derive(move || command.with(is_foldable));
    let is_folded = Signal::derive(move || foldable.get() && !is_expanded.get());
    let hidden_count =
        move || command.with(|command| command.lines.len().saturating_sub(FOLDED_LINES));
    let is_waiting =
        Signal::derive(move || command.with(|command| command.status == TerminalStatus::Waiting));
    let is_finished =
        Signal::derive(move || command.with(|command| is_finished_status(command.status)));
    let is_empty_finished = move || {
        let is_empty = command.with(|command| command.lines.is_empty());
        is_finished.get() && is_empty
    };
    let first_lines =
        Signal::derive(move || command.with(|command| first_lines_of(&command.lines)));
    // The folded lines stay drawn while their box leaves.
    let later_lines = Memo::new(move |previous: Option<&Vec<&'static str>>| {
        let next = command.with(|command| later_lines_of(&command.lines));
        if !next.is_empty() {
            return next;
        }
        previous.cloned().unwrap_or_default()
    });
    let shows_later_lines = Signal::derive(move || {
        let has_later_lines = command.with(|command| command.lines.len() > FOLDED_LINES);
        has_later_lines && !is_folded.get()
    });
    let toggle_label =
        Signal::derive(move || fold_toggle_label_of(is_expanded.get(), hidden_count()));
    let later_presence = use_presence(shows_later_lines, motion);
    let approval_presence = use_presence(is_waiting, motion);
    let status_key = Signal::derive(move || command.with(status_key_of));
    let copy_text = Signal::derive(move || command.with(copy_text_of));
    let copy_label =
        Signal::derive(move || format!("Copy {} and its output", command.get().command));
    let rerun_label = move || format!("Run {} again", command.get().command);
    let toggle_fold = move |_: ev::MouseEvent| is_expanded.update(|current| *current = !*current);
    let rerun = move |_: ev::MouseEvent| {
        is_expanded.set(false);
        on_rerun.run(id);
    };
    view! {
        <div class="flex flex-col px-3 py-2.5">
            <div class="flex min-h-6 items-center gap-2">
                <span aria-hidden="true" class="text-muted-foreground select-none">
                    "$"
                </span>
                <code class="min-w-0 flex-1 truncate">{move || command.get().command}</code>
                <Swap swap_key=status_key>{command.with_untracked(command_status_of)}</Swap>
                <CopyButton text=copy_text label=copy_label />
                <Show when=move || is_finished.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=rerun_label
                        on_click=rerun
                        class="text-muted-foreground size-6"
                    >
                        <RotateCcwIcon class="size-3.5" />
                    </Button>
                </Show>
            </div>
            <div class="flex flex-col">
                <OutputLines lines=first_lines />
                <Show when=move || later_presence.is_mounted()>
                    <div
                        class="flex flex-col overflow-hidden"
                        style=move || later_presence.style()
                        node_ref=later_presence.node()
                    >
                        <OutputLines lines=later_lines />
                    </div>
                </Show>
                <Show when=is_empty_finished>
                    <span class="text-muted-foreground font-sans">"No output"</span>
                </Show>
                <Show when=move || foldable.get()>
                    <button
                        type="button"
                        aria-expanded=move || is_expanded.get().to_string()
                        on:click=toggle_fold
                        class="text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 mt-1 w-fit cursor-pointer rounded-md font-sans text-xs outline-none focus-visible:ring-[3px]"
                    >
                        <Swap swap_key=toggle_label>{toggle_label.get_untracked()}</Swap>
                    </button>
                </Show>
                <Show when=move || approval_presence.is_mounted()>
                    <div
                        class="-m-1 overflow-hidden p-1"
                        style=move || approval_presence.style()
                        node_ref=approval_presence.node()
                    >
                        <ApprovalBar
                            command=command
                            is_approve_pressed=is_approve_pressed
                            on_approve=on_approve
                            on_skip=on_skip
                        />
                    </div>
                </Show>
            </div>
        </div>
    }
}

/// An agent's terminal: each command with its streamed output, a fold for
/// long output, an approval bar for a command that waits on a person, and
/// a way back to the latest output once a person scrolled up.
#[component]
fn AgentTerminal(
    commands: Signal<Vec<TerminalCommand>>,
    agent_name: &'static str,
    series: SeriesSlot,
    cwd: &'static str,
    on_approve: Callback<&'static str>,
    on_skip: Callback<&'static str>,
    on_rerun: Callback<&'static str>,
    /// Shows Run held down on the command that waits, for a demonstration
    /// that presses it.
    is_approve_pressed: Signal<bool>,
) -> impl IntoView {
    let follow_options = FollowBottomOptions {
        tracks_pinned: true,
    };
    let follow = use_follow_bottom(follow_options);
    let has_commands = move || commands.with(|commands| !commands.is_empty());
    let chip_color = series_color_of(series);
    let label = format!("{agent_name} terminal");
    view! {
        <section
            aria-label=label
            class="bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex items-center gap-2 px-1">
                <Chip color=chip_color>{agent_name}</Chip>
                <span class="text-muted-foreground min-w-0 truncate font-mono text-xs">{cwd}</span>
            </header>
            <div class="relative">
                <div
                    node_ref=follow.scroller
                    role="log"
                    aria-label="Commands and their output"
                    tabindex="0"
                    on:scroll=move |_| follow.update_pinned()
                    class="bg-foreground/[0.03] dark:bg-foreground/[0.05] focus-visible:ring-ring/25 max-h-80 overflow-y-auto rounded-lg font-mono text-xs leading-5 outline-none focus-visible:ring-[3px]"
                >
                    <div node_ref=follow.content.node() class="flex flex-col py-1">
                        <For each=move || commands.get() key=|command| command.id let:command>
                            <CommandBlock
                                first=command
                                commands=commands
                                is_approve_pressed=is_approve_pressed
                                on_approve=on_approve
                                on_skip=on_skip
                                on_rerun=on_rerun
                            />
                        </For>
                        <Show when=move || !has_commands()>
                            <p class="text-muted-foreground px-3 py-2.5 font-sans">
                                "Commands show here as the agent runs them"
                            </p>
                        </Show>
                    </div>
                </div>
                <Show when=move || !follow.is_pinned()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| follow.jump_to_bottom()
                        class="absolute end-2 bottom-2"
                    >
                        <ChevronDownIcon />
                        "Latest output"
                    </Button>
                </Show>
            </div>
        </section>
    }
}

struct CommandSpec {
    command: &'static str,
    lines: &'static [&'static str],
    exit_code: i32,
    reason: Option<&'static str>,
}

const NPM_TEST: CommandSpec = CommandSpec {
    command: "npm test",
    exit_code: 1,
    lines: &[
        "> brightmoor-review@1.4.0 test",
        "> jest --ci",
        "",
        "FAIL src/pricing.test.ts",
        "  pricing > applies the Q3 list price to bulk lines",
        "    Expected: 17.9",
        "    Received: 18.4",
        "",
        "      42 |   const line = bulkLine('BM-2210', 400);",
        "    > 43 |   expect(priceOf(line, 'Q3')).toBe(17.9);",
        "      44 | });",
        "",
        "PASS src/invoices.test.ts",
        "PASS src/currency.test.ts",
        "PASS src/email.test.ts",
        "PASS src/vendors.test.ts",
        "PASS src/totals.test.ts",
        "",
        "Test Suites: 1 failed, 5 passed, 6 total",
        "Tests:       1 failed, 47 passed, 48 total",
        "Snapshots:   0 total",
        "Time:        3.12 s",
        "Ran all test suites.",
        "npm ERR! Test failed. See above for more details.",
    ],
    reason: None,
};

const GIT_DIFF: CommandSpec = CommandSpec {
    command: "git diff --stat",
    exit_code: 0,
    lines: &[
        " src/pricing.ts         | 14 +++++++-------",
        " src/pricing.test.ts    |  6 ++++--",
        " data/brightmoor-q3.csv | 42 ++++++++++++++++++++",
        " 3 files changed, 53 insertions(+), 9 deletions(-)",
    ],
    reason: None,
};

const CLEAR_CACHE: CommandSpec = CommandSpec {
    command: "rm -rf ./tmp/cache",
    exit_code: 0,
    lines: &[],
    reason: Some("Deletes 214 cached files. They are not in git, so this cannot be undone."),
};

const PRICING_TEST: CommandSpec = CommandSpec {
    command: "npm test -- pricing",
    exit_code: 0,
    lines: &[
        "> brightmoor-review@1.4.0 test",
        "> jest --ci pricing",
        "",
        "PASS src/pricing.test.ts",
        "",
        "Test Suites: 1 passed, 1 total",
        "Tests:       8 passed, 8 total",
        "Snapshots:   0 total",
        "Time:        0.94 s",
        "Ran all test suites matching /pricing/i.",
    ],
    reason: None,
};

fn spec_of(id: &str) -> Option<&'static CommandSpec> {
    match id {
        "test" => Some(&NPM_TEST),
        "diff" => Some(&GIT_DIFF),
        "cache" => Some(&CLEAR_CACHE),
        "retest" => Some(&PRICING_TEST),
        _ => None,
    }
}

fn line_count_of(id: &str) -> usize {
    let Some(spec) = spec_of(id) else {
        return 0;
    };
    spec.lines.len()
}

const CODER_NAME: &str = "Coder";

const CODER_SERIES: SeriesSlot = SeriesSlot::Five;

/// Output lands a few lines at a time, the way a process flushes it: one
/// render and one scroll per batch.
const LINES_PER_BATCH: usize = 3;

const BATCH_MS: u64 = 300;

const SETTLE_MS: u64 = 250;

const BATCH_STEP: f64 = BATCH_MS as f64;

const SETTLE_STEP: f64 = SETTLE_MS as f64;

/// A command that waits on a person is run by the demonstration after this
/// long.
const APPROVE_AFTER_MS: f64 = 2500.0;

const LOOP_AFTER_MS: f64 = 3000.0;

/// Who prints a command: the script plays its first run, a person's rerun
/// is played by their own click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Script,
    Hand,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct ShellState {
    commands: Vec<TerminalCommand>,
    /// The command the script is playing, if any.
    scripted_id: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
enum ShellAction {
    Start(&'static str),
    Print {
        id: &'static str,
        count: usize,
        by: Source,
    },
    Exit {
        id: &'static str,
        by: Source,
    },
    Approve(&'static str),
    Skip(&'static str),
    Rerun(&'static str),
}

type ShellStep = SessionStep<ShellState, ShellAction>;

fn first_status_of(spec: &CommandSpec) -> TerminalStatus {
    if spec.reason.is_some() {
        return TerminalStatus::Waiting;
    }
    TerminalStatus::Running
}

fn command_in<'a>(state: &'a ShellState, id: &str) -> Option<&'a TerminalCommand> {
    state.commands.iter().find(|command| command.id == id)
}

fn with_command(state: &ShellState, next: TerminalCommand) -> ShellState {
    let mut commands = state.commands.clone();
    for command in &mut commands {
        if command.id == next.id {
            *command = next.clone();
        }
    }
    ShellState {
        commands,
        scripted_id: state.scripted_id,
    }
}

fn is_printed_by(state: &ShellState, id: &str, by: Source) -> bool {
    let is_scripted = state.scripted_id == Some(id);
    if by == Source::Script {
        return is_scripted;
    }
    !is_scripted
}

fn started(state: &ShellState, id: &'static str) -> ShellState {
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    let is_known = command_in(state, id).is_some();
    if is_known {
        return state.clone();
    }
    let command = TerminalCommand {
        id,
        command: spec.command,
        status: first_status_of(spec),
        lines: Vec::new(),
        exit_code: None,
        reason: spec.reason,
    };
    let mut commands = state.commands.clone();
    commands.push(command);
    ShellState {
        commands,
        scripted_id: Some(id),
    }
}

/// The running command, when the action comes from whoever is printing it.
fn printable_in<'a>(state: &'a ShellState, id: &str, by: Source) -> Option<&'a TerminalCommand> {
    let command = command_in(state, id)?;
    let is_running = command.status == TerminalStatus::Running;
    let is_theirs = is_printed_by(state, id, by);
    let is_printable = is_running && is_theirs;
    if !is_printable {
        return None;
    }
    Some(command)
}

fn printed(state: &ShellState, id: &str, count: usize, by: Source) -> ShellState {
    let Some(command) = printable_in(state, id, by) else {
        return state.clone();
    };
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    let end = count.min(spec.lines.len());
    let lines = spec.lines[..end].to_vec();
    let next = TerminalCommand {
        lines,
        ..command.clone()
    };
    with_command(state, next)
}

fn scripted_after_exit(state: &ShellState, by: Source) -> Option<&'static str> {
    if by == Source::Script {
        return None;
    }
    state.scripted_id
}

fn exited(state: &ShellState, id: &str, by: Source) -> ShellState {
    let Some(command) = printable_in(state, id, by) else {
        return state.clone();
    };
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    let done = TerminalCommand {
        status: TerminalStatus::Done,
        lines: spec.lines.to_vec(),
        exit_code: Some(spec.exit_code),
        ..command.clone()
    };
    let next = with_command(state, done);
    ShellState {
        scripted_id: scripted_after_exit(state, by),
        ..next
    }
}

fn is_waiting_command(command: Option<&TerminalCommand>) -> bool {
    let Some(command) = command else {
        return false;
    };
    command.status == TerminalStatus::Waiting
}

fn approved(state: &ShellState, id: &str) -> ShellState {
    let command = command_in(state, id);
    if !is_waiting_command(command) {
        return state.clone();
    }
    let Some(command) = command else {
        return state.clone();
    };
    let next = TerminalCommand {
        status: TerminalStatus::Running,
        ..command.clone()
    };
    with_command(state, next)
}

fn scripted_after_skip(state: &ShellState, id: &str) -> Option<&'static str> {
    if state.scripted_id == Some(id) {
        return None;
    }
    state.scripted_id
}

fn skipped(state: &ShellState, id: &str) -> ShellState {
    let command = command_in(state, id);
    if !is_waiting_command(command) {
        return state.clone();
    }
    let Some(command) = command else {
        return state.clone();
    };
    let next = TerminalCommand {
        status: TerminalStatus::Skipped,
        ..command.clone()
    };
    let next_state = with_command(state, next);
    ShellState {
        scripted_id: scripted_after_skip(state, id),
        ..next_state
    }
}

/// A command that needed approval asks again before it runs a second time.
fn rerun(state: &ShellState, id: &str) -> ShellState {
    let Some(command) = command_in(state, id) else {
        return state.clone();
    };
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    if !is_finished_status(command.status) {
        return state.clone();
    }
    let again = TerminalCommand {
        status: first_status_of(spec),
        lines: Vec::new(),
        exit_code: None,
        ..command.clone()
    };
    with_command(state, again)
}

fn reducer(state: &ShellState, action: &ShellAction) -> ShellState {
    match *action {
        ShellAction::Start(id) => started(state, id),
        ShellAction::Print { id, count, by } => printed(state, id, count, by),
        ShellAction::Exit { id, by } => exited(state, id, by),
        ShellAction::Approve(id) => approved(state, id),
        ShellAction::Skip(id) => skipped(state, id),
        ShellAction::Rerun(id) => rerun(state, id),
    }
}

/// How many lines show after each batch: 3, 6, 9 and so on up to all of
/// them.
fn batch_ends_of(line_count: usize) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut end = LINES_PER_BATCH;
    while end < line_count {
        ends.push(end);
        end += LINES_PER_BATCH;
    }
    if line_count > 0 {
        ends.push(line_count);
    }
    ends
}

fn print_step(id: &'static str, count: usize) -> ShellStep {
    let action = ShellAction::Print {
        id,
        count,
        by: Source::Script,
    };
    SessionStep::new(BATCH_STEP, action)
}

fn scripted_run(id: &'static str, start_after: f64) -> Vec<ShellStep> {
    let mut steps = vec![SessionStep::new(start_after, ShellAction::Start(id))];
    let ends = batch_ends_of(line_count_of(id));
    for count in ends {
        steps.push(print_step(id, count));
    }
    let exit = ShellAction::Exit {
        id,
        by: Source::Script,
    };
    steps.push(SessionStep::new(SETTLE_STEP, exit));
    steps
}

fn is_cache_decided(state: &ShellState) -> bool {
    let command = command_in(state, "cache");
    let is_asked = command.is_some();
    let is_waiting = is_waiting_command(command);
    is_asked && !is_waiting
}

fn script() -> Vec<ShellStep> {
    let approve = SessionStep::new(APPROVE_AFTER_MS, ShellAction::Approve("cache"))
        .by(StepBy::Person)
        .press("run")
        .answered_when(is_cache_decided);
    let cache_exit = ShellAction::Exit {
        id: "cache",
        by: Source::Script,
    };
    let mut steps = scripted_run("test", 700.0);
    steps.extend(scripted_run("diff", 300.0));
    steps.push(SessionStep::new(500.0, ShellAction::Start("cache")));
    steps.push(approve);
    steps.push(SessionStep::new(700.0, cache_exit));
    steps.extend(scripted_run("retest", 400.0));
    steps
}

fn session_config() -> SessionConfig<ShellState, ShellAction> {
    let steps = script();
    let initial = ShellState::default();
    let resting = resting_of(initial.clone(), &steps, |state, action, _| {
        reducer(state, action)
    });
    SessionConfig::new(reducer, initial, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(commands: &[TerminalCommand]) -> String {
    let Some(last) = commands.last() else {
        return String::new();
    };
    if last.status == TerminalStatus::Waiting {
        return format!("{} needs your approval", last.command);
    }
    if last.status == TerminalStatus::Skipped {
        return format!("Skipped {}", last.command);
    }
    if last.status == TerminalStatus::Running {
        return format!("Running {}", last.command);
    }
    let code = last.exit_code.unwrap_or(0);
    format!("{} exited with code {code}", last.command)
}

fn is_settled_of(commands: &[TerminalCommand]) -> bool {
    commands
        .iter()
        .all(|command| is_finished_status(command.status))
}

fn needs_approval(id: &str) -> bool {
    let Some(spec) = spec_of(id) else {
        return false;
    };
    spec.reason.is_some()
}

/// An agent's terminal that runs four commands: a failing test run, a diff,
/// a cache clean that waits for approval, and a passing rerun.
#[component]
pub fn Run04() -> impl IntoView {
    let timeouts = use_timeouts();
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let commands = Signal::derive(move || state.get().commands);
    let spoken = Signal::derive(move || {
        let announcement = commands.with(|commands| announcement_of(commands));
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let can_replay = Signal::derive(move || {
        let is_settled = commands.with(|commands| is_settled_of(commands));
        let is_over = is_finished.get() && is_settled;
        is_over && !is_autoplaying.get()
    });
    let is_approve_pressed = Signal::derive(move || pressed.get() == Some("run"));
    let stream = move |id: &'static str| {
        let Some(spec) = spec_of(id) else {
            return;
        };
        let ends = batch_ends_of(spec.lines.len());
        for (index, count) in ends.iter().copied().enumerate() {
            let batch_number = index + 1;
            let print_delay = BATCH_MS * batch_number as u64;
            let print = ShellAction::Print {
                id,
                count,
                by: Source::Hand,
            };
            timeouts.schedule(move || act.run(print), print_delay);
        }
        let print_time = BATCH_MS * ends.len() as u64;
        let exit_delay = print_time + SETTLE_MS;
        let exit = ShellAction::Exit {
            id,
            by: Source::Hand,
        };
        timeouts.schedule(move || act.run(exit), exit_delay);
    };
    // The script prints the command it asked about. Any other approved
    // command is printed from here.
    let approve = Callback::new(move |id: &'static str| {
        let is_scripted = state.with_untracked(|state| state.scripted_id == Some(id));
        act.run(ShellAction::Approve(id));
        if !is_scripted {
            stream(id);
        }
    });
    let skip = Callback::new(move |id: &'static str| act.run(ShellAction::Skip(id)));
    let rerun_command = Callback::new(move |id: &'static str| {
        act.run(ShellAction::Rerun(id));
        if !needs_approval(id) {
            stream(id);
        }
    });
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[26.5rem] w-full max-w-[40rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <AgentTerminal
                    commands=commands
                    agent_name=CODER_NAME
                    series=CODER_SERIES
                    cwd="~/work/brightmoor-review"
                    on_approve=approve
                    on_skip=skip
                    on_rerun=rerun_command
                    is_approve_pressed=is_approve_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=replay />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}
