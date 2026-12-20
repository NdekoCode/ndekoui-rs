use leptos::ev;
use leptos::html::{Div, Input};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::file_drop::take_picked_files;
use ndekoui_leptos::icons::{
    ArrowUpIcon, BookOpenIcon, CircleCheckIcon, CircleXIcon, FileTextIcon, GlobeIcon, HandIcon,
    LoaderIcon, MicIcon, PaperclipIcon, RotateCcwIcon, SlidersIcon, TerminalIcon, XIcon,
};
use ndekoui_leptos::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::position::Side;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::clock::ClockSince;
use super::parts::use_autosize::{is_send_key, textarea_of, use_autosize};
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
    DropdownMenuGroupLabel,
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
const LANDING_KEYFRAMES: &str = r#"[{"transform":"scale(1.04)","easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"transform":"scale(1)"}]"#;

const LANDING_OPTIONS: &str = r#"{"duration":320}"#;

/// The failed line is nudged: `x: [0, 4, 0]` over 0.28 seconds.
const NUDGE_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)","easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"transform":"translateX(4px)","easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"transform":"translateX(0px)"}]"#;

const NUDGE_OPTIONS: &str = r#"{"duration":280}"#;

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

/// The line being drawn: the current one, or the last one while it leaves.
fn kept_line_of(current: Option<TrayLine>, last: Option<&TrayLine>) -> TrayLine {
    if let Some(line) = current {
        return line;
    }
    if let Some(line) = last {
        return line.clone();
    }
    TrayLine::Waiting
}

fn since_of(line: &TrayLine) -> f64 {
    let TrayLine::Listening { since } = line else {
        return 0.0;
    };
    *since
}

fn span_of(line: &TrayLine) -> Timespan {
    let TrayLine::Working { span, .. } = line else {
        return Timespan::default();
    };
    *span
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
fn is_on_screen_of(gate: Option<ClockGateContext>) -> Signal<bool> {
    let Some(ClockGateContext(is_open)) = gate else {
        return Signal::stored(true);
    };
    is_open
}

/// One play of `keyframes` on the element, as motion's `animate` of
/// `useAnimate` does it, through the browser's own animations.
fn play_keyframes(element: &HtmlElement, keyframes: &str, options: &str) {
    let Ok(frames) = JSON::parse(keyframes) else {
        return;
    };
    let Ok(timing) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(found) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(animate) = found.dyn_into::<Function>() else {
        return;
    };
    let _ = animate.call2(element, &frames, &timing);
}

/// The answered line lands, the failed one is nudged.
fn play_kind_change(element: &HtmlElement, kind: TrayLineKind) {
    if kind == TrayLineKind::Answered {
        play_keyframes(element, LANDING_KEYFRAMES, LANDING_OPTIONS);
    }
    if kind == TrayLineKind::Failed {
        play_keyframes(element, NUDGE_KEYFRAMES, NUDGE_OPTIONS);
    }
}

#[component]
fn StopGlyph(#[prop(optional)] class: &'static str) -> impl IntoView {
    let classes = cn(&["size-2.5 rounded-[2px] bg-current", class]);
    view! { <span aria-hidden="true" class=classes></span> }
}

#[component]
fn LineGlyph(kind: TrayLineKind, #[prop(into)] listening_intensity: Signal<f64>) -> impl IntoView {
    let gate = use_context::<ClockGateContext>();
    let is_on_screen = is_on_screen_of(gate);
    match kind {
        TrayLineKind::Listening => view! {
            <LevelBars
                is_active=is_on_screen
                intensity=listening_intensity
                count=4
                seed=2.0
                class="h-3.5 gap-[2px]"
                bar_class="w-[2px]"
            />
        }
        .into_any(),
        TrayLineKind::Working => {
            view! { <LoaderIcon class="text-muted-foreground size-3.5 animate-spin" /> }.into_any()
        }
        TrayLineKind::Waiting => {
            view! { <HandIcon class="text-warning-foreground size-3.5" /> }.into_any()
        }
        TrayLineKind::Answered => {
            view! { <CircleCheckIcon class="text-success-foreground size-3.5" /> }.into_any()
        }
        TrayLineKind::Stopped => {
            view! { <StopGlyph class="text-muted-foreground size-2" /> }.into_any()
        }
        TrayLineKind::Failed => {
            view! { <CircleXIcon class="text-destructive-ink size-3.5" /> }.into_any()
        }
    }
}

/// The clock of a line that counts: listening, or an answer under way.
#[component]
fn LineTime(line: Signal<TrayLine>) -> impl IntoView {
    let kind = Memo::new(move |_| line.with(kind_of));
    let since = Signal::derive(move || line.with(since_of));
    let span = Signal::derive(move || line.with(span_of));
    move || match kind.get() {
        TrayLineKind::Listening => {
            view! { <ClockSince started_at=since is_running=true class=CLOCK_BOX /> }.into_any()
        }
        TrayLineKind::Working => {
            view! { <LiveDuration item=span is_running=true class=CLOCK_BOX /> }.into_any()
        }
        _ => ().into_any(),
    }
}

/// The tray's line: its glyph, its words and its clock. An answer that
/// lands grows a little, a failure is nudged and offers Retry.
#[component]
fn StatusLine(
    line: Signal<TrayLine>,
    listening_intensity: Signal<f64>,
    on_retry: Callback<()>,
    is_retry_pressed: Signal<bool>,
) -> impl IntoView {
    let row = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let kind = Memo::new(move |_| line.with(kind_of));
    let last_kind = StoredValue::new(kind.get_untracked());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = kind.get();
        let last = last_kind.get_value();
        last_kind.set_value(current);
        if last == current {
            return;
        }
        if should_reduce_motion.get_untracked() {
            return;
        }
        let Some(shown) = row.get_untracked() else {
            return;
        };
        let element: &HtmlElement = &shown;
        play_kind_change(element, current);
    });
    let kind_key = Signal::derive(move || kind_key_of(kind.get()).to_string());
    let glyph = move || {
        view! { <LineGlyph kind=kind.get() listening_intensity=listening_intensity /> }
    };
    let text = Signal::derive(move || line.with(line_text_of));
    let text_classes = move || {
        let tone = text_tone_of(kind.get());
        cn(&[
            "min-w-0 flex-1 truncate transition-colors duration-200",
            tone,
        ])
    };
    let can_retry = move || kind.get() == TrayLineKind::Failed;
    let retry_classes = Signal::derive(move || {
        let pressed = pressed_quiet_of(is_retry_pressed.get());
        cn(&["h-6 px-2", pressed])
    });
    let retry = move |_: ev::MouseEvent| on_retry.run(());
    view! {
        <div node_ref=row class=STATUS_ROW>
            <Swap swap_key=kind_key class="size-3.5 shrink-0 justify-center">
                {glyph}
            </Swap>
            <span class=text_classes>
                <WordRoll text=text />
            </span>
            <LineTime line=line />
            <Show when=can_retry>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=retry
                    class=retry_classes
                >
                    <RotateCcwIcon class="size-3.5" />
                    "Retry"
                </Button>
            </Show>
        </div>
    }
    .into_any()
}

/// The card sits in a tray whose line comes out from under it while an
/// answer runs, after it lands, and while the microphone listens. A
/// demonstration's line is shown but not read aloud.
#[component]
pub fn StatusTray(
    run: Signal<RunSnapshot>,
    #[prop(into)] listening_since: Signal<Option<f64>>,
    listening_intensity: Signal<f64>,
    on_retry: Callback<()>,
    is_retry_pressed: Signal<bool>,
    is_demonstrated: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let line = Memo::new(move |_| {
        let since = listening_since.get();
        run.with(|run| tray_line_of(run, since))
    });
    let has_line = Signal::derive(move || line.with(Option::is_some));
    let shown = Memo::new(move |last: Option<&TrayLine>| {
        let current = line.get();
        kept_line_of(current, last)
    });
    let shown_line = Signal::from(shown);
    let presence = use_presence(has_line, Signal::stored(LINE_PRESENCE));
    let role = move || line_role_of(is_demonstrated.get());
    // The line is pinned to the bottom of a box that grows, so it comes out
    // from under the card. It stays outside the resizing box because its
    // clock ticks.
    view! {
        <div class=TRAY>
            <div class="relative z-10">{children()}</div>
            <div class="relative overflow-hidden">
                <AnimatedSize>
                    <Show when=move || has_line.get()>
                        <div aria-hidden="true" class="h-9"></div>
                    </Show>
                </AnimatedSize>
                <Show when=move || presence.is_mounted()>
                    <div
                        role=role
                        class="absolute inset-x-0 bottom-0"
                        style=move || presence.style()
                        node_ref=presence.node()
                    >
                        <StatusLine
                            line=shown_line
                            listening_intensity=listening_intensity
                            on_retry=on_retry
                            is_retry_pressed=is_retry_pressed
                        />
                    </div>
                </Show>
            </div>
        </div>
    }
    .into_any()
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

fn key_glyph_of(mode: TrayKeyMode) -> AnyView {
    if mode == TrayKeyMode::Mic {
        return view! { <MicIcon /> }.into_any();
    }
    if mode == TrayKeyMode::Send {
        return view! { <ArrowUpIcon /> }.into_any();
    }
    view! { <StopGlyph /> }.into_any()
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
    mode: Signal<TrayKeyMode>,
    on_press: Callback<TrayKeyMode>,
    is_pressed: Signal<bool>,
) -> impl IntoView {
    let label = move || key_label_of(mode.get());
    let glyph_key = Signal::derive(move || glyph_key_of(mode.get()).to_string());
    let glyph = move || key_glyph_of(mode.get());
    let classes = Signal::derive(move || pressed_solid_of(is_pressed.get()).to_string());
    let press = move |_: ev::MouseEvent| on_press.run(mode.get_untracked());
    view! {
        <Button size=ButtonSize::Icon attr:aria-label=label on_click=press class=classes>
            <Swap swap_key=glyph_key>{glyph}</Swap>
        </Button>
    }
    .into_any()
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

fn tool_icon_of(id: ToolId) -> AnyView {
    match id {
        ToolId::Docs => view! { <BookOpenIcon /> }.into_any(),
        ToolId::Web => view! { <GlobeIcon /> }.into_any(),
        ToolId::Code => view! { <TerminalIcon /> }.into_any(),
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

/// `caretToEnd`: puts the caret after the last character once the page
/// shows the new text.
fn caret_to_end(card: NodeRef<Div>) {
    request_animation_frame(move || {
        let Some(card) = card.get_untracked() else {
            return;
        };
        let host: &Element = &card;
        let Some(field) = textarea_of(host) else {
            return;
        };
        let text = field.value();
        let length = text.encode_utf16().count();
        let end = length as u32;
        let _ = field.focus();
        let _ = field.set_selection_range(end, end);
    });
}

/// One attached file, fading and growing in and out of its place.
#[component]
fn FileChip(file: TrayFile, presence: PresenceRow, on_remove: Callback<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || chip_motion_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let remove_label = format!("Remove {}", file.name);
    let id = file.id;
    let remove = move |_: ev::MouseEvent| on_remove.run(id.clone());
    view! {
        <li class=CHIP style=move || presence.style() node_ref=presence.node()>
            <FileTextIcon class="text-muted-foreground size-3.5 shrink-0" />
            <span class="max-w-36 truncate">{file.name}</span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=remove_label
                on_click=remove
                class="text-muted-foreground size-5"
            >
                <XIcon class="size-3" />
            </Button>
        </li>
    }
    .into_any()
}

/// The files the answer reads. A chip that goes leaves the flow at once,
/// and the others slide to their new places.
#[component]
fn FileChips(files: RwSignal<Vec<TrayFile>>, on_remove: Callback<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let drawn = RwSignal::new(files.get_untracked());
    // The chips are measured before the page shows the new order, then
    // slide there.
    Effect::new(move |_| {
        let next = files.get();
        let is_same = drawn.with_untracked(|current| *current == next);
        if is_same {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        let glide = spring_of(reduce);
        slide.slide_on_change(glide, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(
        drawn,
        |file: &TrayFile| file.id.clone(),
        PresenceMode::PopLayout,
    );
    let list_classes = move || {
        let has_files = files.with(|items| !items.is_empty());
        cn(&["flex flex-wrap gap-1.5", files_space_of(has_files)])
    };
    view! {
        <ul aria-label="Attached files" class=list_classes node_ref=slide.node()>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <FileChip file=row.item presence=row.presence on_remove=on_remove />
            </For>
        </ul>
    }
    .into_any()
}

/// The tools the answer may use, toggled from a menu above the trigger,
/// whose badge counts the ones that are on.
#[component]
fn ToolsMenu(tools: RwSignal<Vec<ToolId>>, disabled: Signal<bool>) -> impl IntoView {
    let count = Signal::derive(move || tools.with(Vec::len));
    let number = Signal::derive(move || count.get() as f64);
    let has_tools = move || count.get() > 0;
    let aria_label = move || tools_label_of(count.get());
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let trigger_class = cn(&[&trigger_look, "relative"]);
    let tool_items = move || {
        TOOLS
            .into_iter()
            .map(|tool| {
                let is_on =
                    Signal::derive(move || tools.with(|current| current.contains(&tool.id)));
                let toggle = Callback::new(move |checked: bool| {
                    let current = tools.get_untracked();
                    let next = with_tool(&current, tool.id, checked);
                    tools.set(next);
                });
                view! {
                    <DropdownMenuCheckboxItem checked=is_on on_checked_change=toggle>
                        {tool_icon_of(tool.id)}
                        {tool.label}
                    </DropdownMenuCheckboxItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu disabled=disabled>
            <Tooltip>
                <TooltipMenuTrigger attr:aria-label=aria_label class=trigger_class>
                    <SlidersIcon />
                    <Show when=has_tools>
                        <span aria-hidden="true" class=TOOL_COUNT>
                            <MotionNumber value=number />
                        </span>
                    </Show>
                </TooltipMenuTrigger>
                <TooltipContent>"Tools"</TooltipContent>
            </Tooltip>
            <DropdownMenuContent side=Side::Top class="min-w-52">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Tools for this answer"</DropdownMenuGroupLabel>
                    {tool_items}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any()
}

/// The prompt's state and what changes it.
#[derive(Clone, Copy)]
struct Tray {
    draft: RwSignal<String>,
    files: RwSignal<Vec<TrayFile>>,
    tools: RwSignal<Vec<ToolId>>,
    outcome: RwSignal<Outcome>,
    listening_since: RwSignal<Option<f64>>,
    words_left: RwSignal<usize>,
    round: RwSignal<usize>,
    store: StoredValue<RunStore>,
    run: Signal<RunSnapshot>,
    timeouts: Timeouts,
    card: NodeRef<Div>,
    file_input: NodeRef<Input>,
    draft_before_listening: StoredValue<String>,
    last_prompt: StoredValue<Option<SentPrompt>>,
    file_counter: StoredValue<u64>,
    /// Whether the demonstration plays, once the autoplay is set up.
    demonstrated: StoredValue<Signal<bool>>,
}

impl Tray {
    fn new() -> Self {
        let store = create_run_store(answered_run());
        let run = use_run_snapshot(store.clone());
        Self {
            draft: RwSignal::new(String::new()),
            files: RwSignal::new(seed_files()),
            tools: RwSignal::new(vec![ToolId::Docs]),
            outcome: RwSignal::new(Outcome::Answers),
            listening_since: RwSignal::new(None),
            words_left: RwSignal::new(0),
            round: RwSignal::new(0),
            store: StoredValue::new(store),
            run,
            timeouts: use_timeouts(),
            card: NodeRef::new(),
            file_input: NodeRef::new(),
            draft_before_listening: StoredValue::new(String::new()),
            last_prompt: StoredValue::new(None),
            file_counter: StoredValue::new(0),
            demonstrated: StoredValue::new(Signal::stored(false)),
        }
    }

    fn dispatch(self, event: RunEvent) {
        self.store.with_value(|store| store.dispatch(event));
    }

    fn snapshot(self) -> RunSnapshot {
        self.store.with_value(RunStore::snapshot)
    }

    fn is_demonstrated(self) -> bool {
        let demonstrated = self.demonstrated.get_value();
        demonstrated.get_untracked()
    }

    fn is_listening(self) -> bool {
        self.listening_since.with_untracked(Option::is_some)
    }

    fn is_answering(self) -> bool {
        let run = self.snapshot();
        is_working(&run)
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
        if self.is_demonstrated() {
            return;
        }
        let fold_at = timeline.ends_at + ANSWERED_HOLD_MS;
        self.timeouts.schedule(move || self.fold(), fold_at);
    }

    fn end_listening(self) {
        self.timeouts.clear_all();
        self.listening_since.set(None);
        self.words_left.set(0);
    }

    fn start_listening(self) {
        self.timeouts.clear_all();
        let draft = self.draft;
        let words_left = self.words_left;
        self.draft_before_listening.set_value(draft.get_untracked());
        self.listening_since.set(Some(now_ms()));
        let words = words_of(DICTATION);
        words_left.set(words.len());
        for (index, word) in words.into_iter().enumerate() {
            let word_delay = index as u64 * WORD_GAP_MS;
            let delay = FIRST_WORD_MS + word_delay;
            let land = move || {
                let current = draft.get_untracked();
                let next = append_word(&current, &word);
                draft.set(next);
                words_left.update(|left| *left = left.saturating_sub(1));
            };
            self.timeouts.schedule(land, delay);
        }
    }

    fn stop_listening(self) {
        self.end_listening();
        caret_to_end(self.card);
    }

    fn cancel_listening(self) {
        self.end_listening();
        let before = self.draft_before_listening.get_value();
        self.draft.set(before);
        caret_to_end(self.card);
    }

    fn send(self) {
        let draft = self.draft.get_untracked();
        if !has_text_of(&draft) {
            return;
        }
        if self.is_answering() {
            return;
        }
        if self.is_listening() {
            self.end_listening();
        }
        let file_count = self.files.with_untracked(Vec::len);
        let tools = self.tools.get_untracked();
        let steps = plan_of(file_count, &tools);
        let should_fail = self.outcome.get_untracked() == Outcome::Fails;
        let sent = SentPrompt {
            text: draft,
            steps: steps.clone(),
        };
        self.last_prompt.set_value(Some(sent));
        self.draft.set(String::new());
        self.start_answer(steps, should_fail);
    }

    fn stop(self) {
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
        let sent = self.last_prompt.get_value();
        let text = sent_text_of(sent);
        self.draft.set(text);
        caret_to_end(self.card);
        self.timeouts.schedule(move || self.fold(), STOPPED_HOLD_MS);
    }

    fn retry(self) {
        let Some(sent) = self.last_prompt.get_value() else {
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

    fn handle_field_keys(self, event: &ev::KeyboardEvent) {
        if !is_send_key(event) {
            return;
        }
        event.prevent_default();
        self.send();
    }

    /// Escape cancels the dictation, stops the answer or folds a failure.
    /// Keys of a menu's popup never reach the piece, so every key here is
    /// its own.
    fn handle_escape(self, event: &ev::KeyboardEvent) {
        if event.key() != "Escape" {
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
        let Some(input) = self.file_input.get_untracked() else {
            return;
        };
        input.click();
    }

    fn add_files(self, event: &ev::Event) {
        let picked = take_picked_files(event);
        let mut added = Vec::new();
        for file in picked {
            self.file_counter.update_value(|counter| *counter += 1);
            let number = self.file_counter.get_value();
            let id = format!("file-{number}");
            added.push(TrayFile {
                id,
                name: file.name(),
            });
        }
        self.files.update(|current| current.extend(added));
    }

    fn remove_file(self, id: &str) {
        self.files
            .update(|current| current.retain(|file| file.id != id));
    }

    fn reset_demo(self) {
        self.timeouts.clear_all();
        self.dispatch(RunEvent::Reset(answered_run()));
        self.draft.set(String::new());
        self.outcome.set(Outcome::Answers);
        self.round.update(|round| *round += 1);
    }
}

/// The round's steps: the prompt is typed and sent; one round in three
/// fails first, then the answer is retried.
fn demo_steps(tray: Tray, press: Callback<PressKey>) -> Vec<AutoplayStep> {
    let round = tray.round.get();
    let file_count = tray.files.with(Vec::len);
    let tools = tray.tools.get();
    let prompt_index = round % DEMO_PROMPTS.len();
    let demo_prompt = DEMO_PROMPTS[prompt_index];
    let demo_plan = plan_of(file_count, &tools);
    let answer_ms = timeline_of(&demo_plan, false).ends_at;
    let failure_ms = timeline_of(&demo_plan, true).ends_at;
    let answer_hold = (answer_ms + 400) as f64;
    let failure_hold = (failure_ms + 1100) as f64;
    let is_failing_round = round % FAILING_ROUND == FAILING_ROUND - 1;
    let lead = PRESS_LEAD_MS as f64;
    let draft = tray.draft;
    let write = Callback::new(move |typed: String| draft.set(typed));
    let typing_options = TypingOptions {
        start_after: 800.0,
        character_ms: 34.0,
    };
    let typing = typing_steps(demo_prompt, write, typing_options);
    let passing = vec![
        AutoplayStep::new(560.0, move || press.run(PressKey::Key)),
        AutoplayStep::new(lead, move || tray.press_key(TrayKeyMode::Send)),
        AutoplayStep::new(answer_hold, hold),
    ];
    let failing = vec![
        AutoplayStep::new(450.0, move || tray.outcome.set(Outcome::Fails)),
        AutoplayStep::new(600.0, move || press.run(PressKey::Key)),
        AutoplayStep::new(lead, move || tray.press_key(TrayKeyMode::Send)),
        AutoplayStep::new(failure_hold, move || tray.outcome.set(Outcome::Answers)),
        AutoplayStep::new(700.0, move || press.run(PressKey::Retry)),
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
pub fn Prompt01() -> impl IntoView {
    let tray = Tray::new();
    let (pressed, press) = use_press::<PressKey>();
    let steps = Signal::derive(move || demo_steps(tray, press));
    let options = AutoplayOptions::new()
        .loop_after(2200.0)
        .on_reset(move || tray.reset_demo());
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    tray.demonstrated.set_value(autoplay.is_autoplaying);
    let is_autoplaying = autoplay.is_autoplaying;
    let run = tray.run;
    let draft = tray.draft;
    let listening_since = tray.listening_since;
    let draft_text = Signal::derive(move || draft.get());
    use_autosize(tray.card, draft_text, MAX_FIELD_HEIGHT);
    let is_listening = Signal::derive(move || listening_since.with(Option::is_some));
    let is_answering = Signal::derive(move || run.with(is_working));
    let key_mode = Signal::derive(move || {
        let has_text = draft.with(|text| has_text_of(text));
        tray_key_mode_of(is_listening.get(), is_answering.get(), has_text)
    });
    let listening_intensity = Signal::derive(move || {
        let is_speaking = tray.words_left.get() > 0;
        level_intensity_of(is_speaking)
    });
    let is_key_pressed = Signal::derive(move || pressed.get() == Some(PressKey::Key));
    let is_retry_pressed = Signal::derive(move || pressed.get() == Some(PressKey::Retry));
    let message = Signal::derive(move || {
        let since = listening_since.get();
        let line = run.with(|run| tray_line_of(run, since));
        let announcement = announcement_of(line.as_ref());
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let retry = Callback::new(move |_: ()| tray.retry());
    let press_key = Callback::new(move |mode: TrayKeyMode| tray.press_key(mode));
    let remove_file = Callback::new(move |id: String| tray.remove_file(&id));
    let attach_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let open_picker = move |_: ev::MouseEvent| tray.open_picker();
    let outcome_value = Signal::derive(move || outcome_key_of(tray.outcome.get()).to_string());
    let change_outcome = Callback::new(move |value: String| {
        if let Some(next) = outcome_of_key(&value) {
            tray.outcome.set(next);
        }
    });
    view! {
        <div
            node_ref=autoplay.node_ref
            on:keydown=move |event: ev::KeyboardEvent| tray.handle_escape(&event)
            class="flex w-full max-w-[26rem] flex-col gap-3"
        >
            <ClockGate is_active=autoplay.is_in_view>
                <StatusTray
                    run=run
                    listening_since=listening_since
                    listening_intensity=listening_intensity
                    on_retry=retry
                    is_retry_pressed=is_retry_pressed
                    is_demonstrated=is_autoplaying
                >
                    <div node_ref=tray.card class=CARD>
                        <FileChips files=tray.files on_remove=remove_file />
                        <Textarea
                            value=draft_text
                            on_value_change=move |text: String| draft.set(text)
                            on:keydown=move |event: ev::KeyboardEvent| tray.handle_field_keys(&event)
                            attr:rows="1"
                            attr:readonly=move || is_listening.get()
                            attr:aria-label="Prompt"
                            attr:placeholder="Ask about this project"
                            class=FIELD
                        />
                        <div class="flex items-center gap-1.5 px-0.5 pb-0.5">
                            <input
                                node_ref=tray.file_input
                                type="file"
                                multiple=true
                                tabindex="-1"
                                aria-hidden="true"
                                class="hidden"
                                on:change=move |event: ev::Event| tray.add_files(&event)
                            />
                            <Tooltip>
                                <TooltipTrigger
                                    class=attach_class
                                    button_disabled=is_answering
                                    on_click=open_picker
                                    attr:aria-label="Attach files"
                                >
                                    <PaperclipIcon />
                                </TooltipTrigger>
                                <TooltipContent>"Attach files"</TooltipContent>
                            </Tooltip>
                            <ToolsMenu tools=tray.tools disabled=is_answering />
                            <span class="flex-1"></span>
                            <TrayKey mode=key_mode on_press=press_key is_pressed=is_key_pressed />
                        </div>
                    </div>
                </StatusTray>
                <div class="flex items-center justify-between gap-3 px-1">
                    <p class="text-muted-foreground text-xs">"Next answer"</p>
                    <Segments
                        value=outcome_value
                        segments=outcome_segments()
                        on_value_change=change_outcome
                        label="Next answer"
                        class="w-36"
                    />
                </div>
            </ClockGate>
            <LiveRegion message=message />
        </div>
    }
}
