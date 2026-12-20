use std::cmp::Ordering;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::effect::{
    Timer, on_cleanup, start_interval, start_timeout, use_cleanup_effect,
};
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon, RotateCcwIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, PresenceMotion, PresenceRow,
    Target, Transition, use_keyframe_loop, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// The colour of a line of output.
#[allow(dead_code, reason = "an app uses only some of the tones")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TerminalTone {
    #[default]
    Default,
    Muted,
    Success,
    Warning,
    Error,
}

impl TerminalTone {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "text-foreground",
            Self::Muted => "text-muted-foreground",
            Self::Success => "text-success-foreground",
            Self::Warning => "text-warning-foreground",
            Self::Error => "text-destructive-ink",
        }
    }
}

/// A line of the session: a command that types itself, or what it prints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalLine {
    Command {
        text: String,
    },
    Output {
        text: String,
        tone: TerminalTone,
        /// The wait before the line shows, in milliseconds. The terminal's
        /// `output_delay` when there is none.
        delay: Option<u64>,
    },
}

impl TerminalLine {
    fn text(&self) -> &str {
        match self {
            Self::Command { text } | Self::Output { text, .. } => text,
        }
    }

    fn command(&self) -> Option<&str> {
        match self {
            Self::Command { text } => Some(text),
            Self::Output { .. } => None,
        }
    }
}

const PAUSE_AFTER_COMMAND_MS: u64 = 400;

const COPIED_DURATION_MS: u64 = 1600;

const DEFAULT_TITLE: &str = "Terminal";

const DEFAULT_PROMPT: &str = "$";

const DEFAULT_TYPING_SPEED: u64 = 32;

const DEFAULT_OUTPUT_DELAY: u64 = 120;

/// Where the script takes the mark of the session it watches.
const MARK_SLOT: &str = "__MARK__";

/// What tells the script the session goes away.
const CLOSE: &str = "close";

/// Says once that half of the session shows, as motion's `useInView` with
/// `once` reads it. The script runs in the page, since Dioxus desktop and
/// mobile run Rust outside the webview.
const WATCH: &str = r#"
await new Promise(requestAnimationFrame);
const element = document.querySelector(`[data-ndekoui-terminal="__MARK__"]`);
if (!element) {
  return;
}
function follow(entries) {
  const isInView = entries.some((entry) => entry.isIntersecting);
  if (!isInView) {
    return;
  }
  observer.disconnect();
  dioxus.send(true);
}
const observer = new IntersectionObserver(follow, { threshold: 0.5 });
observer.observe(element);
await dioxus.recv();
observer.disconnect();
"#;

/// The number of the next session watched.
static NEXT_SESSION: AtomicU64 = AtomicU64::new(0);

const ROOT_CLASS: &str = "bg-card hairline-ring ring-border w-full overflow-hidden rounded-xl font-mono text-[13px] leading-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CARET_CLASS: &str = "bg-foreground/70 absolute inset-y-[0.2em] left-0 w-[1ch]";

const HIDDEN_CLASS: &str = "opacity-0";

const BLINK_SECONDS: f64 = 1.06;

/// The caret shows for half a round, then hides for the other half.
const BLINK_STEPS: &str = "steps(2, jump-none)";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SHRUNK: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const FULL_SIZE: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ICON_SWAP: PresenceMotion = PresenceMotion {
    initial: SHRUNK,
    animate: FULL_SIZE,
    exit: SHRUNK,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const ICON_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    ..ICON_SWAP
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LineStatus {
    Done,
    Active,
    Pending,
}

fn status_of(index: usize, cursor: usize) -> LineStatus {
    match index.cmp(&cursor) {
        Ordering::Less => LineStatus::Done,
        Ordering::Equal => LineStatus::Active,
        Ordering::Greater => LineStatus::Pending,
    }
}

/// The line that plays. Under reduced motion they all show at once.
fn cursor_of(should_reduce_motion: bool, active_line: usize, line_count: usize) -> usize {
    if should_reduce_motion {
        return line_count;
    }
    active_line
}

fn typed_clip_of(typed: usize) -> String {
    format!("clip-path:inset(0 calc(100% - {typed}ch) 0 0)")
}

fn caret_offset_of(typed: usize) -> String {
    format!("transform:translateX({typed}ch)")
}

fn blink_plan() -> KeyframeLoop {
    let timing = LoopTiming {
        duration: BLINK_SECONDS,
        ease: EASE_IN_OUT,
        delay: 0.0,
    };
    let mut plan = KeyframeLoop::new(&[LoopValue::Opacity(vec![1.0, 0.0])], timing);
    for track in &mut plan.tracks {
        track.easing = BLINK_STEPS.to_string();
    }
    plan
}

fn caret_plan_of(should_blink: bool) -> KeyframeLoop {
    if should_blink {
        return blink_plan();
    }
    KeyframeLoop::still()
}

fn icon_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ICON_FADE;
    }
    ICON_SWAP
}

fn key_of_copied(has_copied: &bool) -> bool {
    *has_copied
}

/// The wait before the line at `index` shows, when it is one of output.
fn output_delay_at(lines: &[TerminalLine], index: usize, output_delay: u64) -> Option<u64> {
    let line = lines.get(index)?;
    match line {
        TerminalLine::Command { .. } => None,
        TerminalLine::Output { delay, .. } => Some(delay.unwrap_or(output_delay)),
    }
}

/// Every command of the session, one per line, or nothing without one.
fn commands_of(lines: &[TerminalLine]) -> Option<String> {
    let commands: Vec<&str> = lines.iter().filter_map(TerminalLine::command).collect();
    if commands.is_empty() {
        return None;
    }
    Some(commands.join("\n"))
}

fn hidden_class_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return HIDDEN_CLASS;
    }
    ""
}

fn next_session_number() -> u64 {
    NEXT_SESSION.fetch_add(1, AtomicOrdering::Relaxed)
}

/// Whether the session has shown: write `"data-ndekoui-terminal":
/// seen.mark()` on its element and set `is_mounted` once it has mounted.
#[derive(Clone, Copy)]
struct Seen {
    number: u64,
    is_mounted: Signal<bool>,
    has_been_in_view: Signal<bool>,
}

impl Seen {
    /// The value of the mark. It comes once the element has mounted, so the
    /// server render matches React's.
    fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        Some(number.to_string())
    }
}

async fn listen(mut has_been_in_view: Signal<bool>, mut script: Eval) {
    let received = script.recv::<bool>().await;
    if received.is_ok() {
        has_been_in_view.set(true);
    }
}

fn use_seen_once() -> Seen {
    let number = use_hook(next_session_number);
    let is_mounted = use_signal(|| false);
    let has_been_in_view = use_signal(|| false);
    // Effects run once the page has the render, and never on the server.
    use_cleanup_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let mark = number.to_string();
        let source = WATCH.replace(MARK_SLOT, &mark);
        let script = document::eval(&source);
        spawn(listen(has_been_in_view, script));
        on_cleanup(move || {
            let _ = script.send(CLOSE);
        });
    });
    Seen {
        number,
        is_mounted,
        has_been_in_view,
    }
}

/// A terminal that plays a session once it is in view: the commands type
/// themselves and their output follows. It has a button to replay it and one
/// to copy the commands. Under reduced motion the whole session shows at
/// once.
#[component]
pub fn Terminal(
    /// The commands and the output of the session, in order.
    lines: Vec<TerminalLine>,
    /// The title in the bar.
    #[props(into, default = DEFAULT_TITLE.to_string())]
    title: String,
    /// The text before each command.
    #[props(into, default = DEFAULT_PROMPT.to_string())]
    prompt: String,
    /// The time each character takes, in milliseconds.
    #[props(default = DEFAULT_TYPING_SPEED)]
    typing_speed: u64,
    /// The wait before each line of output, in milliseconds.
    #[props(default = DEFAULT_OUTPUT_DELAY)]
    output_delay: u64,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut run = use_signal(|| 0_u32);
    let should_reduce_motion = use_prefers_reduced_motion();
    let can_replay = !should_reduce_motion();
    let commands = commands_of(&lines);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);
    // A new run draws a new session, which plays from its first line.
    let session_key = run();

    rsx! {
        div { class: root_class,
            div { class: "flex h-10 items-center justify-between gap-2 pr-1.5 pl-4",
                span { class: "text-muted-foreground font-sans text-xs", "{title}" }
                div { class: "flex items-center gap-0.5",
                    if can_replay {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            class: "text-muted-foreground",
                            aria_label: "Replay",
                            onclick: move |_| run += 1,
                            RotateCcwIcon {}
                        }
                    }
                    if let Some(commands) = commands {
                        CopyCommandsButton { commands }
                    }
                }
            }
            TerminalSession {
                key: "{session_key}",
                lines,
                prompt,
                typing_speed,
                output_delay,
            }
        }
    }
}

#[component]
fn Caret(is_blinking: bool, #[props(into)] style: Option<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let should_blink = is_blinking && !reduces_motion;
    let looped = use_keyframe_loop(&caret_plan_of(should_blink));

    rsx! {
        span {
            aria_hidden: "true",
            class: CARET_CLASS,
            style,
            "data-ndekoui-loop": looped.mark(),
            onmounted: move |event| looped.on_mounted(event),
        }
    }
}

#[component]
fn Prompt(prompt: String) -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            class: "text-muted-foreground shrink-0 pr-[1ch] select-none",
            "{prompt}"
        }
    }
}

/// A command that types itself while it plays, then says so.
#[component]
fn TypedCommand(
    text: String,
    prompt: String,
    is_playing: ReadSignal<bool>,
    typing_speed: ReadSignal<u64>,
    on_typed: EventHandler<()>,
) -> Element {
    let length = text.chars().count();
    let mut typed = use_signal(|| 0_usize);
    let is_typing = use_memo(move || {
        let has_more = typed() < length;
        is_playing() && has_more
    });
    let has_typed = use_memo(move || {
        let is_complete = typed() >= length;
        is_playing() && is_complete
    });
    use_cleanup_effect(move || {
        if !is_typing() {
            return;
        }
        let type_next = move || typed += 1;
        let interval = start_interval(type_next, typing_speed());
        on_cleanup(move || interval.clear());
    });
    use_cleanup_effect(move || {
        if !has_typed() {
            return;
        }
        let timeout = start_timeout(move || on_typed.call(()), PAUSE_AFTER_COMMAND_MS);
        on_cleanup(move || timeout.clear());
    });
    let is_waiting = !is_playing();

    rsx! {
        div { class: "flex",
            Prompt { prompt }
            span { class: "relative shrink-0",
                span { class: "block", style: typed_clip_of(typed()), "{text}" }
                Caret { is_blinking: is_waiting, style: caret_offset_of(typed()) }
            }
        }
    }
}

/// A line that shows whole, or holds its place until its turn.
#[component]
fn StaticLine(line: TerminalLine, prompt: String, is_hidden: bool) -> Element {
    let hidden_class = hidden_class_of(is_hidden);
    match line {
        TerminalLine::Command { text } => rsx! {
            div { class: cn(&["flex", hidden_class]),
                Prompt { prompt }
                span { class: "shrink-0", "{text}" }
            }
        },
        TerminalLine::Output { text, tone, .. } => rsx! {
            div { class: cn(&["shrink-0", tone.class(), hidden_class]), "{text}" }
        },
    }
}

/// One line of the session: typed while it is the command that plays, else
/// whole.
#[component]
fn SessionLine(
    line: TerminalLine,
    status: LineStatus,
    prompt: String,
    is_playing: bool,
    typing_speed: u64,
    on_typed: EventHandler<()>,
) -> Element {
    let is_active = status == LineStatus::Active;
    let is_command = line.command().is_some();
    let is_typing = is_active && is_command;
    if is_typing {
        return rsx! {
            TypedCommand {
                text: line.text(),
                prompt,
                is_playing,
                typing_speed,
                on_typed,
            }
        };
    }

    rsx! {
        StaticLine { line, prompt, is_hidden: status == LineStatus::Pending }
    }
}

#[component]
fn TerminalSession(
    lines: ReadSignal<Vec<TerminalLine>>,
    prompt: String,
    typing_speed: u64,
    output_delay: ReadSignal<u64>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let seen = use_seen_once();
    let mut is_mounted = seen.is_mounted;
    let has_been_in_view = seen.has_been_in_view;
    let mut active_line = use_signal(|| 0_usize);
    let is_playing = use_memo(move || {
        let reduces_motion = should_reduce_motion();
        has_been_in_view() && !reduces_motion
    });
    let mut advance = move || active_line += 1;
    use_cleanup_effect(move || {
        if !is_playing() {
            return;
        }
        let index = active_line();
        let default_delay = output_delay();
        let delay = output_delay_at(&lines.read(), index, default_delay);
        let Some(delay) = delay else {
            return;
        };
        let timeout = start_timeout(advance, delay);
        on_cleanup(move || timeout.clear());
    });
    let shown_lines = lines();
    let line_count = shown_lines.len();
    let cursor = cursor_of(should_reduce_motion(), active_line(), line_count);
    let is_unfinished = cursor < line_count;

    rsx! {
        div {
            class: "overflow-x-auto px-4 pb-4 whitespace-pre",
            "data-ndekoui-terminal": seen.mark(),
            onmounted: move |_| is_mounted.set(true),
            for (index , line) in shown_lines.into_iter().enumerate() {
                SessionLine {
                    key: "{index}-{line.text()}",
                    line,
                    status: status_of(index, cursor),
                    prompt: prompt.clone(),
                    is_playing: is_playing(),
                    typing_speed,
                    on_typed: move |()| advance(),
                }
            }
            div {
                aria_hidden: "true",
                class: cn(&["flex", hidden_class_of(is_unfinished)]),
                Prompt { prompt }
                span { class: "relative",
                    span { class: "invisible", " " }
                    Caret { is_blinking: true }
                }
            }
        }
    }
}

fn clear_reset(mut reset: CopyValue<Option<Timer>>) {
    let pending = reset.take();
    if let Some(timer) = pending {
        timer.clear();
    }
}

/// Shows the check for a moment, starting the moment over on each copy.
fn flag_copied(mut has_copied: Signal<bool>, mut reset: CopyValue<Option<Timer>>) {
    clear_reset(reset);
    has_copied.set(true);
    let unflag = move || has_copied.set(false);
    let started = start_timeout(unflag, COPIED_DURATION_MS);
    reset.set(Some(started));
}

#[component]
fn CopyCommandsButton(commands: String) -> Element {
    let has_copied = use_signal(|| false);
    let reset = use_hook(|| CopyValue::new(None::<Timer>));
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = icon_motion_of(should_reduce_motion());
    let icons = use_swap(&has_copied(), key_of_copied);
    let rows = icons.rows();
    let copy = move |_| {
        let text = commands.clone();
        spawn(async move {
            let has_written = write_text(text).await;
            if has_written {
                flag_copied(has_copied, reset);
            }
        });
    };

    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            class: "text-muted-foreground",
            aria_label: "Copy commands",
            onclick: copy,
            for row in rows {
                CopyIconRow {
                    key: "{row.key}",
                    presence: row.presence,
                    is_check: row.item,
                    motion,
                }
            }
            span { class: "sr-only", aria_live: "polite",
                if has_copied() {
                    "Copied"
                }
            }
        }
    }
}

/// The copy icon, or the check that takes its place for a moment.
#[component]
fn CopyIconRow(presence: PresenceRow, is_check: bool, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);

    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_check {
                CheckIcon {}
            } else {
                CopyIcon {}
            }
        }
    }
}
