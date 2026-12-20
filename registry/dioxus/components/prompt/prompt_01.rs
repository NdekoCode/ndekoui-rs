use dioxus::prelude::*;
use ndekoui_dioxus::file_drop::{FileDrop, use_window_file_drop};
use ndekoui_dioxus::icons::{
    ArrowUpIcon, BookOpenIcon, CircleCheckIcon, CircleXIcon, FileTextIcon, GlobeIcon, HandIcon,
    LoaderIcon, MicIcon, PaperclipIcon, RotateCcwIcon, SlidersIcon, TerminalIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use super::parts::clock::ClockSince;
use super::parts::use_autosize::{Autosize, is_send_key, use_autosize};
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::{ClockGateContext, use_run_snapshot};
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::agent_run::{
    PlanStep, PlanStepPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus, RunStore, StepStatus,
    Timespan, create_run_store, elapsed_of, format_duration,
};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::words::{append_word, count_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuGroupLabel, Side,
};
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipMenuTrigger, TooltipTrigger};

/// What the line under the card says.
#[derive(Clone, Debug, PartialEq)]
enum TrayLine {
    Listening { since: f64 },
    Working { title: String, span: Timespan },
    Waiting,
    Answered { span: Timespan },
    Stopped { span: Timespan },
    Failed { detail: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TrayLineKind {
    Listening,
    Working,
    Waiting,
    Answered,
    Stopped,
    Failed,
}

fn kind_of(line: &TrayLine) -> TrayLineKind {
    match line {
        TrayLine::Listening { .. } => TrayLineKind::Listening,
        TrayLine::Working { .. } => TrayLineKind::Working,
        TrayLine::Waiting => TrayLineKind::Waiting,
        TrayLine::Answered { .. } => TrayLineKind::Answered,
        TrayLine::Stopped { .. } => TrayLineKind::Stopped,
        TrayLine::Failed { .. } => TrayLineKind::Failed,
    }
}

fn kind_key_of(kind: TrayLineKind) -> &'static str {
    match kind {
        TrayLineKind::Listening => "listening",
        TrayLineKind::Working => "working",
        TrayLineKind::Waiting => "waiting",
        TrayLineKind::Answered => "answered",
        TrayLineKind::Stopped => "stopped",
        TrayLineKind::Failed => "failed",
    }
}

/// The line fades in and out: motion's default easing for a transition
/// given only its duration.
const LINE_FADE_IN: Transition = Transition::tween(0.2, EASE_IN_OUT);

const LINE_FADE_OUT: Transition = Transition::tween(0.14, EASE_IN_OUT);

const LINE_PRESENCE: PresenceMotion = PresenceMotion {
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
    transition: LINE_FADE_IN,
    delay: 0.0,
    exit_transition: LINE_FADE_OUT,
    exit_delay: 0.0,
};

/// The answered line lands: `scale: [1.04, 1]` over 0.32 seconds.
const LANDING: &str = r#"
const selector = await dioxus.recv();
const row = document.querySelector(selector);
if (!row || !row.animate) {
  return;
}
const easing = "cubic-bezier(0.23, 1, 0.32, 1)";
row.animate([{ transform: "scale(1.04)", easing }, { transform: "scale(1)" }], { duration: 320 });
"#;

/// The failed line is nudged: `x: [0, 4, 0]` over 0.28 seconds.
const NUDGE: &str = r#"
const selector = await dioxus.recv();
const row = document.querySelector(selector);
if (!row || !row.animate) {
  return;
}
const easing = "cubic-bezier(0.23, 1, 0.32, 1)";
const keyframes = [0, 4, 0].map((x) => ({ transform: `translateX(${x}px)`, easing }));
row.animate(keyframes, { duration: 280 });
"#;

/// `caretToEnd`: puts the caret after the last character once the page
/// shows the new text.
const CARET_TO_END: &str = r#"
const field = document.querySelector('__FIELD__');
if (!field) {
  return;
}
requestAnimationFrame(() => {
  const end = field.value.length;
  field.focus();
  field.setSelectionRange(end, end);
});
"#;

const FIELD_SLOT: &str = "__FIELD__";

/// Wide enough for 1m 04s, so a tick never moves the words beside the clock.
const CLOCK_BOX: &str = "text-muted-foreground w-12 shrink-0 text-end";

const TRAY: &str = "bg-foreground/[0.04] dark:bg-foreground/[0.05] rounded-2xl p-1";

const STATUS_ROW: &str = "flex h-9 origin-left items-center gap-2.5 ps-3 pe-1.5 text-xs";

const CARD: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 has-[textarea:focus]:ring-ring/25 flex flex-col gap-1 rounded-[calc(var(--radius-2xl)-0.25rem)] p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-shadow duration-150 has-[textarea:focus]:ring-[3px]";

const FIELD: &str = "max-h-none min-h-10 border-0 bg-transparent px-2 py-1.5 shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent";

const CHIP: &str =
    "bg-foreground/[0.05] flex h-6 max-w-full items-center gap-1 rounded-md ps-1.5 pe-0.5 text-xs";

const TOOL_COUNT: &str = "chip-3d absolute -end-1 -top-1 flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] font-medium [--chip:var(--primary)]";

fn running_step_of(run: &RunSnapshot) -> Option<&PlanStep> {
    run.plan
        .iter()
        .find(|step| step.status == StepStatus::Running)
}

fn failed_step_of(run: &RunSnapshot) -> Option<&PlanStep> {
    run.plan
        .iter()
        .find(|step| step.status == StepStatus::Failed)
}

fn is_working(run: &RunSnapshot) -> bool {
    let is_running = run.status == RunStatus::Running;
    let is_waiting = run.status == RunStatus::Waiting;
    is_running || is_waiting
}

fn finished_duration_of(span: Timespan) -> String {
    let start = span.started_at.unwrap_or(0.0);
    let end = span.ended_at.unwrap_or(start);
    let elapsed = elapsed_of(span, end);
    format_duration(elapsed)
}

fn working_title_of(run: &RunSnapshot) -> String {
    let Some(step) = running_step_of(run) else {
        return "Starting".to_string();
    };
    step.title.clone()
}

fn failure_detail_of(run: &RunSnapshot) -> String {
    let fallback = "The answer failed".to_string();
    let Some(step) = failed_step_of(run) else {
        return fallback;
    };
    let Some(detail) = &step.detail else {
        return fallback;
    };
    detail.clone()
}

/// Listening takes the tray before the answer does.
fn tray_line_of(run: &RunSnapshot, listening_since: Option<f64>) -> Option<TrayLine> {
    if let Some(since) = listening_since {
        return Some(TrayLine::Listening { since });
    }
    let span = run.timespan();
    match run.status {
        RunStatus::Running => {
            let title = working_title_of(run);
            Some(TrayLine::Working { title, span })
        }
        RunStatus::Waiting => Some(TrayLine::Waiting),
        RunStatus::Done => Some(TrayLine::Answered { span }),
        RunStatus::Cancelled => Some(TrayLine::Stopped { span }),
        RunStatus::Failed => {
            let detail = failure_detail_of(run);
            Some(TrayLine::Failed { detail })
        }
        RunStatus::Idle => None,
    }
}

fn line_text_of(line: &TrayLine) -> String {
    match line {
        TrayLine::Listening { .. } => "Listening".to_string(),
        TrayLine::Working { title, .. } => title.clone(),
        TrayLine::Waiting => "Waiting on you".to_string(),
        TrayLine::Answered { span } => {
            let duration = finished_duration_of(*span);
            format!("Answered in {duration}")
        }
        TrayLine::Stopped { span } => {
            let duration = finished_duration_of(*span);
            format!("Stopped after {duration}")
        }
        TrayLine::Failed { detail } => detail.clone(),
    }
}

fn text_tone_of(kind: TrayLineKind) -> &'static str {
    if kind == TrayLineKind::Failed {
        return "text-destructive-ink";
    }
    "text-foreground/80"
}

fn line_role_of(is_demonstrated: bool) -> Option<&'static str> {
    if is_demonstrated {
        return None;
    }
    Some("status")
}

/// The gate's state, or open without a gate.
fn is_on_screen_of(gate: Option<ClockGateContext>) -> bool {
    let Some(ClockGateContext(is_open)) = gate else {
        return true;
    };
    is_open()
}

/// The animation a new kind of line plays: the answered line lands, the
/// failed one is nudged.
fn kind_change_script_of(kind: TrayLineKind) -> Option<&'static str> {
    if kind == TrayLineKind::Answered {
        return Some(LANDING);
    }
    if kind == TrayLineKind::Failed {
        return Some(NUDGE);
    }
    None
}

#[component]
fn StopGlyph(#[props(default)] class: &'static str) -> Element {
    let classes = cn(&["size-2.5 rounded-[2px] bg-current", class]);
    rsx! {
        span { aria_hidden: "true", class: classes }
    }
}

#[component]
fn LineGlyph(kind: TrayLineKind, listening_intensity: f64) -> Element {
    let gate = try_use_context::<ClockGateContext>();
    let is_on_screen = is_on_screen_of(gate);
    match kind {
        TrayLineKind::Listening => rsx! {
            LevelBars {
                is_active: is_on_screen,
                intensity: listening_intensity,
                count: 4,
                seed: 2.0,
                class: "h-3.5 gap-[2px]",
                bar_class: "w-[2px]",
            }
        },
        TrayLineKind::Working => rsx! {
            LoaderIcon { class: "text-muted-foreground size-3.5 animate-spin" }
        },
        TrayLineKind::Waiting => rsx! {
            HandIcon { class: "text-warning-foreground size-3.5" }
        },
        TrayLineKind::Answered => rsx! {
            CircleCheckIcon { class: "text-success-foreground size-3.5" }
        },
        TrayLineKind::Stopped => rsx! {
            StopGlyph { class: "text-muted-foreground size-2" }
        },
        TrayLineKind::Failed => rsx! {
            CircleXIcon { class: "text-destructive-ink size-3.5" }
        },
    }
}

/// The clock of a line that counts: listening, or an answer under way.
#[component]
fn LineTime(line: TrayLine) -> Element {
    match line {
        TrayLine::Listening { since } => rsx! {
            ClockSince { started_at: since, is_running: true, class: CLOCK_BOX }
        },
        TrayLine::Working { span, .. } => rsx! {
            LiveDuration { item: span, is_running: true, class: CLOCK_BOX }
        },
        _ => rsx! {},
    }
}

/// The tray's line: its glyph, its words and its clock. An answer that
/// lands grows a little, a failure is nudged and offers Retry.
#[component]
fn StatusLine(
    line: TrayLine,
    listening_intensity: f64,
    on_retry: EventHandler<()>,
    is_retry_pressed: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let kind = kind_of(&line);
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let shown_mark = is_mounted().then(|| mark.clone());
    let mut last_kind = use_hook(|| CopyValue::new(kind));
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|kind| {
        let last = *last_kind.peek();
        last_kind.set(kind);
        if last == kind {
            return;
        }
        if *should_reduce_motion.peek() {
            return;
        }
        let Some(source) = kind_change_script_of(kind) else {
            return;
        };
        let selector = format!("[data-ndekoui-landing=\"{mark}\"]");
        let script = document::eval(source);
        let _ = script.send(selector);
    }));
    let kind_key = kind_key_of(kind);
    let text = line_text_of(&line);
    let tone = text_tone_of(kind);
    let text_classes = cn(&[
        "min-w-0 flex-1 truncate transition-colors duration-200",
        tone,
    ]);
    let can_retry = kind == TrayLineKind::Failed;
    let pressed = pressed_quiet_of(is_retry_pressed);
    let retry_classes = cn(&["h-6 px-2", pressed]);
    rsx! {
        div {
            class: STATUS_ROW,
            "data-ndekoui-landing": shown_mark,
            onmounted: move |_| is_mounted.set(true),
            Swap { swap_key: kind_key, class: "size-3.5 shrink-0 justify-center",
                LineGlyph { kind, listening_intensity }
            }
            span { class: text_classes,
                WordRoll { text }
            }
            LineTime { line }
            if can_retry {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_retry.call(()),
                    class: retry_classes,
                    RotateCcwIcon { class: "size-3.5" }
                    "Retry"
                }
            }
        }
    }
}

/// The card sits in a tray whose line comes out from under it while an
/// answer runs, after it lands, and while the microphone listens. A
/// demonstration's line is shown but not read aloud.
#[component]
pub fn StatusTray(
    run: RunSnapshot,
    listening_since: Option<f64>,
    listening_intensity: f64,
    on_retry: EventHandler<()>,
    is_retry_pressed: bool,
    is_demonstrated: bool,
    children: Element,
) -> Element {
    let line = tray_line_of(&run, listening_since);
    let has_line = line.is_some();
    // The last line stays drawn while it leaves.
    let mut kept_line = use_hook(|| CopyValue::new(TrayLine::Waiting));
    if let Some(current) = line {
        kept_line.set(current);
    }
    let shown_line = kept_line.peek().clone();
    let presence = use_presence(has_line, LINE_PRESENCE);
    let role = line_role_of(is_demonstrated);
    // The line is pinned to the bottom of a box that grows, so it comes out
    // from under the card. It stays outside the resizing box because its
    // clock ticks.
    rsx! {
        div { class: TRAY,
            div { class: "relative z-10", {children} }
            div { class: "relative overflow-hidden",
                AnimatedSize {
                    if has_line {
                        div { aria_hidden: "true", class: "h-9" }
                    }
                }
                if presence.is_mounted() {
                    div {
                        role,
                        class: "absolute inset-x-0 bottom-0",
                        style: presence.style(),
                        "data-ndekoui-presence": presence.mark(),
                        onmounted: move |event| presence.on_mounted(event),
                        StatusLine {
                            line: shown_line,
                            listening_intensity,
                            on_retry,
                            is_retry_pressed,
                        }
                    }
                }
            }
        }
    }
}

/// What the tray's key does now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayKeyMode {
    Mic,
    Send,
    Stop,
    StopListening,
}

fn key_label_of(mode: TrayKeyMode) -> &'static str {
    match mode {
        TrayKeyMode::Mic => "Dictate a prompt",
        TrayKeyMode::Send => "Send the prompt",
        TrayKeyMode::Stop => "Stop the answer",
        TrayKeyMode::StopListening => "Stop listening",
    }
}

fn glyph_key_of(mode: TrayKeyMode) -> &'static str {
    match mode {
        TrayKeyMode::Mic => "mic",
        TrayKeyMode::Send => "send",
        TrayKeyMode::Stop => "stop",
        TrayKeyMode::StopListening => "stop",
    }
}

fn key_glyph_of(mode: TrayKeyMode) -> Element {
    if mode == TrayKeyMode::Mic {
        return rsx! {
            MicIcon {}
        };
    }
    if mode == TrayKeyMode::Send {
        return rsx! {
            ArrowUpIcon {}
        };
    }
    rsx! {
        StopGlyph {}
    }
}

fn tray_key_mode_of(is_listening: bool, is_answering: bool, has_text: bool) -> TrayKeyMode {
    if is_listening {
        return TrayKeyMode::StopListening;
    }
    if is_answering {
        return TrayKeyMode::Stop;
    }
    if has_text {
        return TrayKeyMode::Send;
    }
    TrayKeyMode::Mic
}

/// One key for the tray: it dictates, sends, stops the answer or stops
/// listening, and its glyph swaps with what it does.
#[component]
pub fn TrayKey(
    mode: TrayKeyMode,
    on_press: EventHandler<TrayKeyMode>,
    is_pressed: bool,
) -> Element {
    let label = key_label_of(mode);
    let glyph_key = glyph_key_of(mode);
    let classes = pressed_solid_of(is_pressed);
    rsx! {
        Button {
            size: ButtonSize::Icon,
            aria_label: label,
            onclick: move |_| on_press.call(mode),
            class: classes,
            Swap { swap_key: glyph_key, {key_glyph_of(mode)} }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToolId {
    Docs,
    Web,
    Code,
}

#[derive(Clone, Copy)]
struct Tool {
    id: ToolId,
    /// The id of its step in the plan.
    key: &'static str,
    label: &'static str,
    step: &'static str,
    step_ms: u64,
    failure: &'static str,
}

const TOOLS: [Tool; 3] = [
    Tool {
        id: ToolId::Docs,
        key: "docs",
        label: "Search the docs",
        step: "Searching the docs",
        step_ms: 1500,
        failure: "The docs search timed out",
    },
    Tool {
        id: ToolId::Web,
        key: "web",
        label: "Search the web",
        step: "Searching the web",
        step_ms: 1300,
        failure: "The web search was refused",
    },
    Tool {
        id: ToolId::Code,
        key: "code",
        label: "Run code",
        step: "Running the code",
        step_ms: 1200,
        failure: "The code ran past its time limit",
    },
];

fn tool_icon_of(id: ToolId) -> Element {
    match id {
        ToolId::Docs => rsx! {
            BookOpenIcon {}
        },
        ToolId::Web => rsx! {
            GlobeIcon {}
        },
        ToolId::Code => rsx! {
            TerminalIcon {}
        },
    }
}

const READ_MS: u64 = 1100;

const WRITE_MS: u64 = 1700;

const WRITE_FAILURE: &str = "The model stopped responding";

const ANSWERED_HOLD_MS: u64 = 1800;

const STOPPED_HOLD_MS: u64 = 1800;

const FIRST_WORD_MS: u64 = 450;

const WORD_GAP_MS: u64 = 260;

const QUIET_INTENSITY: f64 = 0.12;

const MAX_FIELD_HEIGHT: f64 = 168.0;

const DICTATION: &str = "Summarize the open pull requests and flag any that touch billing";

const DEMO_PROMPTS: [&str; 3] = [
    DICTATION,
    "Which Brightmoor invoices are still unpaid?",
    "Draft a reply to the pricing question from Ostrava",
];

/// One answer in three fails, so the tray shows its error and Retry.
const FAILING_ROUND: usize = 3;

fn idle_run() -> RunSnapshot {
    RunSnapshot {
        id: "answer".to_string(),
        title: "Answer".to_string(),
        ..RunSnapshot::default()
    }
}

/// The piece opens on an answer that just landed, so the tray shows before
/// anything plays.
fn answered_run() -> RunSnapshot {
    RunSnapshot {
        status: RunStatus::Done,
        started_at: Some(0.0),
        ended_at: Some(4300.0),
        ..idle_run()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressKey {
    Key,
    Retry,
}

#[derive(Clone, Debug, PartialEq)]
struct TrayFile {
    id: String,
    name: String,
}

fn tray_file(id: &str, name: &str) -> TrayFile {
    TrayFile {
        id: id.to_string(),
        name: name.to_string(),
    }
}

fn seed_files() -> Vec<TrayFile> {
    vec![
        tray_file("seed-invoices", "q3-invoices.csv"),
        tray_file("seed-pricing", "brightmoor-pricing.pdf"),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Answers,
    Fails,
}

fn outcome_key_of(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Answers => "answers",
        Outcome::Fails => "fails",
    }
}

fn outcome_of_key(key: &str) -> Option<Outcome> {
    if key == "answers" {
        return Some(Outcome::Answers);
    }
    if key == "fails" {
        return Some(Outcome::Fails);
    }
    None
}

fn outcome_segments() -> Vec<Segment> {
    vec![
        Segment::new("answers", "Answers"),
        Segment::new("fails", "Fails"),
    ]
}

struct TimedEvent {
    at: u64,
    event: RunEvent,
}

struct Timeline {
    events: Vec<TimedEvent>,
    ends_at: u64,
}

#[derive(Clone)]
struct SentPrompt {
    text: String,
    steps: Vec<PlanStep>,
}

fn sent_text_of(sent: Option<SentPrompt>) -> String {
    let Some(sent) = sent else {
        return String::new();
    };
    sent.text
}

fn read_title_of(file_count: usize) -> String {
    if file_count == 0 {
        return "Reading the question".to_string();
    }
    let files = count_of(file_count, "file", None);
    format!("Reading {files}")
}

fn tool_of(id: &str) -> Option<Tool> {
    TOOLS.into_iter().find(|tool| tool.key == id)
}

fn is_tool_step(step: &PlanStep) -> bool {
    tool_of(&step.id).is_some()
}

fn step_ms_of(step: &PlanStep) -> u64 {
    if step.id == "read" {
        return READ_MS;
    }
    if step.id == "write" {
        return WRITE_MS;
    }
    let Some(tool) = tool_of(&step.id) else {
        return WRITE_MS;
    };
    tool.step_ms
}

fn failure_of(step: &PlanStep) -> &'static str {
    let Some(tool) = tool_of(&step.id) else {
        return WRITE_FAILURE;
    };
    tool.failure
}

fn plan_step(id: &str, title: String) -> PlanStep {
    PlanStep {
        id: id.to_string(),
        title,
        ..PlanStep::default()
    }
}

/// The answer only does what it was given: a step for the files, one per
/// tool that is on, then the writing.
fn plan_of(file_count: usize, tools: &[ToolId]) -> Vec<PlanStep> {
    let read_title = read_title_of(file_count);
    let mut steps = vec![plan_step("read", read_title)];
    for tool in TOOLS {
        let is_on = tools.contains(&tool.id);
        if is_on {
            steps.push(plan_step(tool.key, tool.step.to_string()));
        }
    }
    steps.push(plan_step("write", "Writing the answer".to_string()));
    steps
}

/// A failing answer breaks on its last tool, or on the writing when no tool
/// is on.
fn failing_step_id_of(steps: &[PlanStep]) -> String {
    let mut tool_steps = steps.iter().filter(|step| is_tool_step(step));
    let last_tool = tool_steps.next_back();
    let Some(last_tool) = last_tool else {
        return "write".to_string();
    };
    last_tool.id.clone()
}

fn step_event(id: &str, patch: PlanStepPatch) -> RunEvent {
    RunEvent::StepUpdated {
        id: id.to_string(),
        patch,
    }
}

fn status_patch(status: StepStatus) -> PlanStepPatch {
    PlanStepPatch {
        status: Some(status),
        ..PlanStepPatch::default()
    }
}

fn failed_patch(detail: &str) -> PlanStepPatch {
    PlanStepPatch {
        status: Some(StepStatus::Failed),
        detail: Some(detail.to_string()),
        ..PlanStepPatch::default()
    }
}

fn timeline_of(steps: &[PlanStep], should_fail: bool) -> Timeline {
    let mut events = Vec::new();
    let failing_id = failing_step_id_of(steps);
    let mut at = 0;
    for step in steps {
        let running = step_event(&step.id, status_patch(StepStatus::Running));
        events.push(TimedEvent { at, event: running });
        at += step_ms_of(step);
        let is_failing_step = step.id == failing_id;
        let is_failing = should_fail && is_failing_step;
        if is_failing {
            let failed = step_event(&step.id, failed_patch(failure_of(step)));
            events.push(TimedEvent { at, event: failed });
            let finished = RunEvent::RunFinished(RunOutcome::Failed);
            events.push(TimedEvent {
                at,
                event: finished,
            });
            return Timeline {
                events,
                ends_at: at,
            };
        }
        let done = step_event(&step.id, status_patch(StepStatus::Done));
        events.push(TimedEvent { at, event: done });
    }
    let finished = RunEvent::RunFinished(RunOutcome::Done);
    events.push(TimedEvent {
        at,
        event: finished,
    });
    Timeline {
        events,
        ends_at: at,
    }
}

fn announcement_of(line: Option<&TrayLine>) -> String {
    let Some(line) = line else {
        return String::new();
    };
    let text = line_text_of(line);
    if kind_of(line) == TrayLineKind::Stopped {
        return format!("{text}. Your prompt is back in the field");
    }
    text
}

fn tools_label_of(count: usize) -> String {
    let tools = count_of(count, "tool", None);
    format!("Tools, {tools} on")
}

fn files_space_of(has_files: bool) -> &'static str {
    if has_files {
        return "px-1 pt-1";
    }
    ""
}

/// The ids of the chips, one per line, so the list slides when they change.
fn order_of(files: &[TrayFile]) -> String {
    let ids: Vec<&str> = files.iter().map(|file| file.id.as_str()).collect();
    ids.join("\n")
}

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const CHIP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

/// The chips fade and grow in and out, on the spring that slides them.
fn chip_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let spring = spring_of(should_reduce_motion);
    PresenceMotion {
        initial: CHIP_HIDDEN,
        animate: CHIP_SHOWN,
        exit: CHIP_HIDDEN,
        transition: spring,
        delay: 0.0,
        exit_transition: spring,
        exit_delay: 0.0,
    }
}

fn has_text_of(draft: &str) -> bool {
    let trimmed = draft.trim();
    !trimmed.is_empty()
}

fn level_intensity_of(is_speaking: bool) -> f64 {
    if is_speaking {
        return 1.0;
    }
    QUIET_INTENSITY
}

fn with_tool(tools: &[ToolId], id: ToolId, is_on: bool) -> Vec<ToolId> {
    let kept = tools.iter().filter(|tool| **tool != id);
    let mut others: Vec<ToolId> = kept.copied().collect();
    if is_on {
        others.push(id);
    }
    others
}

fn toggle_tool(mut tools: Signal<Vec<ToolId>>, id: ToolId, is_on: bool) {
    let current = tools.peek().clone();
    let next = with_tool(&current, id, is_on);
    tools.set(next);
}

/// One attached file, fading and growing in and out of its place.
#[component]
fn FileChip(file: TrayFile, presence: PresenceRow, on_remove: EventHandler<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = chip_motion_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let remove_label = format!("Remove {}", file.name);
    let id = file.id.clone();
    rsx! {
        li {
            class: CHIP,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            FileTextIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            span { class: "max-w-36 truncate", "{file.name}" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: remove_label,
                onclick: move |_| on_remove.call(id.clone()),
                class: "text-muted-foreground size-5",
                XIcon { class: "size-3" }
            }
        }
    }
}

/// The files the answer reads. A chip that goes leaves the flow at once,
/// and the others slide to their new places.
#[component]
fn FileChips(files: Vec<TrayFile>, on_remove: EventHandler<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let slide = use_layout_slide();
    let glide = spring_of(reduce);
    let order = order_of(&files);
    // Measures the chips before the list below changes the page.
    slide.follow(&order, &glide, reduce);
    let list = use_presence_list(
        &files,
        |file: &TrayFile| file.id.clone(),
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    let has_files = !files.is_empty();
    let list_classes = cn(&["flex flex-wrap gap-1.5", files_space_of(has_files)]);
    rsx! {
        ul {
            aria_label: "Attached files",
            class: list_classes,
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in rows {
                FileChip {
                    key: "{row.key}",
                    file: row.item,
                    presence: row.presence,
                    on_remove,
                }
            }
        }
    }
}

/// The tools the answer may use, toggled from a menu above the trigger,
/// whose badge counts the ones that are on.
#[component]
fn ToolsMenu(tools: Signal<Vec<ToolId>>, disabled: bool) -> Element {
    let current = tools();
    let count = current.len();
    let has_tools = count > 0;
    let number = count as f64;
    let aria_label = tools_label_of(count);
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let trigger_class = cn(&[&trigger_look, "relative"]);
    rsx! {
        DropdownMenu { disabled,
            Tooltip {
                TooltipMenuTrigger { class: trigger_class, aria_label,
                    SlidersIcon {}
                    if has_tools {
                        span { aria_hidden: "true", class: TOOL_COUNT,
                            MotionNumber { value: number }
                        }
                    }
                }
                TooltipContent { "Tools" }
            }
            DropdownMenuContent { side: Side::Top, class: "min-w-52",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Tools for this answer" }
                    for tool in TOOLS {
                        DropdownMenuCheckboxItem {
                            key: "{tool.key}",
                            checked: current.contains(&tool.id),
                            on_checked_change: move |checked: bool| toggle_tool(tools, tool.id, checked),
                            {tool_icon_of(tool.id)}
                            "{tool.label}"
                        }
                    }
                }
            }
        }
    }
}

/// The prompt's state and what changes it.
#[derive(Clone, Copy)]
struct Tray {
    draft: Signal<String>,
    files: Signal<Vec<TrayFile>>,
    tools: Signal<Vec<ToolId>>,
    outcome: Signal<Outcome>,
    listening_since: Signal<Option<f64>>,
    words_left: Signal<usize>,
    round: Signal<usize>,
    store: CopyValue<RunStore>,
    timeouts: Timeouts,
    draft_before_listening: CopyValue<String>,
    last_prompt: CopyValue<Option<SentPrompt>>,
    file_counter: CopyValue<u64>,
    /// Whether the demonstration plays, as the last render saw it.
    is_demonstrated: CopyValue<bool>,
    autosize: Autosize,
    picker: FileDrop,
}

fn new_store() -> CopyValue<RunStore> {
    let store = create_run_store(answered_run());
    CopyValue::new(store)
}

fn use_tray() -> Tray {
    let draft = use_signal(String::new);
    let current_draft = draft();
    let autosize = use_autosize(&current_draft, MAX_FIELD_HEIGHT);
    Tray {
        draft,
        files: use_signal(seed_files),
        tools: use_signal(|| vec![ToolId::Docs]),
        outcome: use_signal(|| Outcome::Answers),
        listening_since: use_signal(|| None),
        words_left: use_signal(|| 0),
        round: use_signal(|| 0),
        store: use_hook(new_store),
        timeouts: use_timeouts(),
        draft_before_listening: use_hook(|| CopyValue::new(String::new())),
        last_prompt: use_hook(|| CopyValue::new(None)),
        file_counter: use_hook(|| CopyValue::new(0)),
        is_demonstrated: use_hook(|| CopyValue::new(false)),
        autosize,
        picker: use_window_file_drop(true),
    }
}

impl Tray {
    fn run_store(self) -> RunStore {
        self.store.peek().clone()
    }

    fn dispatch(self, event: RunEvent) {
        let store = self.run_store();
        store.dispatch(event);
    }

    fn snapshot(self) -> RunSnapshot {
        let store = self.run_store();
        store.snapshot()
    }

    fn is_listening(self) -> bool {
        self.listening_since.peek().is_some()
    }

    fn is_answering(self) -> bool {
        let run = self.snapshot();
        is_working(&run)
    }

    /// `caretToEnd`: puts the caret after the last character once the
    /// page shows the new text.
    fn caret_to_end(self) {
        let selector = self.autosize.selector();
        let script = CARET_TO_END.replace(FIELD_SLOT, &selector);
        let _ = document::eval(&script);
    }

    fn fold(self) {
        self.dispatch(RunEvent::Reset(idle_run()));
    }

    fn start_answer(self, steps: Vec<PlanStep>, should_fail: bool) {
        self.timeouts.clear_all();
        self.dispatch(RunEvent::Reset(idle_run()));
        let timeline = timeline_of(&steps, should_fail);
        self.dispatch(RunEvent::PlanSet(steps));
        self.dispatch(RunEvent::RunStarted { title: None });
        for timed in timeline.events {
            let event = timed.event;
            self.timeouts
                .schedule(move || self.dispatch(event), timed.at);
        }
        if should_fail {
            return;
        }
        // A demonstration folds the tray itself when its next round starts,
        // so the answered line holds through the loop.
        let is_demonstrated = *self.is_demonstrated.peek();
        if is_demonstrated {
            return;
        }
        let fold_at = timeline.ends_at + ANSWERED_HOLD_MS;
        self.timeouts.schedule(move || self.fold(), fold_at);
    }

    fn end_listening(mut self) {
        self.timeouts.clear_all();
        self.listening_since.set(None);
        self.words_left.set(0);
    }

    fn start_listening(mut self) {
        self.timeouts.clear_all();
        let mut draft = self.draft;
        let mut words_left = self.words_left;
        let before = draft.peek().clone();
        self.draft_before_listening.set(before);
        self.listening_since.set(Some(now_ms()));
        let words = words_of(DICTATION);
        words_left.set(words.len());
        for (index, word) in words.into_iter().enumerate() {
            let word_delay = index as u64 * WORD_GAP_MS;
            let delay = FIRST_WORD_MS + word_delay;
            let land = move || {
                let current = draft.peek().clone();
                let next = append_word(&current, &word);
                draft.set(next);
                let left = *words_left.peek();
                words_left.set(left.saturating_sub(1));
            };
            self.timeouts.schedule(land, delay);
        }
    }

    fn stop_listening(self) {
        self.end_listening();
        self.caret_to_end();
    }

    fn cancel_listening(mut self) {
        self.end_listening();
        let before = self.draft_before_listening.peek().clone();
        self.draft.set(before);
        self.caret_to_end();
    }

    fn send(mut self) {
        let draft = self.draft.peek().clone();
        if !has_text_of(&draft) {
            return;
        }
        if self.is_answering() {
            return;
        }
        if self.is_listening() {
            self.end_listening();
        }
        let file_count = self.files.peek().len();
        let tools = self.tools.peek().clone();
        let steps = plan_of(file_count, &tools);
        let should_fail = *self.outcome.peek() == Outcome::Fails;
        let sent = SentPrompt {
            text: draft,
            steps: steps.clone(),
        };
        self.last_prompt.set(Some(sent));
        self.draft.set(String::new());
        self.start_answer(steps, should_fail);
    }

    fn stop(mut self) {
        if !self.is_answering() {
            return;
        }
        self.timeouts.clear_all();
        let run = self.snapshot();
        if let Some(step) = running_step_of(&run) {
            let skipped = step_event(&step.id, status_patch(StepStatus::Skipped));
            self.dispatch(skipped);
        }
        self.dispatch(RunEvent::RunFinished(RunOutcome::Cancelled));
        let sent = self.last_prompt.peek().clone();
        let text = sent_text_of(sent);
        self.draft.set(text);
        self.caret_to_end();
        self.timeouts.schedule(move || self.fold(), STOPPED_HOLD_MS);
    }

    fn retry(self) {
        let sent = self.last_prompt.peek().clone();
        let Some(sent) = sent else {
            return;
        };
        self.start_answer(sent.steps, false);
    }

    fn press_key(self, mode: TrayKeyMode) {
        if mode == TrayKeyMode::Mic {
            self.start_listening();
            return;
        }
        if mode == TrayKeyMode::StopListening {
            self.stop_listening();
            return;
        }
        if mode == TrayKeyMode::Stop {
            self.stop();
            return;
        }
        self.send();
    }

    fn handle_field_keys(self, event: &KeyboardEvent) {
        if !is_send_key(event) {
            return;
        }
        event.prevent_default();
        self.send();
    }

    /// Escape cancels the dictation, stops the answer or folds a failure.
    /// Keys of a menu's popup never reach the piece, so every key here is
    /// its own.
    fn handle_escape(self, event: &KeyboardEvent) {
        if event.key() != Key::Escape {
            return;
        }
        if self.is_listening() {
            event.prevent_default();
            self.cancel_listening();
            return;
        }
        if self.is_answering() {
            event.prevent_default();
            self.stop();
            return;
        }
        let is_failed = self.snapshot().status == RunStatus::Failed;
        if is_failed {
            event.prevent_default();
            self.fold();
        }
    }

    fn open_picker(self) {
        self.picker.open_picker();
    }

    fn add_files(mut self, event: &FormEvent) {
        let picked = event.files();
        self.picker.clear_input();
        let mut added = Vec::new();
        for file in picked.iter() {
            let number = *self.file_counter.peek() + 1;
            self.file_counter.set(number);
            let id = format!("file-{number}");
            added.push(TrayFile {
                id,
                name: file.name(),
            });
        }
        self.files.with_mut(|current| current.extend(added));
    }

    fn remove_file(mut self, id: &str) {
        self.files
            .with_mut(|current| current.retain(|file| file.id != id));
    }

    fn change_outcome(mut self, value: &str) {
        if let Some(next) = outcome_of_key(value) {
            self.outcome.set(next);
        }
    }

    fn reset_demo(mut self) {
        self.timeouts.clear_all();
        self.dispatch(RunEvent::Reset(answered_run()));
        self.draft.set(String::new());
        self.outcome.set(Outcome::Answers);
        let round = *self.round.peek();
        self.round.set(round + 1);
    }
}

/// The round's steps: the prompt is typed and sent; one round in three
/// fails first, then the answer is retried.
fn demo_steps(tray: Tray, press: Callback<PressKey>) -> Vec<AutoplayStep> {
    let round = (tray.round)();
    let file_count = tray.files.read().len();
    let tools = (tray.tools)();
    let prompt_index = round % DEMO_PROMPTS.len();
    let demo_prompt = DEMO_PROMPTS[prompt_index];
    let demo_plan = plan_of(file_count, &tools);
    let answer_ms = timeline_of(&demo_plan, false).ends_at;
    let failure_ms = timeline_of(&demo_plan, true).ends_at;
    let answer_hold = (answer_ms + 400) as f64;
    let failure_hold = (failure_ms + 1100) as f64;
    let is_failing_round = round % FAILING_ROUND == FAILING_ROUND - 1;
    let lead = PRESS_LEAD_MS as f64;
    let mut draft = tray.draft;
    let mut outcome = tray.outcome;
    let typing_options = TypingOptions {
        start_after: 800.0,
        character_ms: 34.0,
    };
    let typing = typing_steps(
        demo_prompt,
        move |typed: String| draft.set(typed),
        typing_options,
    );
    let passing = vec![
        AutoplayStep::new(560.0, move || press.call(PressKey::Key)),
        AutoplayStep::new(lead, move || tray.press_key(TrayKeyMode::Send)),
        AutoplayStep::new(answer_hold, hold),
    ];
    let failing = vec![
        AutoplayStep::new(450.0, move || outcome.set(Outcome::Fails)),
        AutoplayStep::new(600.0, move || press.call(PressKey::Key)),
        AutoplayStep::new(lead, move || tray.press_key(TrayKeyMode::Send)),
        AutoplayStep::new(failure_hold, move || outcome.set(Outcome::Answers)),
        AutoplayStep::new(700.0, move || press.call(PressKey::Retry)),
        AutoplayStep::new(lead, move || tray.retry()),
        AutoplayStep::new(answer_hold, hold),
    ];
    let mut ending = passing;
    if is_failing_round {
        ending = failing;
    }
    let mut steps = vec![AutoplayStep::new(1600.0, move || tray.fold())];
    steps.extend(typing);
    steps.extend(ending);
    steps
}

/// A prompt in a tray: files and tools ride along, the key dictates,
/// sends or stops, and the tray's line comes out from under the card to
/// say what the answer does, with a live clock. A failed answer offers
/// Retry; Escape cancels the dictation or stops the answer.
#[component]
pub fn Prompt01() -> Element {
    let tray = use_tray();
    let (pressed, press) = use_press::<PressKey>();
    let autoplay = use_autoplay(
        demo_steps(tray, press),
        AutoplayOptions::new()
            .loop_after(2200.0)
            .on_reset(move || tray.reset_demo()),
    );
    let kept = use_kept_height();
    let is_autoplaying = autoplay.is_autoplaying();
    let mut is_demonstrated = tray.is_demonstrated;
    is_demonstrated.set(is_autoplaying);
    let run = use_run_snapshot(tray.run_store());
    let draft = (tray.draft)();
    let listening_since = (tray.listening_since)();
    let is_listening = listening_since.is_some();
    let is_answering = is_working(&run);
    let has_text = has_text_of(&draft);
    let key_mode = tray_key_mode_of(is_listening, is_answering, has_text);
    let is_speaking = (tray.words_left)() > 0;
    let listening_intensity = level_intensity_of(is_speaking);
    let line = tray_line_of(&run, listening_since);
    let announcement = announcement_of(line.as_ref());
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    let pressed_key = pressed();
    let is_key_pressed = pressed_key == Some(PressKey::Key);
    let is_retry_pressed = pressed_key == Some(PressKey::Retry);
    let files = (tray.files)();
    let outcome_value = outcome_key_of((tray.outcome)());
    let attach_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let autosize = tray.autosize;
    let picker = tray.picker;
    let mut draft_signal = tray.draft;
    rsx! {
        div {
            class: "flex w-full max-w-[26rem] flex-col gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            onkeydown: move |event: KeyboardEvent| tray.handle_escape(&event),
            ClockGate { is_active: autoplay.is_in_view(),
                StatusTray {
                    run,
                    listening_since,
                    listening_intensity,
                    on_retry: move |_| tray.retry(),
                    is_retry_pressed,
                    is_demonstrated: is_autoplaying,
                    div { class: CARD,
                        FileChips {
                            files,
                            on_remove: move |id: String| tray.remove_file(&id),
                        }
                        Textarea {
                            value: draft,
                            on_value_change: move |text: String| draft_signal.set(text),
                            class: FIELD,
                            rows: "1",
                            readonly: is_listening,
                            aria_label: "Prompt",
                            placeholder: "Ask about this project",
                            "data-ndekoui-autosize": autosize.mark(),
                            onkeydown: move |event: KeyboardEvent| tray.handle_field_keys(&event),
                            onmounted: move |_| autosize.on_mounted(),
                        }
                        div { class: "flex items-center gap-1.5 px-0.5 pb-0.5",
                            input {
                                r#type: "file",
                                multiple: true,
                                tabindex: "-1",
                                aria_hidden: "true",
                                class: "hidden",
                                "data-ndekoui-file-input": picker.input_mark(),
                                onmounted: move |event| picker.on_mounted(event),
                                onchange: move |event: FormEvent| tray.add_files(&event),
                            }
                            Tooltip {
                                TooltipTrigger {
                                    class: attach_class,
                                    button_disabled: is_answering,
                                    onclick: move |_| tray.open_picker(),
                                    aria_label: "Attach files",
                                    PaperclipIcon {}
                                }
                                TooltipContent { "Attach files" }
                            }
                            ToolsMenu { tools: tray.tools, disabled: is_answering }
                            span { class: "flex-1" }
                            TrayKey {
                                mode: key_mode,
                                on_press: move |mode: TrayKeyMode| tray.press_key(mode),
                                is_pressed: is_key_pressed,
                            }
                        }
                    }
                }
                div { class: "flex items-center justify-between gap-3 px-1",
                    p { class: "text-muted-foreground text-xs", "Next answer" }
                    Segments {
                        value: outcome_value,
                        segments: outcome_segments(),
                        on_value_change: move |value: String| tray.change_outcome(&value),
                        label: "Next answer",
                        class: "w-36",
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
