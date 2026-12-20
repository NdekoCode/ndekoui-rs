use std::cell::Cell;
use std::rc::Rc;

use leptos::html::Span;
use leptos::prelude::*;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{AudioLinesIcon, MicIcon, MicOffIcon, PhoneOffIcon};
use ndekoui_leptos::motion::{
    PresenceList, PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::media_clock::{format_clock, spoken_clock_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::speech_envelope::speech_level_at;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::use_live_now;

use super::data::{CALL_TITLE, Speaker, TranscriptLine};
use super::item_in;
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

fn mode_glyph_of(mode: DiscMode) -> AnyView {
    match mode {
        DiscMode::Speaking => view! { <AudioLinesIcon class="size-7" /> }.into_any(),
        DiscMode::Muted => view! { <MicOffIcon class="size-7" /> }.into_any(),
        DiscMode::Ended => view! { <PhoneOffIcon class="size-7" /> }.into_any(),
        DiscMode::Connecting => view! { <MicIcon class="size-7" /> }.into_any(),
        DiscMode::Listening => view! { <MicIcon class="size-7" /> }.into_any(),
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

/// The page's steady clock, `performance.now()`, in milliseconds.
fn page_time_ms() -> f64 {
    let performance = window().performance();
    performance.map_or(0.0, |clock| clock.now())
}

fn scale_of(level: f64, reach: f64) -> String {
    let scale = 1.0 + level * reach;
    format!("scale({scale})")
}

fn set_transform(element: &HtmlElement, transform: &str) {
    let style = element.style();
    let _ = style.set_property("transform", transform);
}

/// The disc while it breathes: its two halos, the mode it follows, when it
/// started, the level it eased to, and the frame it waits for.
#[derive(Clone)]
struct Breath {
    halo: NodeRef<Span>,
    outer: NodeRef<Span>,
    mode: Signal<DiscMode>,
    started_at: f64,
    level: Rc<Cell<f64>>,
    frame: StoredValue<Option<AnimationFrameRequestHandle>>,
}

impl Breath {
    /// Draws on the page's next frame.
    fn request_frame(self) {
        let frame = self.frame;
        let requested = request_animation_frame_with_handle(move || self.draw());
        frame.try_set_value(requested.ok());
    }

    fn draw(self) {
        let Some(halo) = self.halo.get_untracked() else {
            return;
        };
        let Some(outer) = self.outer.get_untracked() else {
            return;
        };
        let elapsed = page_time_ms() - self.started_at;
        let voice = speech_level_at(elapsed, VOICE_SEED);
        let mode = self.mode.get_untracked();
        let intensity = intensity_of(mode);
        let target = voice * intensity;
        let level = self.level.get();
        let gap = target - level;
        let next = level + gap * LEVEL_EASING;
        self.level.set(next);
        let halo_transform = scale_of(next, HALO_REACH);
        set_transform(&halo, &halo_transform);
        let outer_transform = scale_of(next, OUTER_REACH);
        set_transform(&outer, &outer_transform);
        self.request_frame();
    }
}

/// Stops waiting for the frame the disc asked for and lets the halos rest.
fn stop_breathing(
    frame: StoredValue<Option<AnimationFrameRequestHandle>>,
    halo: NodeRef<Span>,
    outer: NodeRef<Span>,
) {
    let requested = frame.try_update_value(Option::take).flatten();
    if let Some(handle) = requested {
        handle.cancel();
    }
    for node in [halo, outer] {
        let element = node.try_get_untracked().flatten();
        if let Some(element) = element {
            set_transform(&element, "");
        }
    }
}

/// A disc whose two halos breathe with the voice while `is_active`. The
/// level is written to the halos on each frame, so nothing else draws
/// again; with reduced motion they hold still.
#[component]
fn VoiceDisc(
    #[prop(into)] mode: Signal<DiscMode>,
    #[prop(into)] is_active: Signal<bool>,
) -> impl IntoView {
    let halo = NodeRef::<Span>::new();
    let outer = NodeRef::<Span>::new();
    let frame = StoredValue::new(None::<AnimationFrameRequestHandle>);
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_drawing = is_active.get();
        let should_reduce = should_reduce_motion.get();
        let should_draw = is_drawing && !should_reduce;
        if !should_draw {
            return;
        }
        let has_halo = halo.get_untracked().is_some();
        let has_outer = outer.get_untracked().is_some();
        let has_halos = has_halo && has_outer;
        if !has_halos {
            return;
        }
        let breath = Breath {
            halo,
            outer,
            mode,
            started_at: page_time_ms(),
            level: Rc::new(Cell::new(0.0)),
            frame,
        };
        breath.request_frame();
        on_cleanup(move || stop_breathing(frame, halo, outer));
    });
    let mode_key = Signal::derive(move || word_of(mode.get()).to_string());
    let core_class = move || cn(&[CORE, core_tone_of(mode.get())]);

    view! {
        <div class="relative flex size-32 shrink-0 items-center justify-center @3xl:size-40">
            <span
                node_ref=outer
                aria-hidden="true"
                class="bg-primary/[0.07] absolute inset-4 rounded-full"
            ></span>
            <span
                node_ref=halo
                aria-hidden="true"
                class="bg-primary/[0.12] absolute inset-7 rounded-full"
            ></span>
            <span class=core_class>
                <Swap swap_key=mode_key>{mode_glyph_of(mode.get_untracked())}</Swap>
            </span>
        </div>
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
    #[prop(into)] started_at: Signal<Option<f64>>,
    #[prop(into)] ended_at: Signal<Option<f64>>,
) -> impl IntoView {
    let is_running = Signal::derive(move || {
        let has_started = started_at.get().is_some();
        let has_ended = ended_at.get().is_some();
        has_started && !has_ended
    });
    let now = use_live_now(1000, is_running);
    let elapsed = Memo::new(move |_| elapsed_of_call(started_at.get(), ended_at.get(), now.get()));
    let shown = move || format_clock(elapsed.get());
    let spoken = move || spoken_clock_of(elapsed.get());

    view! {
        <span class="text-muted-foreground inline-block w-10 text-center text-[13px] tabular-nums">
            <span aria-hidden="true">{shown}</span>
            <span class="sr-only">{spoken}</span>
        </span>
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
fn TranscriptRow(
    fallback: ShownLine,
    list: PresenceList<&'static str, ShownLine>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let line = fallback.line;
    let is_latest = Memo::new(move |_| {
        let item = item_in(&list, &line.id);
        let current = item.unwrap_or(fallback);
        current.is_latest
    });
    let text_class = move || cn(&[LINE_TEXT, line_tone_of(is_latest.get())]);

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <p class=text_class>
                <span class="text-muted-foreground">{speaker_word_of(line.speaker)}</span>
                " "
                {line.text}
            </p>
        </li>
    }
}

/// The last lines said, the newest at the bottom.
#[component]
fn Transcript(#[prop(into)] lines: Signal<&'static [TranscriptLine]>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let recent = Signal::derive(move || recent_lines_of(lines.get()));
    let list = use_presence_list(recent, key_of_line, PresenceMode::Sync);
    let is_empty = move || lines.get().is_empty();

    view! {
        <div class="flex h-36 w-full flex-col justify-end overflow-hidden">
            <Show when=is_empty>
                <p class="text-muted-foreground m-auto text-center text-[13px]">
                    "What is said shows up here"
                </p>
            </Show>
            <ol aria-label="Transcript" class="flex flex-col">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <TranscriptRow
                        fallback=row.item
                        list=list
                        presence=row.presence
                        motion=row_motion
                    />
                </For>
            </ol>
        </div>
    }
}

fn mute_label_of(is_muted: bool) -> &'static str {
    if is_muted {
        return "Unmute";
    }
    "Mute"
}

fn mute_glyph_of(is_muted: bool) -> AnyView {
    if is_muted {
        return view! { <MicOffIcon /> }.into_any();
    }
    view! { <MicIcon /> }.into_any()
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
    #[prop(into)] status: Signal<CallStatus>,
    #[prop(into)] mode: Signal<DiscMode>,
    #[prop(into)] is_muted: Signal<bool>,
    #[prop(into)] lines: Signal<&'static [TranscriptLine]>,
    #[prop(into)] started_at: Signal<Option<f64>>,
    #[prop(into)] ended_at: Signal<Option<f64>>,
    /// False while the block is off screen: the disc stops drawing.
    #[prop(into)]
    is_active: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_toggle_mute: Callback<()>,
    on_end: Callback<()>,
    #[prop(into)] footer: ViewFn,
) -> impl IntoView {
    let is_live = Signal::derive(move || status.get() == CallStatus::Live);
    let is_ended = Signal::derive(move || status.get() == CallStatus::Ended);
    let is_waiting = Signal::derive(move || !is_live.get());
    let is_disc_active = Signal::derive(move || {
        let is_shown = is_active.get();
        let is_talking = is_live.get();
        is_shown && is_talking
    });
    let mode_word = Signal::derive(move || word_of(mode.get()).to_string());
    let mute_label = Signal::derive(move || mute_label_of(is_muted.get()).to_string());
    let mute_pressed = Signal::derive(move || is_muted.get().to_string());
    let end_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("end");
        pressed_destructive_of(is_pressed).to_string()
    });

    view! {
        <section aria-label="Call" class=PANEL>
            <div class="flex w-full items-center justify-between gap-3">
                <h2 class="min-w-0 truncate text-sm font-medium">{CALL_TITLE}</h2>
                <CallClock started_at=started_at ended_at=ended_at />
            </div>
            <VoiceDisc mode=mode is_active=is_disc_active />
            <Swap swap_key=mode_word class="text-[13px] font-medium">
                {word_of(mode.get_untracked())}
            </Swap>
            <Transcript lines=lines />
            <div class="flex h-9 items-center gap-2">
                <Show when=move || !is_ended.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Lg
                        attr:aria-pressed=mute_pressed
                        disabled=is_waiting
                        on_click=move |_| on_toggle_mute.run(())
                    >
                        <Swap swap_key=mute_label>{mute_glyph_of(is_muted.get_untracked())}</Swap>
                        {mute_label}
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Destructive
                        size=ButtonSize::Lg
                        disabled=is_waiting
                        on_click=move |_| on_end.run(())
                        class=end_class
                    >
                        <PhoneOffIcon />
                        "End call"
                    </Button>
                </Show>
                <Show when=move || is_ended.get()>{footer.run()}</Show>
            </div>
        </section>
    }
}
