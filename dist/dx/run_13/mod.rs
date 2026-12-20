use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, RefreshCwIcon, TerminalIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::use_timeouts::use_timeouts;
use crate::components::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::motion_presets::{EASE_OUT_STRONG, INSTANT, row_presence_of};
use crate::components::run_session::resting_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;
use crate::components::segments::{Segment, Segments};

use self::parts::pricing_page::PricingPage;

/// The width the page is previewed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreviewView {
    Desktop,
    Mobile,
}

impl PreviewView {
    const fn name(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Mobile => "mobile",
        }
    }

    const fn frame_size(self) -> &'static str {
        match self {
            Self::Desktop => "w-full rounded-lg",
            Self::Mobile => "w-[17.5rem] rounded-[1.25rem]",
        }
    }
}

fn view_named(name: &str) -> PreviewView {
    if name == "mobile" {
        return PreviewView::Mobile;
    }
    PreviewView::Desktop
}

/// What a line of the console reports: plain news, or a hot update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConsoleTone {
    Info,
    Hot,
}

impl ConsoleTone {
    const fn class(self) -> &'static str {
        match self {
            Self::Info => "text-muted-foreground",
            Self::Hot => "text-primary-ink",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ConsoleLine {
    id: usize,
    tone: ConsoleTone,
    text: String,
}

/// motion's default `easeOut`, which the line's exit takes.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const PROGRESS_START: Target = Target {
    css: &[("opacity", "1"), ("transform", "scaleX(0.04)")],
    ..Target::NONE
};

const PROGRESS_RUNNING: Target = Target {
    css: &[("opacity", "1"), ("transform", "scaleX(0.88)")],
    ..Target::NONE
};

const PROGRESS_DONE: Target = Target {
    css: &[("opacity", "0"), ("transform", "scaleX(1)")],
    ..Target::NONE
};

const PROGRESS_MOTION: PresenceMotion = PresenceMotion {
    initial: PROGRESS_START,
    animate: PROGRESS_RUNNING,
    exit: PROGRESS_DONE,
    transition: Transition::tween(0.9, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.25, EASE_OUT),
    exit_delay: 0.0,
};

const STILL_PROGRESS_MOTION: PresenceMotion = PresenceMotion {
    transition: INSTANT,
    ..PROGRESS_MOTION
};

const RELOAD_LINE: &str = "bg-primary absolute inset-x-0 top-0 z-10 h-0.5 origin-left";

const FRAME: &str = "hairline-ring ring-border bg-background @container h-full max-w-full overflow-hidden shadow-[0_1px_2px_rgb(0_0_0/0.06)] transition-[width,border-radius] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

const CONSOLE_TOGGLE: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-md px-1 text-xs transition-[color,scale] outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "ms-auto size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";

const ADDRESS: &str = "localhost:3000/pricing";

const RELOAD_MS: f64 = 900.0;

const MAX_LINES: usize = 4;

const EDIT_FILES: [&str; 2] = ["src/pricing/plan-card.tsx", "src/pricing/cta.tsx"];

const LOOP_AFTER_MS: f64 = 3000.0;

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("desktop", "Desktop"),
        Segment::new("mobile", "Mobile"),
    ]
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn spin_of(is_reloading: bool) -> &'static str {
    if is_reloading {
        return "animate-spin";
    }
    ""
}

fn frame_label_of(view: PreviewView) -> &'static str {
    if view == PreviewView::Mobile {
        return "Preview of the page at phone width";
    }
    "Preview of the page at desktop width"
}

fn progress_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL_PROGRESS_MOTION;
    }
    PROGRESS_MOTION
}

/// The thin line that runs across the frame while the page reloads.
#[component]
fn ReloadLine(is_reloading: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = progress_motion_of(should_reduce_motion());
    let presence = use_presence(is_reloading, motion);
    rsx! {
        if presence.is_mounted() {
            span {
                "aria-hidden": "true",
                class: RELOAD_LINE,
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
            }
        }
    }
}

/// The last lines of the console, each sliding in as it arrives.
#[component]
fn ConsoleLines(lines: Vec<ConsoleLine>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let list = use_presence_list(&lines, |line: &ConsoleLine| line.id, PresenceMode::Sync);
    rsx! {
        ul {
            "aria-label": "Preview console",
            class: "bg-foreground/[0.04] dark:bg-foreground/[0.06] flex flex-col rounded-lg px-3 py-1.5 font-mono text-xs leading-5",
            for row in list.rows() {
                ConsoleRow {
                    key: "{row.key}",
                    line: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// One line of the console, entering, at rest or leaving.
#[component]
fn ConsoleRow(line: ConsoleLine, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let text_class = cn(&["block truncate", line.tone.class()]);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: text_class, "[dev] {line.text}" }
        }
    }
}

/// The page a coding agent is building: Reload, its address and its width
/// above the frame, and the console below.
#[component]
fn SandboxPreview(
    view: PreviewView,
    on_view_change: EventHandler<PreviewView>,
    is_reloading: bool,
    on_reload: EventHandler<()>,
    is_console_open: bool,
    on_console_open_change: EventHandler<bool>,
    lines: Vec<ConsoleLine>,
    is_reload_pressed: bool,
    is_console_pressed: bool,
    children: Element,
) -> Element {
    let console_id = use_id();
    let line_count = lines.len();
    let reload_class = cn(&["text-muted-foreground", pressed_quiet_of(is_reload_pressed)]);
    let frame_class = cn(&[FRAME, view.frame_size()]);
    let toggle_class = cn(&[CONSOLE_TOGGLE, pressed_quiet_of(is_console_pressed)]);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_console_open)]);
    rsx! {
        section {
            "aria-label": "Sandbox preview",
            class: "bg-card hairline-ring ring-border @container flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex flex-wrap items-center gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    "aria-label": "Reload the preview",
                    onclick: move |_: MouseEvent| on_reload.call(()),
                    class: reload_class,
                    RefreshCwIcon { class: spin_of(is_reloading) }
                }
                div { class: "bg-foreground/[0.05] dark:bg-foreground/[0.07] flex h-7 min-w-0 flex-1 basis-40 items-center gap-2 rounded-md px-2.5",
                    span {
                        "aria-hidden": "true",
                        class: "bg-success size-1.5 shrink-0 rounded-full",
                    }
                    span { class: "min-w-0 truncate font-mono text-xs", "{ADDRESS}" }
                }
                Segments {
                    value: view.name(),
                    segments: segments(),
                    on_value_change: move |name: String| on_view_change.call(view_named(&name)),
                    label: "Preview width",
                }
            }
            div { class: "bg-foreground/[0.04] dark:bg-foreground/[0.06] relative flex h-[19rem] justify-center overflow-hidden rounded-lg p-3",
                ReloadLine { is_reloading }
                div {
                    role: "img",
                    "aria-label": frame_label_of(view),
                    class: frame_class,
                    {children}
                }
            }
            div { class: "flex flex-col",
                button {
                    r#type: "button",
                    "aria-expanded": "{is_console_open}",
                    "aria-controls": "{console_id}",
                    onclick: move |_| on_console_open_change.call(!is_console_open),
                    class: toggle_class,
                    TerminalIcon { class: "size-3.5" }
                    "Console"
                    Badge {
                        variant: BadgeVariant::Secondary,
                        class: "tabular-nums",
                        "{line_count}"
                    }
                    ChevronDownIcon { class: chevron_class }
                }
                Fold { open: is_console_open, id: console_id.clone(),
                    ConsoleLines { lines }
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct SandboxState {
    view: PreviewView,
    is_console_open: bool,
    is_reloading: bool,
    edit_count: usize,
    lines: Vec<ConsoleLine>,
    next_line_id: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SandboxAction {
    Edit,
    Reload,
    Reloaded,
    View(PreviewView),
    Console(bool),
    Hold,
}

fn info_line(id: usize, text: &str) -> ConsoleLine {
    ConsoleLine {
        id,
        tone: ConsoleTone::Info,
        text: text.to_string(),
    }
}

fn initial() -> SandboxState {
    SandboxState {
        view: PreviewView::Desktop,
        is_console_open: false,
        is_reloading: false,
        edit_count: 0,
        lines: vec![
            info_line(1, "ready on http://localhost:3000"),
            info_line(2, "compiled /pricing in 412 ms"),
        ],
        next_line_id: 3,
    }
}

fn with_line(state: &SandboxState, tone: ConsoleTone, text: String) -> SandboxState {
    let line = ConsoleLine {
        id: state.next_line_id,
        tone,
        text,
    };
    let mut lines = state.lines.clone();
    lines.push(line);
    let overflow = lines.len().saturating_sub(MAX_LINES);
    lines.drain(..overflow);
    SandboxState {
        lines,
        next_line_id: state.next_line_id + 1,
        ..state.clone()
    }
}

fn edited(state: &SandboxState) -> SandboxState {
    let file = EDIT_FILES.get(state.edit_count);
    let Some(file) = file else {
        return state.clone();
    };
    let text = format!("hot update: {file}");
    let next = with_line(state, ConsoleTone::Hot, text);
    SandboxState {
        edit_count: state.edit_count + 1,
        ..next
    }
}

fn reloaded(state: &SandboxState) -> SandboxState {
    if !state.is_reloading {
        return state.clone();
    }
    let text = "page reloaded in 380 ms".to_string();
    let next = with_line(state, ConsoleTone::Info, text);
    SandboxState {
        is_reloading: false,
        ..next
    }
}

fn reducer(state: &SandboxState, action: &SandboxAction) -> SandboxState {
    match action {
        SandboxAction::Edit => edited(state),
        SandboxAction::Reload => SandboxState {
            is_reloading: true,
            ..state.clone()
        },
        SandboxAction::Reloaded => reloaded(state),
        SandboxAction::View(view) => SandboxState {
            view: *view,
            ..state.clone()
        },
        SandboxAction::Console(is_open) => SandboxState {
            is_console_open: *is_open,
            ..state.clone()
        },
        SandboxAction::Hold => state.clone(),
    }
}

fn script() -> Vec<SessionStep<SandboxState, SandboxAction>> {
    vec![
        SessionStep::new(1800.0, SandboxAction::Edit),
        SessionStep::new(1700.0, SandboxAction::Reload)
            .by(StepBy::Demo)
            .press("reload"),
        SessionStep::new(RELOAD_MS, SandboxAction::Reloaded),
        SessionStep::new(1400.0, SandboxAction::View(PreviewView::Mobile)).by(StepBy::Demo),
        SessionStep::new(1500.0, SandboxAction::Console(true))
            .by(StepBy::Demo)
            .press("console"),
        SessionStep::new(1500.0, SandboxAction::Edit),
        SessionStep::new(4500.0, SandboxAction::Hold),
    ]
}

fn session_config() -> SessionConfig<SandboxState, SandboxAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, |state, action, _| {
        reducer(state, action)
    });
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(state: &SandboxState) -> String {
    let last = state.lines.last();
    let Some(last) = last else {
        return String::new();
    };
    last.text.clone()
}

/// The page a coding agent is building, beside the chat: Reload runs a thin
/// progress line across the frame, the frame morphs between Desktop and
/// Mobile width, and a console drawer opens to the last lines as hot
/// updates arrive.
#[component]
pub fn Run13() -> Element {
    let timeouts = use_timeouts();
    let session = use_session(session_config());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let announcement = announcement_of(&state);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let pressed = session.pressed();
    let is_reload_pressed = pressed == Some("reload");
    let is_console_pressed = pressed == Some("console");
    let reload = move |_: ()| {
        session.act(SandboxAction::Reload);
        timeouts.schedule(
            move || session.act(SandboxAction::Reloaded),
            RELOAD_MS as u64,
        );
    };
    let replay = move |_: ()| {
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
            class: "flex min-h-[30rem] w-full max-w-[40rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                SandboxPreview {
                    view: state.view,
                    on_view_change: move |view: PreviewView| session.act(SandboxAction::View(view)),
                    is_reloading: state.is_reloading,
                    on_reload: reload,
                    is_console_open: state.is_console_open,
                    on_console_open_change: move |is_open: bool| session.act(SandboxAction::Console(is_open)),
                    lines: state.lines,
                    is_reload_pressed,
                    is_console_pressed,
                    div { inert: true, class: "h-full",
                        PricingPage { edit_count: state.edit_count }
                    }
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton { is_shown: can_replay, on_replay: replay }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
