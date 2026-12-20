use std::cmp::Ordering;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::effect::{Timer, start_interval, start_timeout};
use ndekoui_leptos::icons::{CheckIcon, CopyIcon, RotateCcwIcon};
use ndekoui_leptos::motion::{
    CubicBezier, EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, PresenceMotion, PresenceRow,
    Target, Transition, use_keyframe_loop, use_row_presence, use_swap,
};
use ndekoui_leptos::visibility::use_in_view;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// The colour of a line of output.
#[allow(dead_code, reason = "an app uses only some of the tones")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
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
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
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

/// How much of the session must show before it plays.
const IN_VIEW_AMOUNT: f64 = 0.5;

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

/// A text as a text only when it has one: Leptos writes an empty text as a
/// space on the server.
fn shown_text_of(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

/// A terminal that plays a session once it is in view: the commands type
/// themselves and their output follows. It has a button to replay it and one
/// to copy the commands. Under reduced motion the whole session shows at
/// once.
#[component]
pub fn Terminal(
    /// The commands and the output of the session, in order.
    #[prop(into)]
    lines: Signal<Vec<TerminalLine>>,
    /// The title in the bar.
    #[prop(into, default = DEFAULT_TITLE.into())]
    title: Signal<String>,
    /// The text before each command.
    #[prop(into, default = DEFAULT_PROMPT.into())]
    prompt: Signal<String>,
    /// The time each character takes, in milliseconds.
    #[prop(into, default = Signal::stored(DEFAULT_TYPING_SPEED))]
    typing_speed: Signal<u64>,
    /// The wait before each line of output, in milliseconds.
    #[prop(into, default = Signal::stored(DEFAULT_OUTPUT_DELAY))]
    output_delay: Signal<u64>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let run = RwSignal::new(0_u32);
    let should_reduce_motion = use_prefers_reduced_motion();
    let commands = Memo::new(move |_| lines.with(|lines| commands_of(lines)));
    let has_commands = move || commands.with(Option::is_some);
    let shown_commands = Signal::derive(move || commands.get().unwrap_or_default());
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };
    let replay = move |_| run.update(|current| *current += 1);
    // A new run draws a new session, which plays from its first line.
    let session = move || {
        run.track();
        view! {
            <TerminalSession
                lines=lines
                prompt=prompt
                typing_speed=typing_speed
                output_delay=output_delay
            />
        }
    };

    view! {
        <div class=root_class>
            <div class="flex h-10 items-center justify-between gap-2 pr-1.5 pl-4">
                <span class="text-muted-foreground font-sans text-xs">
                    {move || shown_text_of(title.get())}
                </span>
                <div class="flex items-center gap-0.5">
                    <Show when=move || !should_reduce_motion.get()>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            class="text-muted-foreground"
                            attr:aria-label="Replay"
                            on_click=replay
                        >
                            <RotateCcwIcon />
                        </Button>
                    </Show>
                    <Show when=has_commands>
                        <CopyCommandsButton commands=shown_commands />
                    </Show>
                </div>
            </div>
            {session}
        </div>
    }
}

#[component]
fn Caret(
    #[prop(into)] is_blinking: Signal<bool>,
    #[prop(into, optional)] style: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let plan = Signal::derive(move || {
        let reduces_motion = should_reduce_motion.get();
        let should_blink = is_blinking.get() && !reduces_motion;
        caret_plan_of(should_blink)
    });
    let looped = use_keyframe_loop(plan);

    view! { <span aria-hidden="true" class=CARET_CLASS style=move || style.get() node_ref=looped></span> }
}

#[component]
fn Prompt(prompt: Signal<String>) -> impl IntoView {
    view! {
        <span aria-hidden="true" class="text-muted-foreground shrink-0 pr-[1ch] select-none">
            {move || shown_text_of(prompt.get())}
        </span>
    }
}

/// A command that types itself while it plays, then says so.
#[component]
fn TypedCommand(
    text: String,
    prompt: Signal<String>,
    is_playing: Signal<bool>,
    typing_speed: Signal<u64>,
    on_typed: Callback<()>,
) -> impl IntoView {
    let length = text.chars().count();
    let typed = RwSignal::new(0_usize);
    let is_typing = Memo::new(move |_| {
        let has_more = typed.get() < length;
        is_playing.get() && has_more
    });
    let has_typed = Memo::new(move |_| {
        let is_complete = typed.get() >= length;
        is_playing.get() && is_complete
    });
    Effect::new(move |_| {
        if !is_typing.get() {
            return;
        }
        let type_next = move || typed.update(|count| *count += 1);
        let interval = start_interval(type_next, typing_speed.get());
        on_cleanup(move || interval.clear());
    });
    Effect::new(move |_| {
        if !has_typed.get() {
            return;
        }
        let timeout = start_timeout(move || on_typed.run(()), PAUSE_AFTER_COMMAND_MS);
        on_cleanup(move || timeout.clear());
    });
    let is_waiting = Signal::derive(move || !is_playing.get());
    let caret_style = Signal::derive(move || Some(caret_offset_of(typed.get())));

    view! {
        <div class="flex">
            <Prompt prompt=prompt />
            <span class="relative shrink-0">
                <span class="block" style=move || typed_clip_of(typed.get())>
                    {shown_text_of(text)}
                </span>
                <Caret is_blinking=is_waiting style=caret_style />
            </span>
        </div>
    }
}

/// A line that shows whole, or holds its place until its turn.
#[component]
fn StaticLine(
    line: TerminalLine,
    prompt: Signal<String>,
    is_hidden: Signal<bool>,
) -> impl IntoView {
    let hidden_class = move || hidden_class_of(is_hidden.get());
    match line {
        TerminalLine::Command { text } => view! {
            <div class=move || cn(&["flex", hidden_class()])>
                <Prompt prompt=prompt />
                <span class="shrink-0">{shown_text_of(text)}</span>
            </div>
        }
        .into_any(),
        TerminalLine::Output { text, tone, .. } => view! {
            <div class=move || cn(&["shrink-0", tone.class(), hidden_class()])>
                {shown_text_of(text)}
            </div>
        }
        .into_any(),
    }
}

/// One line of the session: typed while it is the command that plays, else
/// whole.
#[component]
fn SessionLine(
    index: usize,
    line: TerminalLine,
    cursor: Memo<usize>,
    prompt: Signal<String>,
    is_playing: Signal<bool>,
    typing_speed: Signal<u64>,
    on_typed: Callback<()>,
) -> impl IntoView {
    let status = Memo::new(move |_| status_of(index, cursor.get()));
    let is_command = line.command().is_some();
    let is_typing = Memo::new(move |_| {
        let is_active = status.get() == LineStatus::Active;
        is_active && is_command
    });
    let is_hidden = Signal::derive(move || status.get() == LineStatus::Pending);

    move || {
        if is_typing.get() {
            let text = line.text().to_string();
            return view! {
                <TypedCommand
                    text=text
                    prompt=prompt
                    is_playing=is_playing
                    typing_speed=typing_speed
                    on_typed=on_typed
                />
            }
            .into_any();
        }
        view! { <StaticLine line=line.clone() prompt=prompt is_hidden=is_hidden /> }.into_any()
    }
}

#[component]
fn TerminalSession(
    lines: Signal<Vec<TerminalLine>>,
    prompt: Signal<String>,
    typing_speed: Signal<u64>,
    output_delay: Signal<u64>,
) -> impl IntoView {
    let session = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_in_view = use_in_view(session, IN_VIEW_AMOUNT);
    // Seen once, the session keeps playing off screen.
    let has_been_in_view = Memo::new(move |seen| {
        let was_seen = seen.copied().unwrap_or(false);
        is_in_view.get() || was_seen
    });
    let active_line = RwSignal::new(0_usize);
    let line_count = Memo::new(move |_| lines.with(Vec::len));
    let cursor = Memo::new(move |_| {
        let reduces_motion = should_reduce_motion.get();
        cursor_of(reduces_motion, active_line.get(), line_count.get())
    });
    let is_playing = Signal::derive(move || {
        let reduces_motion = should_reduce_motion.get();
        has_been_in_view.get() && !reduces_motion
    });
    let is_unfinished = move || cursor.get() < line_count.get();
    let advance = move || active_line.update(|current| *current += 1);
    Effect::new(move |_| {
        if !is_playing.get() {
            return;
        }
        let index = active_line.get();
        let default_delay = output_delay.get();
        let delay = lines.with(|lines| output_delay_at(lines, index, default_delay));
        let Some(delay) = delay else {
            return;
        };
        let timeout = start_timeout(advance, delay);
        on_cleanup(move || timeout.clear());
    });
    let on_typed = Callback::new(move |()| advance());
    let numbered_lines = move || {
        let numbered = lines.get().into_iter().enumerate();
        numbered.collect::<Vec<_>>()
    };

    view! {
        <div node_ref=session class="overflow-x-auto px-4 pb-4 whitespace-pre">
            <For each=numbered_lines key=|line| line.clone() let:line>
                <SessionLine
                    index=line.0
                    line=line.1
                    cursor=cursor
                    prompt=prompt
                    is_playing=is_playing
                    typing_speed=typing_speed
                    on_typed=on_typed
                />
            </For>
            <div aria-hidden="true" class=move || cn(&["flex", hidden_class_of(is_unfinished())])>
                <Prompt prompt=prompt />
                <span class="relative">
                    <span class="invisible">" "</span>
                    <Caret is_blinking=true />
                </span>
            </div>
        </div>
    }
}

fn clear_reset(reset: StoredValue<Option<Timer>>) {
    let pending = reset.try_update_value(Option::take).flatten();
    if let Some(timer) = pending {
        timer.clear();
    }
}

/// Shows the check for a moment, starting the moment over on each copy.
fn flag_copied(has_copied: RwSignal<bool>, reset: StoredValue<Option<Timer>>) {
    clear_reset(reset);
    has_copied.set(true);
    let unflag = move || has_copied.set(false);
    let started = start_timeout(unflag, COPIED_DURATION_MS);
    reset.set_value(Some(started));
}

#[component]
fn CopyCommandsButton(commands: Signal<String>) -> impl IntoView {
    let has_copied = RwSignal::new(false);
    let reset = StoredValue::new(None::<Timer>);
    on_cleanup(move || clear_reset(reset));
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || icon_motion_of(should_reduce_motion.get()));
    let icons = use_swap(has_copied, key_of_copied);
    let copy = move |_| {
        let text = commands.get_untracked();
        spawn_local(async move {
            let has_written = write_text(&text).await;
            if !has_written {
                return;
            }
            // The button may have gone while the page wrote the text.
            if has_copied.is_disposed() {
                return;
            }
            flag_copied(has_copied, reset);
        });
    };

    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            class="text-muted-foreground"
            attr:aria-label="Copy commands"
            on_click=copy
        >
            <For each=move || icons.rows() key=|row| row.key let:row>
                <CopyIconRow presence=row.presence is_check=row.item motion=motion />
            </For>
            <span class="sr-only" aria-live="polite">
                {move || has_copied.get().then_some("Copied")}
            </span>
        </Button>
    }
}

/// The copy icon, or the check that takes its place for a moment.
#[component]
fn CopyIconRow(
    presence: PresenceRow,
    is_check: bool,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);

    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {is_check.then(|| view! { <CheckIcon /> })}
            {(!is_check).then(|| view! { <CopyIcon /> })}
        </span>
    }
}
