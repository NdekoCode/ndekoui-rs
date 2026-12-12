use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::icons::{PauseIcon, PlayIcon, RotateCcwIcon};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::{ClockGateContext, use_now};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::media_clock::{format_clock, spoken_clock_of};
use crate::components::lib::speech_envelope::noise_at;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

/// The speeds the speed key steps through.
const RATES: [f64; 3] = [1.0, 1.5, 2.0];

const SEEK_STEP_MS: f64 = 5000.0;

const MAX_DOTS: f64 = 5.0;

/// How often a running playback reads the time again: about a frame.
const FRAME_MS: u64 = 16;

const NOTE_LABEL: &str = "Voice reply from the assistant";

const NOTE_TEXT: &str = "Hi Jonas, the revised quote from Brightmoor came in this morning. The new rates are about eight percent lower, and they can ship the October order by Friday. I would say we accept, but let us ask for the credit first.";

const NOTE_DURATION: f64 = 21_000.0;

const LEAD_IN_MS: f64 = 400.0;

const TAIL_MS: f64 = 600.0;

const COLUMN_COUNT: usize = 42;

/// The last word of the first sentence: the note opens paused there, part
/// of the way through.
const START_WORD: usize = 10;

/// How long the demonstration listens at normal speed before it steps to
/// 1.5x.
const NORMAL_SPEED_MS: f64 = 4200.0;

const FAST_RATE: f64 = 1.5;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const FIRST_PRESS_MS: f64 = 1400.0;

const END_HOLD_MS: f64 = 700.0;

const LOOP_AFTER_MS: f64 = 2600.0;

const ROOT: &str = "flex w-full max-w-[26rem] flex-col gap-2";

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SLIDER: &str = "focus-visible:ring-ring/25 -mx-1 cursor-pointer touch-none rounded-md px-1 outline-none select-none focus-visible:ring-[3px]";

const WAVE: &str = "flex h-9 items-center justify-between";

const COLUMN: &str = "group/column flex w-[3px] flex-col items-center justify-center gap-[3px]";

const DOT: &str = "bg-foreground/20 group-data-[inked=true]/column:bg-primary size-[3px] rounded-full transition-colors duration-150";

const CLOCK: &str = "text-muted-foreground text-xs tabular-nums";

const TRANSCRIPT: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] relative max-h-24 overflow-y-auto rounded-lg px-3 py-2 text-[13px] leading-6";

const WORD: &str = "-mx-0.5 cursor-pointer rounded-[3px] px-0.5 transition-colors duration-150";

const CURRENT_WORD: &str = "bg-primary/15 text-foreground dark:bg-primary/25";

const PAST_WORD: &str = "text-foreground hover:bg-foreground/[0.06]";

const FUTURE_WORD: &str = "text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground";

/// A word of the recording, with when it is said.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TimedWord {
    text: &'static str,
    /// Milliseconds from the start of the recording.
    start: f64,
    end: f64,
}

/// What the round key does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlayKey {
    Play,
    Pause,
    Replay,
}

impl PlayKey {
    fn key(self) -> &'static str {
        match self {
            Self::Play => "play",
            Self::Pause => "pause",
            Self::Replay => "replay",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Play => "Play the voice note",
            Self::Pause => "Pause",
            Self::Replay => "Play it again",
        }
    }
}

/// The keys the demonstration shows held down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressKey {
    Play,
    Rate,
}

/// What a key does on the position slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyAction {
    Forward,
    Back,
    Start,
    End,
    Toggle,
}

fn key_action_of(key: &str) -> Option<KeyAction> {
    match key {
        "ArrowRight" | "ArrowUp" => Some(KeyAction::Forward),
        "ArrowLeft" | "ArrowDown" => Some(KeyAction::Back),
        "Home" => Some(KeyAction::Start),
        "End" => Some(KeyAction::End),
        " " => Some(KeyAction::Toggle),
        _ => None,
    }
}

fn rate_of(rate_index: usize) -> f64 {
    let index = rate_index % RATES.len();
    RATES[index]
}

fn next_rate_index_of(rate_index: usize) -> usize {
    let next = rate_index + 1;
    next % RATES.len()
}

fn rate_text_of(rate_index: usize) -> String {
    let rate = rate_of(rate_index);
    format!("{rate}x")
}

fn rate_labels() -> Vec<String> {
    let count = RATES.len();
    (0..count).map(rate_text_of).collect()
}

fn rate_label_of(rate_index: usize) -> String {
    let rate = rate_text_of(rate_index);
    format!("Playback speed {rate}, change it")
}

fn dots_of(level: f64) -> usize {
    let scaled = level * (MAX_DOTS - 1.0);
    let rounded = scaled.round();
    let extra = rounded as usize;
    1 + extra
}

/// The last word that has started: it stays lit through the breath that
/// follows it.
fn word_index_at(words: &[TimedWord], position: f64) -> Option<usize> {
    let mut current = None;
    for (index, word) in words.iter().enumerate() {
        if word.start > position {
            break;
        }
        current = Some(index);
    }
    current
}

fn play_key_of(is_playing: bool, is_ended: bool) -> PlayKey {
    if is_playing {
        return PlayKey::Pause;
    }
    if is_ended {
        return PlayKey::Replay;
    }
    PlayKey::Play
}

fn play_glyph_of(play_key: PlayKey) -> AnyView {
    match play_key {
        PlayKey::Pause => view! { <PauseIcon /> }.into_any(),
        PlayKey::Replay => view! { <RotateCcwIcon /> }.into_any(),
        PlayKey::Play => view! { <PlayIcon /> }.into_any(),
    }
}

fn word_tone_of(index: usize, current: Option<usize>) -> &'static str {
    let Some(current) = current else {
        return FUTURE_WORD;
    };
    if index == current {
        return CURRENT_WORD;
    }
    if index < current {
        return PAST_WORD;
    }
    FUTURE_WORD
}

fn word_class_of(index: usize, current: Option<usize>) -> String {
    let tone = word_tone_of(index, current);
    cn(&[WORD, tone])
}

fn inked_of(position: f64) -> usize {
    let progress = position / NOTE_DURATION;
    let columns = COLUMN_COUNT as f64;
    let inked = progress * columns;
    let rounded = inked.round();
    rounded as usize
}

fn inked_text_of(index: usize, inked: usize) -> String {
    let is_inked = index < inked;
    is_inked.to_string()
}

fn second_of(position: f64) -> u64 {
    let seconds = position / 1000.0;
    let whole = seconds.floor();
    whole as u64
}

fn milliseconds_of(second: u64) -> f64 {
    let seconds = second as f64;
    seconds * 1000.0
}

fn value_text_of(second: u64) -> String {
    let position = milliseconds_of(second);
    let spoken_position = spoken_clock_of(position);
    let spoken_duration = spoken_clock_of(NOTE_DURATION);
    format!("{spoken_position} of {spoken_duration}")
}

fn clock_text_of(second: u64) -> String {
    let position = milliseconds_of(second);
    let position_text = format_clock(position);
    let duration_text = format_clock(NOTE_DURATION);
    format!("{position_text} / {duration_text}")
}

fn clamped(position: f64) -> f64 {
    position.clamp(0.0, NOTE_DURATION)
}

/// Where a replay starts: from the top once the note has ended.
fn play_start_of(is_ended: bool, position: f64) -> f64 {
    if is_ended {
        return 0.0;
    }
    position
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

/// Scrolls the transcript, inside its own region, so the word being said
/// stays in sight.
fn keep_word_in_sight(container: &Element, word_index: usize, should_reduce_motion: bool) {
    let selector = format!("[data-word=\"{word_index}\"]");
    let Ok(Some(word)) = container.query_selector(&selector) else {
        return;
    };
    let Ok(word) = word.dyn_into::<HtmlElement>() else {
        return;
    };
    let top = f64::from(word.offset_top());
    let height = f64::from(word.offset_height());
    let bottom = top + height;
    let scroll_top = f64::from(container.scroll_top());
    let client_height = f64::from(container.client_height());
    let view_bottom = scroll_top + client_height;
    let is_above = top < scroll_top;
    let is_below = bottom > view_bottom;
    let is_hidden = is_above || is_below;
    if !is_hidden {
        return;
    }
    let target = top - client_height / 3.0;
    let behavior = scroll_behavior_of(should_reduce_motion);
    let options = ScrollToOptions::new();
    options.set_top(target);
    options.set_behavior(behavior);
    container.scroll_to_with_scroll_to_options(&options);
}

fn current_element_of(event: &ev::PointerEvent) -> Option<Element> {
    let target = event.current_target()?;
    target.dyn_into::<Element>().ok()
}

fn position_from_pointer(element: &Element, event: &ev::PointerEvent) -> f64 {
    let rect = element.get_bounding_client_rect();
    let pointer_x = f64::from(event.client_x());
    let offset = pointer_x - rect.left();
    let progress = offset / rect.width();
    progress * NOTE_DURATION
}

fn is_gate_open(gate: Option<ClockGateContext>) -> bool {
    let Some(ClockGateContext(is_open)) = gate else {
        return true;
    };
    is_open.get()
}

/// Breaths after full stops and commas.
fn pause_after(word: &str) -> f64 {
    let ends_sentence = word.ends_with(['.', '!', '?']);
    if ends_sentence {
        return 0.55;
    }
    let ends_clause = word.ends_with([',', ';', ':']);
    if ends_clause {
        return 0.3;
    }
    0.06
}

fn spoken_length_of(word: &str) -> f64 {
    let letters = word.len() as f64;
    0.16 + letters * 0.045
}

/// Word timings spread over the recording by word length, with breaths
/// after commas and full stops.
fn timed_words_of(text: &'static str, duration: f64) -> Vec<TimedWord> {
    let words: Vec<&'static str> = text.split(' ').collect();
    let mut total = 0.0;
    for word in &words {
        let length = spoken_length_of(word);
        let pause = pause_after(word);
        total += length + pause;
    }
    let room = duration - LEAD_IN_MS - TAIL_MS;
    let scale = room / total;
    let mut timed = Vec::new();
    let mut cursor = LEAD_IN_MS;
    for word in words {
        let spoken = spoken_length_of(word) * scale;
        let breath = pause_after(word) * scale;
        let end = cursor + spoken;
        timed.push(TimedWord {
            text: word,
            start: cursor,
            end,
        });
        cursor += spoken + breath;
    }
    timed
}

fn is_said_at(word: &TimedWord, time: f64) -> bool {
    let has_started = word.start <= time;
    let has_ended = time > word.end;
    has_started && !has_ended
}

fn is_speaking_at(words: &[TimedWord], time: f64) -> bool {
    words.iter().any(|word| is_said_at(word, time))
}

/// One level between 0 and 1 per column of dots.
fn levels_of(words: &[TimedWord]) -> Vec<f64> {
    let columns = COLUMN_COUNT as f64;
    let mut levels = Vec::new();
    for column in 0..COLUMN_COUNT {
        let index = column as f64;
        let middle = (index + 0.5) / columns;
        let time = middle * NOTE_DURATION;
        if !is_speaking_at(words, time) {
            levels.push(0.0);
            continue;
        }
        let grain = noise_at(index, 3.7);
        let level = 0.3 + grain * 0.7;
        levels.push(level);
    }
    levels
}

fn note_words() -> Vec<TimedWord> {
    timed_words_of(NOTE_TEXT, NOTE_DURATION)
}

fn start_position_of(words: &[TimedWord]) -> f64 {
    let start_word = words.get(START_WORD);
    start_word.map_or(0.0, |word| word.end)
}

fn fast_play_ms_of(start_position: f64) -> f64 {
    let played_ms = NORMAL_SPEED_MS + PRESS_LEAD;
    let left_ms = NOTE_DURATION - start_position - played_ms;
    left_ms / FAST_RATE
}

fn write_if_changed<T>(signal: RwSignal<T>, value: T)
where
    T: PartialEq + Send + Sync + 'static,
{
    let is_same = signal.with_untracked(|current| *current == value);
    if is_same {
        return;
    }
    signal.set(value);
}

/// The position of the simulated playback: where it stood when it last
/// started or stopped, and since when it runs.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PlaybackClock {
    position: f64,
    started_at: Option<f64>,
}

/// The simulated playback of the note, and what it shows: the inked
/// columns, the second on the clock and the word being said.
#[derive(Clone, Copy)]
struct Playback {
    words: StoredValue<Vec<TimedWord>>,
    clock: StoredValue<PlaybackClock>,
    is_playing: RwSignal<bool>,
    is_ended: RwSignal<bool>,
    rate_index: RwSignal<usize>,
    announcement: RwSignal<String>,
    inked: RwSignal<usize>,
    second: RwSignal<u64>,
    word_index: RwSignal<Option<usize>>,
}

impl Playback {
    /// A note standing paused at `default_position`, in milliseconds.
    fn new(words: Vec<TimedWord>, default_position: f64) -> Self {
        let start_position = clamped(default_position);
        let start_word = word_index_at(&words, start_position);
        let start_inked = inked_of(start_position);
        let start_second = second_of(start_position);
        let clock = PlaybackClock {
            position: start_position,
            started_at: None,
        };
        Self {
            words: StoredValue::new(words),
            clock: StoredValue::new(clock),
            is_playing: RwSignal::new(false),
            is_ended: RwSignal::new(false),
            rate_index: RwSignal::new(0),
            announcement: RwSignal::new(String::new()),
            inked: RwSignal::new(start_inked),
            second: RwSignal::new(start_second),
            word_index: RwSignal::new(start_word),
        }
    }

    fn position_at(&self, now: f64) -> f64 {
        let saved = self.clock.get_value();
        let Some(started_at) = saved.started_at else {
            return saved.position;
        };
        let elapsed = now - started_at;
        let rate_index = self.rate_index.get_untracked();
        let travelled = elapsed * rate_of(rate_index);
        let position = saved.position + travelled;
        clamped(position)
    }

    fn position_now(&self) -> f64 {
        let now = now_ms();
        self.position_at(now)
    }

    fn hold_at(&self, position: f64) {
        let clock = PlaybackClock {
            position,
            started_at: None,
        };
        self.clock.set_value(clock);
    }

    fn run_from(&self, position: f64) {
        let started_at = Some(now_ms());
        let clock = PlaybackClock {
            position,
            started_at,
        };
        self.clock.set_value(clock);
    }

    /// Moves the playback without starting or stopping it.
    fn move_to(&self, position: f64) {
        let saved = self.clock.get_value();
        let is_moving = saved.started_at.is_some();
        if is_moving {
            self.run_from(position);
            return;
        }
        self.hold_at(position);
    }

    /// Writes what a frame changes: the inked columns, the second and the
    /// word being said.
    fn paint(&self, position: f64) {
        let inked = inked_of(position);
        write_if_changed(self.inked, inked);
        let second = second_of(position);
        write_if_changed(self.second, second);
        let word = self
            .words
            .with_value(|words| word_index_at(words, position));
        write_if_changed(self.word_index, word);
    }

    fn finish(&self) {
        self.hold_at(NOTE_DURATION);
        self.paint(NOTE_DURATION);
        self.is_playing.set(false);
        self.is_ended.set(true);
        self.announcement.set("The voice note ended".to_string());
    }

    /// A frame of a running playback; a held one has nothing to draw.
    fn on_frame(&self, now: f64) {
        let saved = self.clock.get_value();
        let is_moving = saved.started_at.is_some();
        if !is_moving {
            return;
        }
        let position = self.position_at(now);
        self.paint(position);
        let is_at_end = position >= NOTE_DURATION;
        if is_at_end {
            self.finish();
        }
    }

    /// Off screen the playback holds its place: it is a clock like any
    /// other of the piece.
    fn follow_running(&self, is_running: bool) {
        if is_running {
            let saved = self.clock.get_value();
            self.run_from(saved.position);
            return;
        }
        let position = self.position_now();
        self.hold_at(position);
    }

    fn play(&self) {
        let is_ended = self.is_ended.get_untracked();
        let current = self.position_now();
        let position = play_start_of(is_ended, current);
        self.hold_at(position);
        self.is_ended.set(false);
        self.is_playing.set(true);
        self.announcement.set("Playing".to_string());
    }

    fn pause(&self) {
        let position = self.position_now();
        self.hold_at(position);
        self.paint(position);
        self.is_playing.set(false);
        let spoken_position = spoken_clock_of(position);
        let announcement = format!("Paused at {spoken_position}");
        self.announcement.set(announcement);
    }

    /// Plays or pauses, as the round key does.
    fn toggle_play(&self) {
        let is_playing = self.is_playing.get_untracked();
        if is_playing {
            self.pause();
            return;
        }
        self.play();
    }

    fn seek_to(&self, position: f64) {
        let bounded = clamped(position);
        self.move_to(bounded);
        self.paint(bounded);
        let is_before_end = bounded < NOTE_DURATION;
        if is_before_end {
            self.is_ended.set(false);
        }
    }

    fn seek_by(&self, step: f64) {
        let current = self.position_now();
        let position = current + step;
        self.seek_to(position);
    }

    /// Steps to the next speed, as the speed key does.
    fn change_rate(&self) {
        let position = self.position_now();
        let rate_index = self.rate_index.get_untracked();
        let next = next_rate_index_of(rate_index);
        self.move_to(position);
        self.rate_index.set(next);
        let rate_text = rate_text_of(next);
        let announcement = format!("Speed {rate_text}");
        self.announcement.set(announcement);
    }

    /// Back to a position in milliseconds, paused, at normal speed.
    fn reset(&self, position: f64) {
        let bounded = clamped(position);
        self.hold_at(bounded);
        self.rate_index.set(0);
        self.paint(bounded);
        self.is_playing.set(false);
        self.is_ended.set(false);
        self.announcement.set(String::new());
    }

    fn run_key(&self, action: KeyAction) {
        match action {
            KeyAction::Forward => self.seek_by(SEEK_STEP_MS),
            KeyAction::Back => self.seek_by(-SEEK_STEP_MS),
            KeyAction::Start => self.seek_to(0.0),
            KeyAction::End => self.seek_to(NOTE_DURATION),
            KeyAction::Toggle => self.toggle_play(),
        }
    }
}

/// The dots of the recording, each column inked once the playback passed
/// it.
#[component]
fn Wave(levels: Vec<f64>, inked: RwSignal<usize>) -> impl IntoView {
    let columns = levels
        .into_iter()
        .enumerate()
        .map(|(index, level)| {
            let is_inked = move || inked_text_of(index, inked.get());
            let count = dots_of(level);
            let dots = (0..count)
                .map(|_| view! { <span class=DOT></span> })
                .collect_view();
            view! {
                <span data-inked=is_inked class=COLUMN>
                    {dots}
                </span>
            }
        })
        .collect_view();
    view! {
        <div aria-hidden="true" class=WAVE>
            {columns}
        </div>
    }
}

/// The seconds tick in here, and nothing around it draws again.
#[component]
fn PositionClock(second: RwSignal<u64>) -> impl IntoView {
    let text = move || clock_text_of(second.get());
    view! {
        <p class=CLOCK>
            <span aria-hidden="true">{text}</span>
        </p>
    }
}

/// The word being said changes in here, and the lines scroll inside their
/// own region to keep it in sight.
#[component]
fn Transcript(playback: Playback) -> impl IntoView {
    let container_ref = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let word_index = playback.word_index.get();
        let is_still = should_reduce_motion.get();
        let Some(container) = container_ref.get() else {
            return;
        };
        let Some(word_index) = word_index else {
            return;
        };
        keep_word_in_sight(&container, word_index, is_still);
    });
    let words = playback.words.get_value();
    let rows = words
        .into_iter()
        .enumerate()
        .map(|(index, word)| {
            let classes = move || word_class_of(index, playback.word_index.get());
            let start = word.start;
            let seek = move |_| playback.seek_to(start);
            view! {
                <span>
                    <span data-word=index on:click=seek class=classes>
                        {word.text}
                    </span>
                    " "
                </span>
            }
        })
        .collect_view();
    view! {
        <div node_ref=container_ref class=TRANSCRIPT>
            {rows}
        </div>
    }
}

/// A voice note: the round key, the dots of the recording as a position
/// slider, the clock, the speed key and the transcript, which lights the
/// word being said.
#[component]
fn VoiceNote(
    label: &'static str,
    playback: Playback,
    levels: Vec<f64>,
    #[prop(into)] pressed: Signal<Option<PressKey>>,
    /// A demonstration drives the note: nothing is read aloud.
    #[prop(into)]
    is_demonstrated: Signal<bool>,
) -> impl IntoView {
    let gate = use_context::<ClockGateContext>();
    let is_running = Memo::new(move |_| {
        let is_playing = playback.is_playing.get();
        let is_on_screen = is_gate_open(gate);
        is_playing && is_on_screen
    });
    let now = use_now(FRAME_MS, is_running);
    // Effects run after mount, and never on the server.
    Effect::new(move |was_running: Option<bool>| {
        let running = is_running.get();
        let was = was_running.unwrap_or(false);
        if running != was {
            playback.follow_running(running);
        }
        running
    });
    Effect::new(move |_| {
        now.track();
        let running = is_running.get_untracked();
        if !running {
            return;
        }
        let time = now_ms();
        playback.on_frame(time);
    });
    let is_scrubbing = StoredValue::new(false);
    let play_key = Signal::derive(move || {
        let is_playing = playback.is_playing.get();
        let is_ended = playback.is_ended.get();
        play_key_of(is_playing, is_ended)
    });
    let play_key_text = Signal::derive(move || play_key.get().key().to_string());
    let play_label = move || play_key.get().label();
    let play_glyph = move || play_glyph_of(play_key.get());
    let play_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(PressKey::Play);
        pressed_solid_of(is_pressed).to_string()
    });
    let rate_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(PressKey::Rate);
        cn(&["w-14 tabular-nums", pressed_quiet_of(is_pressed)])
    });
    let rate_text = Signal::derive(move || rate_text_of(playback.rate_index.get()));
    let rate_value = Signal::derive(move || rate_of(playback.rate_index.get()));
    let rate_label = move || rate_label_of(playback.rate_index.get());
    let value_now = move || playback.second.get();
    let value_text = move || value_text_of(playback.second.get());
    let duration_seconds = second_of(NOTE_DURATION);
    let message = Signal::derive(move || {
        let announcement = playback.announcement.get();
        let is_quiet = is_demonstrated.get();
        spoken_unless(is_quiet, &announcement).to_string()
    });
    let start_scrub = move |event: ev::PointerEvent| {
        let is_main_button = event.button() == 0;
        if !is_main_button {
            return;
        }
        let Some(element) = current_element_of(&event) else {
            return;
        };
        let _ = element.set_pointer_capture(event.pointer_id());
        is_scrubbing.set_value(true);
        let position = position_from_pointer(&element, &event);
        playback.seek_to(position);
    };
    let move_scrub = move |event: ev::PointerEvent| {
        if !is_scrubbing.get_value() {
            return;
        }
        let Some(element) = current_element_of(&event) else {
            return;
        };
        let position = position_from_pointer(&element, &event);
        playback.seek_to(position);
    };
    let end_scrub = move |_: ev::PointerEvent| is_scrubbing.set_value(false);
    let seek_from_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let Some(action) = key_action_of(&key) else {
            return;
        };
        event.prevent_default();
        playback.run_key(action);
    };
    view! {
        <section aria-label=label class="flex flex-col gap-3">
            <div class="flex items-center gap-3">
                <Button
                    size=ButtonSize::IconLg
                    attr:aria-label=play_label
                    on_click=move |_| playback.toggle_play()
                    class=play_class
                >
                    <Swap swap_key=play_key_text>{play_glyph}</Swap>
                </Button>
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <div
                        role="slider"
                        tabindex="0"
                        aria-label="Position"
                        aria-valuemin="0"
                        aria-valuemax=duration_seconds
                        aria-valuenow=value_now
                        aria-valuetext=value_text
                        on:keydown=seek_from_keys
                        on:pointerdown=start_scrub
                        on:pointermove=move_scrub
                        on:pointerup=end_scrub
                        on:pointercancel=end_scrub
                        class=SLIDER
                    >
                        <Wave levels=levels inked=playback.inked />
                    </div>
                    <PositionClock second=playback.second />
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:aria-label=rate_label
                    on_click=move |_| playback.change_rate()
                    class=rate_class
                >
                    <WordRoll text=rate_text labels=rate_labels() value=rate_value />
                </Button>
            </div>
            <Transcript playback=playback />
            <LiveRegion message=message />
        </section>
    }
}

/// A voice reply played back on a simulated clock: the dots ink as it
/// plays, the clock and the lit word follow, the dots scrub, the arrow keys
/// seek and the speed key steps through 1x, 1.5x and 2x. On screen it
/// plays a short demonstration until a person takes over.
#[component]
pub fn Voice02() -> impl IntoView {
    let words = note_words();
    let levels = levels_of(&words);
    let start_position = start_position_of(&words);
    let playback = Playback::new(words, start_position);
    let (pressed, press) = use_press::<PressKey>();
    let fast_play_ms = fast_play_ms_of(start_position);
    let last_hold_ms = fast_play_ms + END_HOLD_MS;
    let steps = vec![
        AutoplayStep::new(FIRST_PRESS_MS, move || press.run(PressKey::Play)),
        AutoplayStep::new(PRESS_LEAD, move || playback.toggle_play()),
        AutoplayStep::new(NORMAL_SPEED_MS, move || press.run(PressKey::Rate)),
        AutoplayStep::new(PRESS_LEAD, move || playback.change_rate()),
        AutoplayStep::new(last_hold_ms, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || playback.reset(start_position));
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    view! {
        <div node_ref=autoplay.node_ref class=ROOT>
            <ClockGate is_active=autoplay.is_in_view>
                <div class=CARD>
                    <p class="text-muted-foreground mb-3 text-xs">{NOTE_LABEL}</p>
                    <VoiceNote
                        label=NOTE_LABEL
                        playback=playback
                        levels=levels
                        pressed=pressed
                        is_demonstrated=autoplay.is_autoplaying
                    />
                </div>
                <p class="text-muted-foreground px-1 text-[11px]">
                    "Illustrative recording: the playback is simulated by a clock"
                </p>
            </ClockGate>
        </div>
    }
}
