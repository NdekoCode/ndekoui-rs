use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon, RotateCcwIcon};
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

/// Where the script takes the mark of the note it follows.
const MARK_SLOT: &str = "__MARK__";

/// What tells the script the note goes away.
const CLOSE: &str = "close";

/// Follows the note in the page, where Dioxus desktop and mobile cannot
/// reach from Rust: a press on the dots captures the pointer and sends the
/// share of their width it stands at, as it moves; each word index it
/// receives scrolls the transcript, inside its own region, to keep that
/// word in sight.
const NOTE_SCRIPT: &str = r#"
await new Promise(requestAnimationFrame);
const note = document.querySelector(`[data-ndekoui-voice-note="__MARK__"]`);
if (!note) {
  return;
}
const slider = note.querySelector('[role="slider"]');
const transcript = note.querySelector(".overflow-y-auto");
if (!slider || !transcript) {
  return;
}
const ending = new AbortController();
const listening = { signal: ending.signal };
let isScrubbing = false;
function shareOf(event) {
  const rect = slider.getBoundingClientRect();
  const offset = event.clientX - rect.left;
  return offset / rect.width;
}
function startScrub(event) {
  if (event.button !== 0) {
    return;
  }
  slider.setPointerCapture(event.pointerId);
  isScrubbing = true;
  dioxus.send(shareOf(event));
}
function moveScrub(event) {
  if (!isScrubbing) {
    return;
  }
  dioxus.send(shareOf(event));
}
function endScrub() {
  isScrubbing = false;
}
slider.addEventListener("pointerdown", startScrub, listening);
slider.addEventListener("pointermove", moveScrub, listening);
slider.addEventListener("pointerup", endScrub, listening);
slider.addEventListener("pointercancel", endScrub, listening);
function keepInSight([index, isSmooth]) {
  const word = transcript.querySelector(`[data-word="${index}"]`);
  if (!word) {
    return;
  }
  const top = word.offsetTop;
  const bottom = top + word.offsetHeight;
  const viewBottom = transcript.scrollTop + transcript.clientHeight;
  const isAbove = top < transcript.scrollTop;
  const isBelow = bottom > viewBottom;
  if (!isAbove && !isBelow) {
    return;
  }
  const target = top - transcript.clientHeight / 3;
  const behavior = isSmooth ? "smooth" : "auto";
  transcript.scrollTo({ top: target, behavior });
}
while (true) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  keepInSight(message);
}
ending.abort();
"#;

/// The number of the next note followed.
static NEXT_NOTE: AtomicU64 = AtomicU64::new(0);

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

fn key_action_of(key: &Key) -> Option<KeyAction> {
    match key {
        Key::ArrowRight | Key::ArrowUp => Some(KeyAction::Forward),
        Key::ArrowLeft | Key::ArrowDown => Some(KeyAction::Back),
        Key::Home => Some(KeyAction::Start),
        Key::End => Some(KeyAction::End),
        Key::Character(text) if text == " " => Some(KeyAction::Toggle),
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

fn play_glyph_of(play_key: PlayKey) -> Element {
    match play_key {
        PlayKey::Pause => rsx! {
            PauseIcon {}
        },
        PlayKey::Replay => rsx! {
            RotateCcwIcon {}
        },
        PlayKey::Play => rsx! {
            PlayIcon {}
        },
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

fn is_gate_open(gate: Option<ClockGateContext>) -> bool {
    let Some(ClockGateContext(is_open)) = gate else {
        return true;
    };
    is_open()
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

fn write_if_changed<T: PartialEq + 'static>(signal: Signal<T>, value: T) {
    let is_same = *signal.peek() == value;
    if is_same {
        return;
    }
    let mut written = signal;
    written.set(value);
}

fn next_note_number() -> u64 {
    NEXT_NOTE.fetch_add(1, Ordering::Relaxed)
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
#[derive(Clone, Copy, PartialEq)]
struct Playback {
    words: CopyValue<Vec<TimedWord>>,
    clock: CopyValue<PlaybackClock>,
    is_playing: Signal<bool>,
    is_ended: Signal<bool>,
    rate_index: Signal<usize>,
    announcement: Signal<String>,
    inked: Signal<usize>,
    second: Signal<u64>,
    word_index: Signal<Option<usize>>,
}

impl Playback {
    fn position_at(self, now: f64) -> f64 {
        let saved = *self.clock.peek();
        let Some(started_at) = saved.started_at else {
            return saved.position;
        };
        let elapsed = now - started_at;
        let rate_index = *self.rate_index.peek();
        let travelled = elapsed * rate_of(rate_index);
        let position = saved.position + travelled;
        clamped(position)
    }

    fn position_now(self) -> f64 {
        let now = now_ms();
        self.position_at(now)
    }

    fn hold_at(mut self, position: f64) {
        let clock = PlaybackClock {
            position,
            started_at: None,
        };
        self.clock.set(clock);
    }

    fn run_from(mut self, position: f64) {
        let started_at = Some(now_ms());
        let clock = PlaybackClock {
            position,
            started_at,
        };
        self.clock.set(clock);
    }

    /// Moves the playback without starting or stopping it.
    fn move_to(self, position: f64) {
        let saved = *self.clock.peek();
        let is_moving = saved.started_at.is_some();
        if is_moving {
            self.run_from(position);
            return;
        }
        self.hold_at(position);
    }

    /// Writes what a frame changes: the inked columns, the second and the
    /// word being said.
    fn paint(self, position: f64) {
        let inked = inked_of(position);
        write_if_changed(self.inked, inked);
        let second = second_of(position);
        write_if_changed(self.second, second);
        let words = self.words.peek();
        let word = word_index_at(&words, position);
        write_if_changed(self.word_index, word);
    }

    fn finish(mut self) {
        self.hold_at(NOTE_DURATION);
        self.paint(NOTE_DURATION);
        self.is_playing.set(false);
        self.is_ended.set(true);
        self.announcement.set("The voice note ended".to_string());
    }

    /// A frame of a running playback; a held one has nothing to draw.
    fn on_frame(self, now: f64) {
        let saved = *self.clock.peek();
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
    fn follow_running(self, is_running: bool) {
        if is_running {
            let saved = *self.clock.peek();
            self.run_from(saved.position);
            return;
        }
        let position = self.position_now();
        self.hold_at(position);
    }

    fn play(mut self) {
        let is_ended = *self.is_ended.peek();
        let current = self.position_now();
        let position = play_start_of(is_ended, current);
        self.hold_at(position);
        self.is_ended.set(false);
        self.is_playing.set(true);
        self.announcement.set("Playing".to_string());
    }

    fn pause(mut self) {
        let position = self.position_now();
        self.hold_at(position);
        self.paint(position);
        self.is_playing.set(false);
        let spoken_position = spoken_clock_of(position);
        let announcement = format!("Paused at {spoken_position}");
        self.announcement.set(announcement);
    }

    /// Plays or pauses, as the round key does.
    fn toggle_play(self) {
        let is_playing = *self.is_playing.peek();
        if is_playing {
            self.pause();
            return;
        }
        self.play();
    }

    fn seek_to(mut self, position: f64) {
        let bounded = clamped(position);
        self.move_to(bounded);
        self.paint(bounded);
        let is_before_end = bounded < NOTE_DURATION;
        if is_before_end {
            self.is_ended.set(false);
        }
    }

    fn seek_by(self, step: f64) {
        let current = self.position_now();
        let position = current + step;
        self.seek_to(position);
    }

    /// Seeks to the share of the dots' width a pointer stands at.
    fn seek_to_share(self, share: f64) {
        let position = share * NOTE_DURATION;
        self.seek_to(position);
    }

    /// Steps to the next speed, as the speed key does.
    fn change_rate(mut self) {
        let position = self.position_now();
        let rate_index = *self.rate_index.peek();
        let next = next_rate_index_of(rate_index);
        self.move_to(position);
        self.rate_index.set(next);
        let rate_text = rate_text_of(next);
        let announcement = format!("Speed {rate_text}");
        self.announcement.set(announcement);
    }

    /// Back to a position in milliseconds, paused, at normal speed.
    fn reset(mut self, position: f64) {
        let bounded = clamped(position);
        self.hold_at(bounded);
        self.rate_index.set(0);
        self.paint(bounded);
        self.is_playing.set(false);
        self.is_ended.set(false);
        self.announcement.set(String::new());
    }

    fn run_key(self, action: KeyAction) {
        match action {
            KeyAction::Forward => self.seek_by(SEEK_STEP_MS),
            KeyAction::Back => self.seek_by(-SEEK_STEP_MS),
            KeyAction::Start => self.seek_to(0.0),
            KeyAction::End => self.seek_to(NOTE_DURATION),
            KeyAction::Toggle => self.toggle_play(),
        }
    }
}

/// A note standing paused at `default_position`, in milliseconds.
fn use_playback(words: &[TimedWord], default_position: f64) -> Playback {
    let start_position = clamped(default_position);
    let start_word = word_index_at(words, start_position);
    let start_inked = inked_of(start_position);
    let start_second = second_of(start_position);
    let start_clock = PlaybackClock {
        position: start_position,
        started_at: None,
    };
    let kept_words = use_hook(|| CopyValue::new(words.to_vec()));
    let clock = use_hook(|| CopyValue::new(start_clock));
    let is_playing = use_signal(|| false);
    let is_ended = use_signal(|| false);
    let rate_index = use_signal(|| 0);
    let announcement = use_signal(String::new);
    let inked = use_signal(|| start_inked);
    let second = use_signal(|| start_second);
    let word_index = use_signal(|| start_word);
    Playback {
        words: kept_words,
        clock,
        is_playing,
        is_ended,
        rate_index,
        announcement,
        inked,
        second,
        word_index,
    }
}

/// Seeks to each share of the dots the script sends, for as long as the
/// note lives.
async fn follow_scrubs(mut script: Eval, playback: Playback) {
    loop {
        let received = script.recv::<f64>().await;
        match received {
            Ok(share) => playback.seek_to_share(share),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// The dots of the recording, each column inked once the playback passed
/// it.
#[component]
fn Wave(levels: Vec<f64>, inked: usize) -> Element {
    rsx! {
        div { "aria-hidden": "true", class: WAVE,
            for (index, level) in levels.into_iter().enumerate() {
                span {
                    key: "{index}",
                    "data-inked": inked_text_of(index, inked),
                    class: COLUMN,
                    for dot in 0..dots_of(level) {
                        span { key: "{dot}", class: DOT }
                    }
                }
            }
        }
    }
}

/// The seconds tick in here.
#[component]
fn PositionClock(second: u64) -> Element {
    let text = clock_text_of(second);
    rsx! {
        p { class: CLOCK,
            span { "aria-hidden": "true", "{text}" }
        }
    }
}

/// The word being said changes in here; the note's script scrolls the
/// lines inside their own region to keep it in sight.
#[component]
fn Transcript(playback: Playback) -> Element {
    let words = playback.words.cloned();
    let current = (playback.word_index)();
    rsx! {
        div { class: TRANSCRIPT,
            for (index, word) in words.into_iter().enumerate() {
                span { key: "{index}",
                    span {
                        "data-word": "{index}",
                        onclick: move |_| playback.seek_to(word.start),
                        class: word_class_of(index, current),
                        {word.text}
                    }
                    " "
                }
            }
        }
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
    pressed: Option<PressKey>,
    /// A demonstration drives the note: nothing is read aloud.
    is_demonstrated: bool,
) -> Element {
    let number = use_hook(next_note_number);
    let mut is_mounted = use_signal(|| false);
    let mut script = use_signal(|| None::<Eval>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let gate = try_use_context::<ClockGateContext>();
    let is_on_screen = is_gate_open(gate);
    let is_playing = (playback.is_playing)();
    let is_running = is_playing && is_on_screen;
    let now = use_now(FRAME_MS, is_running);
    let was_running = use_hook(|| CopyValue::new(false));
    // Effects run once the page has the render, and never on the server.
    use_effect(use_reactive!(|is_running| {
        let was = *was_running.peek();
        if was == is_running {
            return;
        }
        let mut previous = was_running;
        previous.set(is_running);
        playback.follow_running(is_running);
    }));
    use_effect(move || {
        let _tick = now();
        let running = *was_running.peek();
        if !running {
            return;
        }
        let time = now_ms();
        playback.on_frame(time);
    });
    use_effect(move || {
        let has_mounted = is_mounted();
        let is_open = script.peek().is_some();
        if !has_mounted || is_open {
            return;
        }
        let mark = number.to_string();
        let source = NOTE_SCRIPT.replace(MARK_SLOT, &mark);
        let opened = document::eval(&source);
        script.set(Some(opened));
        spawn(follow_scrubs(opened, playback));
    });
    use_effect(move || {
        let word_index = (playback.word_index)();
        let is_still = should_reduce_motion();
        let opened = script();
        let Some(opened) = opened else {
            return;
        };
        let Some(word_index) = word_index else {
            return;
        };
        let is_smooth = !is_still;
        let _ = opened.send((word_index, is_smooth));
    });
    use_drop(move || {
        let opened = script.try_peek();
        let Ok(opened) = opened else {
            return;
        };
        let Some(opened) = *opened else {
            return;
        };
        let _ = opened.send(CLOSE);
    });
    let seek_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let Some(action) = key_action_of(&key) else {
            return;
        };
        event.prevent_default();
        playback.run_key(action);
    };
    let has_mounted = is_mounted();
    let mark = has_mounted.then(|| number.to_string());
    let is_ended = (playback.is_ended)();
    let play_key = play_key_of(is_playing, is_ended);
    let is_play_pressed = pressed == Some(PressKey::Play);
    let is_rate_pressed = pressed == Some(PressKey::Rate);
    let rate_index = (playback.rate_index)();
    let rate_class = cn(&["w-14 tabular-nums", pressed_quiet_of(is_rate_pressed)]);
    let second = (playback.second)();
    let duration_seconds = second_of(NOTE_DURATION);
    let inked = (playback.inked)();
    let announcement = (playback.announcement)();
    let message = spoken_unless(is_demonstrated, &announcement).to_string();
    rsx! {
        section {
            aria_label: label,
            class: "flex flex-col gap-3",
            "data-ndekoui-voice-note": mark,
            onmounted: move |_| is_mounted.set(true),
            div { class: "flex items-center gap-3",
                Button {
                    size: ButtonSize::IconLg,
                    aria_label: play_key.label(),
                    onclick: move |_| playback.toggle_play(),
                    class: pressed_solid_of(is_play_pressed),
                    Swap { swap_key: play_key.key(), {play_glyph_of(play_key)} }
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-1",
                    div {
                        role: "slider",
                        tabindex: "0",
                        aria_label: "Position",
                        "aria-valuemin": "0",
                        "aria-valuemax": "{duration_seconds}",
                        "aria-valuenow": "{second}",
                        "aria-valuetext": value_text_of(second),
                        onkeydown: seek_from_keys,
                        class: SLIDER,
                        Wave { levels, inked }
                    }
                    PositionClock { second }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    aria_label: rate_label_of(rate_index),
                    onclick: move |_| playback.change_rate(),
                    class: rate_class,
                    WordRoll {
                        text: rate_text_of(rate_index),
                        labels: rate_labels(),
                        value: rate_of(rate_index),
                    }
                }
            }
            Transcript { playback }
            LiveRegion { message }
        }
    }
}

/// A voice reply played back on a simulated clock: the dots ink as it
/// plays, the clock and the lit word follow, the dots scrub, the arrow keys
/// seek and the speed key steps through 1x, 1.5x and 2x. On screen it
/// plays a short demonstration until a person takes over.
#[component]
pub fn Voice02() -> Element {
    let words = use_hook(note_words);
    let start_position = start_position_of(&words);
    let levels = use_hook(|| levels_of(&words));
    let playback = use_playback(&words, start_position);
    let (pressed, press) = use_press::<PressKey>();
    let fast_play_ms = fast_play_ms_of(start_position);
    let last_hold_ms = fast_play_ms + END_HOLD_MS;
    let steps = vec![
        AutoplayStep::new(FIRST_PRESS_MS, move || press.call(PressKey::Play)),
        AutoplayStep::new(PRESS_LEAD, move || playback.toggle_play()),
        AutoplayStep::new(NORMAL_SPEED_MS, move || press.call(PressKey::Rate)),
        AutoplayStep::new(PRESS_LEAD, move || playback.change_rate()),
        AutoplayStep::new(last_hold_ms, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || playback.reset(start_position));
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    rsx! {
        div {
            class: ROOT,
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            ClockGate { is_active: autoplay.is_in_view(),
                div { class: CARD,
                    p { class: "text-muted-foreground mb-3 text-xs", {NOTE_LABEL} }
                    VoiceNote {
                        label: NOTE_LABEL,
                        playback,
                        levels,
                        pressed: pressed(),
                        is_demonstrated: autoplay.is_autoplaying(),
                    }
                }
                p { class: "text-muted-foreground px-1 text-[11px]",
                    "Illustrative recording: the playback is simulated by a clock"
                }
            }
        }
    }
}
