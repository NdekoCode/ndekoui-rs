use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{AudioLinesIcon, MicIcon, MicOffIcon, PhoneOffIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::media_clock::{format_clock, spoken_clock_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::speech_envelope::speech_level_at;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::use_live_now;

use super::data::{CALL_TITLE, Speaker, TranscriptLine};
use super::session::CallStatus;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscMode {
    Connecting,
    Listening,
    Speaking,
    Muted,
    Ended,
}

/// How much of the gap to the new level is closed on each frame, so the
/// disc breathes instead of jumping.
const LEVEL_EASING: f64 = 0.16;

const HALO_REACH: f64 = 0.22;

const OUTER_REACH: f64 = 0.42;

/// The simulated voice the disc breathes with.
const VOICE_SEED: f64 = 2.4;

/// The transcript shows the last few lines said.
const RECENT_LINES: usize = 3;

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col items-center gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CORE: &str = "gem-plate relative flex size-16 items-center justify-center rounded-full transition-[background-image] duration-300 @3xl:size-20";

const LINE_TEXT: &str = "pb-2 text-[13px] leading-snug transition-opacity duration-300";

fn word_of(mode: DiscMode) -> &'static str {
    match mode {
        DiscMode::Connecting => "Connecting",
        DiscMode::Listening => "Listening",
        DiscMode::Speaking => "Speaking",
        DiscMode::Muted => "Muted",
        DiscMode::Ended => "Call ended",
    }
}

fn intensity_of(mode: DiscMode) -> f64 {
    match mode {
        DiscMode::Connecting => 0.0,
        DiscMode::Listening => 0.65,
        DiscMode::Speaking => 1.0,
        DiscMode::Muted => 0.04,
        DiscMode::Ended => 0.0,
    }
}

/// What the disc shows: connecting, listening, speaking, muted or ended.
pub fn disc_mode_of(status: CallStatus, is_muted: bool, speaker: Option<Speaker>) -> DiscMode {
    if status == CallStatus::Ended {
        return DiscMode::Ended;
    }
    if status == CallStatus::Ringing {
        return DiscMode::Connecting;
    }
    if is_muted {
        return DiscMode::Muted;
    }
    if speaker == Some(Speaker::Assistant) {
        return DiscMode::Speaking;
    }
    DiscMode::Listening
}

#[component]
fn ModeGlyph(mode: DiscMode) -> Element {
    match mode {
        DiscMode::Speaking => rsx! {
            AudioLinesIcon { class: "size-7" }
        },
        DiscMode::Muted => rsx! {
            MicOffIcon { class: "size-7" }
        },
        DiscMode::Ended => rsx! {
            PhoneOffIcon { class: "size-7" }
        },
        DiscMode::Connecting => rsx! {
            MicIcon { class: "size-7" }
        },
        DiscMode::Listening => rsx! {
            MicIcon { class: "size-7" }
        },
    }
}

fn core_tone_of(mode: DiscMode) -> &'static str {
    let is_ended = mode == DiscMode::Ended;
    let is_muted = mode == DiscMode::Muted;
    let is_quiet = is_ended || is_muted;
    if is_quiet {
        return "[--gem:var(--muted-foreground)]";
    }
    "[--gem:var(--primary)]"
}

/// The halo's transform at `level`, or none while the disc rests.
fn transform_of(level: Option<f64>, reach: f64) -> Option<String> {
    let level = level?;
    let scale = 1.0 + level * reach;
    Some(format!("transform: scale({scale})"))
}

/// Eases the level toward the voice on each of the page's frames, as loud
/// as the latest `mode` makes it.
async fn breathe(mut level: Signal<Option<f64>>, mode: Rc<Cell<DiscMode>>) {
    let mut frames = Frames::start();
    let mut current = 0.0;
    while let Some(elapsed) = frames.next().await {
        let voice = speech_level_at(elapsed, VOICE_SEED);
        let intensity = intensity_of(mode.get());
        let target = voice * intensity;
        let gap = target - current;
        current += gap * LEVEL_EASING;
        level.set(Some(current));
    }
}

/// The disc's two halos. Only they draw again on each frame.
#[component]
fn Halos(level: Signal<Option<f64>>) -> Element {
    let current = level();
    let outer_style = transform_of(current, OUTER_REACH);
    let halo_style = transform_of(current, HALO_REACH);

    rsx! {
        span {
            style: outer_style,
            "aria-hidden": "true",
            class: "bg-primary/[0.07] absolute inset-4 rounded-full",
        }
        span {
            style: halo_style,
            "aria-hidden": "true",
            class: "bg-primary/[0.12] absolute inset-7 rounded-full",
        }
    }
}

/// A disc whose two halos breathe with the voice while `is_active`; with
/// reduced motion they hold still.
#[component]
fn VoiceDisc(mode: DiscMode, is_active: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut level = use_signal(|| None::<f64>);
    let latest = use_hook(|| Rc::new(Cell::new(mode)));
    latest.set(mode);
    let breathing = use_hook(|| Rc::new(Cell::new(None::<Task>)));
    let should_reduce = should_reduce_motion();
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|is_active, should_reduce| {
        if let Some(task) = breathing.take() {
            task.cancel();
        }
        level.set(None);
        let should_draw = is_active && !should_reduce;
        if !should_draw {
            return;
        }
        let task = spawn(breathe(level, latest.clone()));
        breathing.set(Some(task));
    }));
    let core_class = cn(&[CORE, core_tone_of(mode)]);
    let mode_key = word_of(mode);

    rsx! {
        div { class: "relative flex size-32 shrink-0 items-center justify-center @3xl:size-40",
            Halos { level }
            span { class: core_class,
                Swap { swap_key: mode_key,
                    ModeGlyph { mode }
                }
            }
        }
    }
}

fn elapsed_of_call(started_at: Option<f64>, ended_at: Option<f64>, now: f64) -> f64 {
    let Some(started_at) = started_at else {
        return 0.0;
    };
    let end = ended_at.unwrap_or(now);
    let elapsed = end - started_at;
    elapsed.max(0.0)
}

/// The call's length. Only this text draws again each second.
#[component]
fn CallClock(
    #[props(!optional)] started_at: Option<f64>,
    #[props(!optional)] ended_at: Option<f64>,
) -> Element {
    let has_started = started_at.is_some();
    let has_ended = ended_at.is_some();
    let is_running = has_started && !has_ended;
    let now = use_live_now(1000, is_running);
    let elapsed = elapsed_of_call(started_at, ended_at, now());
    let shown = format_clock(elapsed);
    let spoken = spoken_clock_of(elapsed);

    rsx! {
        span { class: "text-muted-foreground inline-block w-10 text-center text-[13px] tabular-nums",
            span { "aria-hidden": "true", "{shown}" }
            span { class: "sr-only", "{spoken}" }
        }
    }
}

/// A line of the transcript, and whether it is the latest said.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ShownLine {
    line: TranscriptLine,
    is_latest: bool,
}

fn speaker_word_of(speaker: Speaker) -> &'static str {
    match speaker {
        Speaker::Person => "You",
        Speaker::Assistant => "Assistant",
    }
}

fn line_tone_of(is_latest: bool) -> &'static str {
    if is_latest {
        return "opacity-100";
    }
    "opacity-45"
}

fn recent_lines_of(lines: &[TranscriptLine]) -> Vec<ShownLine> {
    let start = lines.len().saturating_sub(RECENT_LINES);
    let recent = &lines[start..];
    let last = recent.len().saturating_sub(1);
    let shown = recent.iter().enumerate().map(|(index, line)| ShownLine {
        line: *line,
        is_latest: index == last,
    });
    shown.collect()
}

fn key_of_line(item: &ShownLine) -> &'static str {
    item.line.id
}

/// A line said, dimmed once a newer one comes.
#[component]
fn TranscriptRow(item: ShownLine, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let text_class = cn(&[LINE_TEXT, line_tone_of(item.is_latest)]);
    let speaker = speaker_word_of(item.line.speaker);
    let text = item.line.text;

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            p { class: text_class,
                span { class: "text-muted-foreground", "{speaker}" }
                " "
                "{text}"
            }
        }
    }
}

/// The last lines said, the newest at the bottom.
#[component]
fn Transcript(lines: &'static [TranscriptLine]) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let recent = recent_lines_of(lines);
    let list = use_presence_list(&recent, key_of_line, PresenceMode::Sync);
    let rows = list.rows();
    let is_empty = lines.is_empty();

    rsx! {
        div { class: "flex h-36 w-full flex-col justify-end overflow-hidden",
            if is_empty {
                p { class: "text-muted-foreground m-auto text-center text-[13px]",
                    "What is said shows up here"
                }
            }
            ol { aria_label: "Transcript", class: "flex flex-col",
                for row in rows {
                    TranscriptRow {
                        key: "{row.key}",
                        item: row.item,
                        presence: row.presence,
                        motion: row_motion,
                    }
                }
            }
        }
    }
}

fn mute_label_of(is_muted: bool) -> &'static str {
    if is_muted {
        return "Unmute";
    }
    "Mute"
}

fn pressed_destructive_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-destructive/85";
    }
    ""
}

/// The call: its title and length, the breathing disc, what it is doing,
/// the last lines said, and the mute and end buttons, which give way to
/// `footer` once the call has ended.
#[component]
pub fn CallPanel(
    status: CallStatus,
    mode: DiscMode,
    is_muted: bool,
    lines: &'static [TranscriptLine],
    #[props(!optional)] started_at: Option<f64>,
    #[props(!optional)] ended_at: Option<f64>,
    /// False while the block is off screen: the disc stops drawing.
    is_active: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_toggle_mute: EventHandler<()>,
    on_end: EventHandler<()>,
    footer: Element,
) -> Element {
    let is_live = status == CallStatus::Live;
    let is_ended = status == CallStatus::Ended;
    let is_disc_active = is_active && is_live;
    let mode_word = word_of(mode);
    let mute_label = mute_label_of(is_muted);
    let mute_pressed = is_muted.to_string();
    let is_end_pressed = pressed == Some("end");
    let end_class = pressed_destructive_of(is_end_pressed);

    rsx! {
        section { aria_label: "Call", class: PANEL,
            div { class: "flex w-full items-center justify-between gap-3",
                h2 { class: "min-w-0 truncate text-sm font-medium", "{CALL_TITLE}" }
                CallClock { started_at, ended_at }
            }
            VoiceDisc { mode, is_active: is_disc_active }
            Swap { swap_key: mode_word, class: "text-[13px] font-medium", "{mode_word}" }
            Transcript { lines }
            div { class: "flex h-9 items-center gap-2",
                if !is_ended {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Lg,
                        aria_pressed: mute_pressed,
                        disabled: !is_live,
                        onclick: move |_| on_toggle_mute.call(()),
                        Swap { swap_key: mute_label,
                            if is_muted {
                                MicOffIcon {}
                            }
                            if !is_muted {
                                MicIcon {}
                            }
                        }
                        "{mute_label}"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Destructive,
                        size: ButtonSize::Lg,
                        disabled: !is_live,
                        onclick: move |_| on_end.call(()),
                        class: end_class,
                        PhoneOffIcon {}
                        "End call"
                    }
                }
                if is_ended {
                    {footer}
                }
            }
        }
    }
}
