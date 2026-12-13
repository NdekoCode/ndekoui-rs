use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, RotateCcwIcon, TriangleAlertIcon};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::use_prefers_reduced_motion;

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

fn command_status_of(command: &TerminalCommand) -> Element {
    if command.status == TerminalStatus::Running {
        let label = format!("{} is running", command.command);
        return rsx! {
            span { class: "text-muted-foreground inline-flex items-center gap-1.5 font-sans text-xs",
                Spinner { label, class: "[&_svg]:size-3.5" }
                "Running"
            }
        };
    }
    if command.status == TerminalStatus::Waiting {
        return rsx! {
            Badge { variant: BadgeVariant::Warning, "Needs approval" }
        };
    }
    if command.status == TerminalStatus::Skipped {
        return rsx! {
            Badge { variant: BadgeVariant::Secondary, "Skipped" }
        };
    }
    let code = command.exit_code.unwrap_or(0);
    if code == 0 {
        return rsx! {
            Badge { variant: BadgeVariant::Secondary, class: "font-mono", "exit 0" }
        };
    }
    rsx! {
        Badge { variant: BadgeVariant::Destructive, class: "font-mono", "exit {code}" }
    }
}

fn decide_from_keys(
    event: &KeyboardEvent,
    id: &'static str,
    on_approve: EventHandler<&'static str>,
    on_skip: EventHandler<&'static str>,
) {
    let key = event.key();
    if key == Key::Enter {
        event.prevent_default();
        on_approve.call(id);
        return;
    }
    if key == Key::Escape {
        event.prevent_default();
        on_skip.call(id);
    }
}

/// Enter on a button presses that button: only Enter on the bar itself
/// runs the command.
fn keep_enter_on_button(event: &KeyboardEvent) {
    if event.key() == Key::Enter {
        event.stop_propagation();
    }
}

/// The command a person answers: Enter on the bar runs it, Escape skips it.
#[component]
fn ApprovalBar(
    command: TerminalCommand,
    is_approve_pressed: bool,
    on_approve: EventHandler<&'static str>,
    on_skip: EventHandler<&'static str>,
) -> Element {
    let id = command.id;
    let label = format!(
        "{} needs your approval. Enter runs it, Escape skips it.",
        command.command
    );
    let reason = command.reason.unwrap_or_default();
    rsx! {
        div { class: "@container",
            div {
                role: "group",
                tabindex: "0",
                "aria-label": label,
                onkeydown: move |event: KeyboardEvent| decide_from_keys(&event, id, on_approve, on_skip),
                class: "bg-warning/10 focus-visible:ring-ring/25 mt-2 flex flex-col gap-2.5 rounded-lg p-2.5 font-sans outline-none focus-visible:ring-[3px] @lg:flex-row @lg:items-center",
                p { class: "text-warning-foreground flex min-w-0 flex-1 items-start gap-2 text-xs leading-5",
                    TriangleAlertIcon { class: "mt-0.5 size-3.5 shrink-0" }
                    "{reason}"
                }
                div {
                    class: "flex shrink-0 items-center gap-2",
                    onkeydown: move |event: KeyboardEvent| keep_enter_on_button(&event),
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        onclick: move |_: MouseEvent| on_approve.call(id),
                        class: pressed_solid_of(is_approve_pressed),
                        "Run"
                        Kbd { class: "ms-0.5", "Enter" }
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_: MouseEvent| on_skip.call(id),
                        "Skip"
                        Kbd { class: "ms-0.5", "Esc" }
                    }
                }
            }
        }
    }
}

const LINE_CLASS: &str = "block min-h-[1lh] break-words whitespace-pre-wrap transition-opacity duration-150 starting:opacity-0";

fn line_class_of(line: &str) -> String {
    cn(&[LINE_CLASS, line_tone_of(line)])
}

/// Lines keep their place: only a new line fades in.
#[component]
fn OutputLines(lines: Vec<&'static str>) -> Element {
    rsx! {
        for (index, line) in lines.into_iter().enumerate() {
            span { key: "{index}-{line}", class: line_class_of(line), "{line}" }
        }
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

/// Lines stream straight into the block: nothing resizes it line by line.
/// Only what a person or the end of the command changes at once is
/// animated, the lines that fold away and the approval bar.
#[component]
fn CommandBlock(
    command: TerminalCommand,
    is_approve_pressed: bool,
    on_approve: EventHandler<&'static str>,
    on_skip: EventHandler<&'static str>,
    on_rerun: EventHandler<&'static str>,
) -> Element {
    let id = command.id;
    let mut is_expanded = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let foldable = is_foldable(&command);
    let is_folded = foldable && !is_expanded();
    let hidden_count = command.lines.len().saturating_sub(FOLDED_LINES);
    let is_waiting = command.status == TerminalStatus::Waiting;
    let is_finished = is_finished_status(command.status);
    let is_empty = command.lines.is_empty();
    let is_empty_finished = is_finished && is_empty;
    let first_lines = first_lines_of(&command.lines);
    let later_lines = later_lines_of(&command.lines);
    let has_later_lines = !later_lines.is_empty();
    let shows_later_lines = has_later_lines && !is_folded;
    // The folded lines stay drawn while their box leaves.
    let mut kept_later_lines = use_hook(|| CopyValue::new(Vec::<&'static str>::new()));
    if has_later_lines {
        kept_later_lines.set(later_lines);
    }
    let drawn_later_lines = kept_later_lines.cloned();
    let toggle_label = fold_toggle_label_of(is_expanded(), hidden_count);
    let later_presence = use_presence(shows_later_lines, motion);
    let approval_presence = use_presence(is_waiting, motion);
    let status_key = status_key_of(&command);
    let copy_text = copy_text_of(&command);
    let copy_label = format!("Copy {} and its output", command.command);
    let rerun_label = format!("Run {} again", command.command);
    let expanded_text = is_expanded().to_string();
    let toggle_fold = move |_: MouseEvent| {
        let next = !is_expanded();
        is_expanded.set(next);
    };
    let rerun = move |_: MouseEvent| {
        is_expanded.set(false);
        on_rerun.call(id);
    };
    rsx! {
        div { class: "flex flex-col px-3 py-2.5",
            div { class: "flex min-h-6 items-center gap-2",
                span {
                    "aria-hidden": "true",
                    class: "text-muted-foreground select-none",
                    "$"
                }
                code { class: "min-w-0 flex-1 truncate", "{command.command}" }
                Swap { swap_key: status_key, {command_status_of(&command)} }
                CopyButton { text: copy_text, label: copy_label }
                if is_finished {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        "aria-label": rerun_label,
                        onclick: rerun,
                        class: "text-muted-foreground size-6",
                        RotateCcwIcon { class: "size-3.5" }
                    }
                }
            }
            div { class: "flex flex-col",
                OutputLines { lines: first_lines }
                if later_presence.is_mounted() {
                    div {
                        class: "flex flex-col overflow-hidden",
                        style: later_presence.style(),
                        "data-ndekoui-presence": later_presence.mark(),
                        onmounted: move |event| later_presence.on_mounted(event),
                        OutputLines { lines: drawn_later_lines }
                    }
                }
                if is_empty_finished {
                    span { class: "text-muted-foreground font-sans", "No output" }
                }
                if foldable {
                    button {
                        r#type: "button",
                        "aria-expanded": expanded_text,
                        onclick: toggle_fold,
                        class: "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 mt-1 w-fit cursor-pointer rounded-md font-sans text-xs outline-none focus-visible:ring-[3px]",
                        Swap { swap_key: toggle_label.clone(), "{toggle_label}" }
                    }
                }
                if approval_presence.is_mounted() {
                    div {
                        class: "-m-1 overflow-hidden p-1",
                        style: approval_presence.style(),
                        "data-ndekoui-presence": approval_presence.mark(),
                        onmounted: move |event| approval_presence.on_mounted(event),
                        ApprovalBar {
                            command: command.clone(),
                            is_approve_pressed,
                            on_approve,
                            on_skip,
                        }
                    }
                }
            }
        }
    }
}

/// An agent's terminal: each command with its streamed output, a fold for
/// long output, an approval bar for a command that waits on a person, and
/// a way back to the latest output once a person scrolled up.
#[component]
fn AgentTerminal(
    commands: Vec<TerminalCommand>,
    agent_name: &'static str,
    series: SeriesSlot,
    cwd: &'static str,
    on_approve: EventHandler<&'static str>,
    on_skip: EventHandler<&'static str>,
    on_rerun: EventHandler<&'static str>,
    /// Shows Run held down on the command that waits, for a demonstration
    /// that presses it.
    is_approve_pressed: bool,
) -> Element {
    let follow_options = FollowBottomOptions {
        tracks_pinned: true,
    };
    let follow = use_follow_bottom(follow_options);
    let has_commands = !commands.is_empty();
    let chip_color = series_color_of(series);
    let label = format!("{agent_name} terminal");
    rsx! {
        section {
            "aria-label": label,
            class: "bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex items-center gap-2 px-1",
                Chip { color: chip_color, "{agent_name}" }
                span { class: "text-muted-foreground min-w-0 truncate font-mono text-xs",
                    "{cwd}"
                }
            }
            div { class: "relative",
                div {
                    role: "log",
                    "aria-label": "Commands and their output",
                    tabindex: "0",
                    onmounted: move |event| follow.on_mounted(event),
                    onscroll: move |event| follow.update_pinned(event),
                    class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] focus-visible:ring-ring/25 max-h-80 overflow-y-auto rounded-lg font-mono text-xs leading-5 outline-none focus-visible:ring-[3px]",
                    div {
                        class: "flex flex-col py-1",
                        onresize: move |_| follow.follow(),
                        for command in commands {
                            CommandBlock {
                                key: "{command.id}",
                                command: command.clone(),
                                is_approve_pressed,
                                on_approve,
                                on_skip,
                                on_rerun,
                            }
                        }
                        if !has_commands {
                            p { class: "text-muted-foreground px-3 py-2.5 font-sans",
                                "Commands show here as the agent runs them"
                            }
                        }
                    }
                }
                if !follow.is_pinned() {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_: MouseEvent| follow.jump_to_bottom(),
                        class: "absolute end-2 bottom-2",
                        ChevronDownIcon {}
                        "Latest output"
                    }
                }
            }
        }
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
pub fn Run04() -> Element {
    let timeouts = use_timeouts();
    let session = use_session(session_config());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let announcement = announcement_of(&state.commands);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let is_settled = is_settled_of(&state.commands);
    let is_over = session.is_finished() && is_settled;
    let can_replay = is_over && !is_autoplaying;
    let is_approve_pressed = session.pressed() == Some("run");
    let scripted_id = state.scripted_id;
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
            timeouts.schedule(move || session.act(print), print_delay);
        }
        let print_time = BATCH_MS * ends.len() as u64;
        let exit_delay = print_time + SETTLE_MS;
        let exit = ShellAction::Exit {
            id,
            by: Source::Hand,
        };
        timeouts.schedule(move || session.act(exit), exit_delay);
    };
    // The script prints the command it asked about. Any other approved
    // command is printed from here.
    let approve = move |id: &'static str| {
        let is_scripted = scripted_id == Some(id);
        session.act(ShellAction::Approve(id));
        if !is_scripted {
            stream(id);
        }
    };
    let rerun_command = move |id: &'static str| {
        session.act(ShellAction::Rerun(id));
        if !needs_approval(id) {
            stream(id);
        }
    };
    let replay = move |()| {
        timeouts.clear_all();
        session.restart();
    };
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[26.5rem] w-full max-w-[40rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                AgentTerminal {
                    commands: state.commands.clone(),
                    agent_name: CODER_NAME,
                    series: CODER_SERIES,
                    cwd: "~/work/brightmoor-review",
                    on_approve: approve,
                    on_skip: move |id: &'static str| session.act(ShellAction::Skip(id)),
                    on_rerun: rerun_command,
                    is_approve_pressed,
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton { is_shown: can_replay, on_replay: replay }
            }
            LiveRegion { message: spoken }
        }
    }
}
