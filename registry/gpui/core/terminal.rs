use std::cmp::Ordering;

use gpui::{BoxShadow, FontWeight, black};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::effect::{Timer, on_cleanup, start_interval, start_timeout, use_cleanup_effect};
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon, RotateCcwIcon};
use ndekoui_gpui::motion::{
    Carry, CubicBezier, InViewOptions, PresenceMotion, PresenceRow, Target, Transition,
    use_in_view_within, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::{FONT, MONO};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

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
    fn color(self) -> Hsla {
        match self {
            Self::Default => theme().foreground,
            Self::Muted => theme().muted_foreground,
            Self::Success => theme().success_foreground,
            Self::Warning => theme().warning_foreground,
            Self::Error => theme().destructive_ink,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalLine {
    Command {
        text: String,
    },
    Output {
        text: String,
        tone: TerminalTone,
        delay: Option<u64>,
    },
}

impl TerminalLine {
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

/// The caret is shown for half of its turn, then hidden for the other half.
const BLINK_MS: u64 = 530;

const SEEN_SHARE: f64 = 0.5;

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

/// Where the session is: the line being written, and how much of it is typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Progress {
    cursor: usize,
    typed: usize,
}

#[derive(Clone, Copy)]
struct Pace {
    typing_speed: u64,
    output_delay: u64,
}

fn progress_at(lines: &[TerminalLine], elapsed: f64, pace: Pace) -> Progress {
    let mut left = elapsed as u64;
    for (cursor, line) in lines.iter().enumerate() {
        let mut length = 0;
        let time = match line {
            TerminalLine::Command { text } => {
                length = text.chars().count();
                length as u64 * pace.typing_speed + PAUSE_AFTER_COMMAND_MS
            }
            TerminalLine::Output { delay, .. } => delay.unwrap_or(pace.output_delay),
        };
        let is_active = left < time;
        if is_active {
            let reached = left / pace.typing_speed.max(1);
            let typed = length.min(reached as usize);
            return Progress { cursor, typed };
        }
        left -= time;
    }
    Progress {
        cursor: lines.len(),
        typed: 0,
    }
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

fn commands_of(lines: &[TerminalLine]) -> Option<String> {
    let commands: Vec<&str> = lines.iter().filter_map(TerminalLine::command).collect();
    if commands.is_empty() {
        return None;
    }
    Some(commands.join("\n"))
}

pub struct Terminal {
    key: Key,
    lines: Vec<TerminalLine>,
    title: SharedString,
    prompt: SharedString,
    typing_speed: u64,
    output_delay: u64,
    look: Look,
}

component!(Terminal);
ndekoui_gpui::default_new!(Terminal);

impl Terminal {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            lines: Vec::new(),
            title: SharedString::from(DEFAULT_TITLE),
            prompt: SharedString::from(DEFAULT_PROMPT),
            typing_speed: DEFAULT_TYPING_SPEED,
            output_delay: DEFAULT_OUTPUT_DELAY,
            look: Look::new(),
        }
    }

    pub fn lines(mut self, lines: Vec<TerminalLine>) -> Self {
        self.lines = lines;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn prompt(mut self, prompt: impl Into<SharedString>) -> Self {
        self.prompt = prompt.into();
        self
    }

    pub fn typing_speed(mut self, typing_speed: u64) -> Self {
        self.typing_speed = typing_speed;
        self
    }

    pub fn output_delay(mut self, output_delay: u64) -> Self {
        self.output_delay = output_delay;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

fn root_look() -> Look {
    let fall = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04));
    Look::new()
        .w_full()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .shadow_css(&[fall.blur_radius(px(2.0))])
        .font_family(MONO)
        .text_size(px(13.0))
        .line_height(px(24.0))
}

impl RenderOnce for Terminal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let run = use_signal(window, cx, || 0_usize);
        let can_replay = !use_prefers_reduced_motion(cx);
        let commands = commands_of(&self.lines);
        let replay = can_replay.then(|| {
            Button::new()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .look(Look::new().text_color(theme().muted_foreground))
                .aria_label("Replay")
                .on_click(move |_| run.with_mut(|run| *run += 1))
                .child(RotateCcwIcon::new())
        });
        let copy = commands.map(|commands| CopyCommandsButton {
            key: Key::here(),
            commands,
        });
        let title = div()
            .font_family(FONT)
            .text_size(px(12.0))
            .line_height(px(16.0))
            .font_weight(FontWeight::NORMAL)
            .text_color(theme().muted_foreground)
            .child(self.title);
        let buttons = div()
            .flex()
            .items_center()
            .gap_0p5()
            .children(replay)
            .children(copy);
        let bar = div()
            .flex()
            .h_10()
            .items_center()
            .justify_between()
            .gap_2()
            .pl_4()
            .pr_1p5()
            .child(title)
            .child(buttons);
        let session = TerminalSession {
            key: Key::here().named(("session", run.get())),
            lines: self.lines,
            prompt: self.prompt,
            pace: Pace {
                typing_speed: self.typing_speed,
                output_delay: self.output_delay,
            },
        };
        div()
            .look(cn([root_look(), self.look]))
            .child(bar)
            .child(session)
    }
}

struct Caret {
    key: Key,
    is_blinking: bool,
}

component!(Caret);

impl RenderOnce for Caret {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let wants_blink = self.is_blinking && !should_reduce_motion;
        let should_blink = use_signal(window, cx, || wants_blink);
        let is_shown = use_signal(window, cx, || true);
        let is_same = *should_blink.peek() == wants_blink;
        if !is_same {
            should_blink.set(wants_blink);
        }
        use_cleanup_effect(window, cx, move || {
            is_shown.set(true);
            if !should_blink.get() {
                return;
            }
            let blink = start_interval(move || is_shown.toggle(), BLINK_MS);
            on_cleanup(move || blink.clear());
        });
        let bar = is_shown.get().then(|| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(2.6))
                .bottom(px(2.6))
                .bg(theme().foreground.opacity(0.7))
        });
        div()
            .relative()
            .child(div().invisible().child("0"))
            .children(bar)
    }
}

fn prompt_view(prompt: SharedString) -> impl IntoElement {
    let space = div().invisible().child("0");
    div()
        .flex()
        .flex_shrink_0()
        .text_color(theme().muted_foreground)
        .child(prompt)
        .child(space)
}

/// The whole command keeps its room while its first letters are typed over it.
fn typed_command(
    text: &str,
    prompt: SharedString,
    typed: usize,
    is_playing: bool,
) -> impl IntoElement {
    let shown: String = text.chars().take(typed).collect();
    let caret = Caret {
        key: Key::here(),
        is_blinking: !is_playing,
    };
    let typing = div()
        .absolute()
        .top_0()
        .left_0()
        .flex()
        .child(shown)
        .child(caret);
    let room = div().invisible().child(text.to_string());
    let command = div().relative().flex_shrink_0().child(room).child(typing);
    div().flex().child(prompt_view(prompt)).child(command)
}

fn static_line(line: TerminalLine, prompt: SharedString, is_hidden: bool) -> impl IntoElement {
    let row = div().flex().when(is_hidden, |row| row.invisible());
    match line {
        TerminalLine::Command { text } => row.child(prompt_view(prompt)).child(text),
        TerminalLine::Output { text, tone, .. } => row.text_color(tone.color()).child(text),
    }
}

struct TerminalSession {
    key: Key,
    lines: Vec<TerminalLine>,
    prompt: SharedString,
    pace: Pace,
}

component!(TerminalSession);

impl RenderOnce for TerminalSession {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let options = InViewOptions {
            amount: SEEN_SHARE,
            once: true,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, options);
        let is_playing = view.is_in_view() && !should_reduce_motion;
        let is_over = use_hook(window, cx, || CopyValue::new(false));
        let is_running = is_playing && !is_over.get();
        let elapsed = use_running_time(window, cx, is_running);
        let line_count = self.lines.len();
        let mut progress = progress_at(&self.lines, elapsed, self.pace);
        if should_reduce_motion {
            progress.cursor = line_count;
        }
        let is_unfinished = progress.cursor < line_count;
        is_over.set(!is_unfinished);
        let mut rows = Vec::new();
        for (index, line) in self.lines.into_iter().enumerate() {
            let status = status_of(index, progress.cursor);
            let prompt = self.prompt.clone();
            let is_active = status == LineStatus::Active;
            let typing = line.command().filter(|_| is_active);
            if let Some(command) = typing {
                let row = typed_command(command, prompt, progress.typed, is_playing);
                rows.push(row.into_any_element());
                continue;
            }
            let is_hidden = status != LineStatus::Done;
            let row = static_line(line, prompt, is_hidden);
            rows.push(row.into_any_element());
        }
        let caret = Caret {
            key: Key::here(),
            is_blinking: true,
        };
        let last = div()
            .flex()
            .when(is_unfinished, |row| row.invisible())
            .child(prompt_view(self.prompt))
            .child(caret);
        div()
            .id("session")
            .overflow_x_scroll()
            .px_4()
            .pb_4()
            .whitespace_nowrap()
            .children(rows)
            .child(last)
            .carried(view)
    }
}

fn flag_copied(has_copied: Signal<bool>, reset: CopyValue<Option<Timer>>) {
    let pending = reset.write().take();
    if let Some(timer) = pending {
        timer.clear();
    }
    has_copied.set(true);
    let started = start_timeout(move || has_copied.set(false), COPIED_DURATION_MS);
    reset.set(Some(started));
}

struct CopyCommandsButton {
    key: Key,
    commands: String,
}

component!(CopyCommandsButton);

impl RenderOnce for CopyCommandsButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_copied = use_signal(window, cx, || false);
        let reset = use_hook(window, cx, || CopyValue::new(None::<Timer>));
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let motion = icon_motion_of(should_reduce_motion);
        let is_copied = has_copied.get();
        let icons = use_swap(window, cx, &is_copied, key_of_copied);
        let mut rows = Vec::new();
        for row in icons.rows() {
            let icon = CopyIconRow {
                key: Key::here().named(usize::from(row.key)),
                presence: row.presence,
                is_check: row.item,
                motion,
            };
            rows.push(icon);
        }
        let commands = self.commands;
        let copy = move || {
            let text = commands.clone();
            spawn(async move {
                let has_written = write_text(text).await;
                if has_written {
                    flag_copied(has_copied, reset);
                }
            });
        };
        let mut label = "Copy commands";
        if is_copied {
            label = "Copied";
        }
        Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .look(Look::new().text_color(theme().muted_foreground))
            .aria_label(label)
            .on_click(move |_| copy())
            .children(rows)
    }
}

struct CopyIconRow {
    key: Key,
    presence: PresenceRow,
    is_check: bool,
    motion: PresenceMotion,
}

component!(CopyIconRow);

impl RenderOnce for CopyIconRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence, self.motion);
        let look = Look::new().flex();
        let icon = if self.is_check {
            CheckIcon::new().into_any_element()
        } else {
            CopyIcon::new().into_any_element()
        };
        div()
            .look(cn([look, presence.look()]))
            .child(icon)
            .carried(presence)
    }
}
