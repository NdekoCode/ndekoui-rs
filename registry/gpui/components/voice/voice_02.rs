use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon, RotateCcwIcon};
use ndekoui_gpui::page;
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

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

const RATES: [f64; 3] = [1.0, 1.5, 2.0];

const SEEK_STEP_MS: f64 = 5000.0;

const MAX_DOTS: f64 = 5.0;

const FRAME_MS: u64 = 16;

const WORD_NAME: &str = "voice-word";

const WORD_HEIGHT: f64 = 24.0;

const TRANSCRIPT_HEIGHT: f64 = 96.0;

const NOTE_LABEL: &str = "Voice reply from the assistant";

const NOTE_TEXT: &str = "Hi Jonas, the revised quote from Brightmoor came in this morning. The new rates are about eight percent lower, and they can ship the October order by Friday. I would say we accept, but let us ask for the credit first.";

const NOTE_DURATION: f64 = 21_000.0;

const LEAD_IN_MS: f64 = 400.0;

const TAIL_MS: f64 = 600.0;

const COLUMN_COUNT: usize = 42;

const START_WORD: usize = 10;

const NORMAL_SPEED_MS: f64 = 4200.0;

const FAST_RATE: f64 = 1.5;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const FIRST_PRESS_MS: f64 = 1400.0;

const END_HOLD_MS: f64 = 700.0;

const LOOP_AFTER_MS: f64 = 2600.0;

fn root_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .max_w(rems(26.0))
        .flex_col()
        .gap_2()
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn slider_look() -> Look {
    Look::new()
        .relative()
        .mx_neg_1()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .px_1()
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn wave_look() -> Look {
    Look::new().flex().h_9().items_center().justify_between()
}

fn column_look() -> Look {
    Look::new()
        .group("column")
        .flex()
        .w(px(3.0))
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(3.0))
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.2))
        .size(px(3.0))
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_data("column", "inked=true", |look| look.bg(theme().primary))
}

fn clock_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

fn transcript_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .relative()
        .max_h(px(TRANSCRIPT_HEIGHT as f32))
        .overflow_y_scroll()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_size(px(13.0))
        .line_height(rems(1.5))
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn word_look() -> Look {
    Look::new()
        .mx_neg_0p5()
        .cursor_pointer()
        .rounded(px(3.0))
        .px_0p5()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn current_word_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.15))
        .text_color(theme().foreground)
        .dark(|look| look.bg(theme().primary.opacity(0.25)))
}

fn past_word_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn future_word_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.06))
                .text_color(theme().foreground)
        })
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TimedWord {
    text: &'static str,
    start: f64,
    end: f64,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressKey {
    Play,
    Rate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyAction {
    Forward,
    Back,
    Start,
    End,
    Toggle,
}

fn key_action_of(key: &WebKey) -> Option<KeyAction> {
    match key {
        WebKey::ArrowRight | WebKey::ArrowUp => Some(KeyAction::Forward),
        WebKey::ArrowLeft | WebKey::ArrowDown => Some(KeyAction::Back),
        WebKey::Home => Some(KeyAction::Start),
        WebKey::End => Some(KeyAction::End),
        WebKey::Character(text) if text == " " => Some(KeyAction::Toggle),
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

fn play_glyph_of(play_key: PlayKey) -> AnyElement {
    match play_key {
        PlayKey::Pause => PauseIcon::new().into_any_element(),
        PlayKey::Replay => RotateCcwIcon::new().into_any_element(),
        PlayKey::Play => PlayIcon::new().into_any_element(),
    }
}

fn word_tone_of(index: usize, current: Option<usize>) -> Look {
    let Some(current) = current else {
        return future_word_look();
    };
    if index == current {
        return current_word_look();
    }
    if index < current {
        return past_word_look();
    }
    future_word_look()
}

fn word_look_of(index: usize, current: Option<usize>) -> Look {
    let tone = word_tone_of(index, current);
    cn([word_look(), tone])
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
    let written = signal;
    written.set(value);
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PlaybackClock {
    position: f64,
    started_at: Option<f64>,
}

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

    fn hold_at(self, position: f64) {
        let clock = PlaybackClock {
            position,
            started_at: None,
        };
        self.clock.set(clock);
    }

    fn run_from(self, position: f64) {
        let started_at = Some(now_ms());
        let clock = PlaybackClock {
            position,
            started_at,
        };
        self.clock.set(clock);
    }

    fn move_to(self, position: f64) {
        let saved = *self.clock.peek();
        let is_moving = saved.started_at.is_some();
        if is_moving {
            self.run_from(position);
            return;
        }
        self.hold_at(position);
    }

    fn paint(self, position: f64) {
        let inked = inked_of(position);
        write_if_changed(self.inked, inked);
        let second = second_of(position);
        write_if_changed(self.second, second);
        let words = self.words.peek();
        let word = word_index_at(&words, position);
        write_if_changed(self.word_index, word);
    }

    fn finish(self) {
        self.hold_at(NOTE_DURATION);
        self.paint(NOTE_DURATION);
        self.is_playing.set(false);
        self.is_ended.set(true);
        self.announcement.set("The voice note ended".to_string());
    }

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

    fn follow_running(self, is_running: bool) {
        if is_running {
            let saved = *self.clock.peek();
            self.run_from(saved.position);
            return;
        }
        let position = self.position_now();
        self.hold_at(position);
    }

    fn play(self) {
        let is_ended = *self.is_ended.peek();
        let current = self.position_now();
        let position = play_start_of(is_ended, current);
        self.hold_at(position);
        self.is_ended.set(false);
        self.is_playing.set(true);
        self.announcement.set("Playing".to_string());
    }

    fn pause(self) {
        let position = self.position_now();
        self.hold_at(position);
        self.paint(position);
        self.is_playing.set(false);
        let spoken_position = spoken_clock_of(position);
        let announcement = format!("Paused at {spoken_position}");
        self.announcement.set(announcement);
    }

    fn toggle_play(self) {
        let is_playing = *self.is_playing.peek();
        if is_playing {
            self.pause();
            return;
        }
        self.play();
    }

    fn seek_to(self, position: f64) {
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

    fn seek_to_share(self, share: f64) {
        let position = share * NOTE_DURATION;
        self.seek_to(position);
    }

    fn change_rate(self) {
        let position = self.position_now();
        let rate_index = *self.rate_index.peek();
        let next = next_rate_index_of(rate_index);
        self.move_to(position);
        self.rate_index.set(next);
        let rate_text = rate_text_of(next);
        let announcement = format!("Speed {rate_text}");
        self.announcement.set(announcement);
    }

    fn reset(self, position: f64) {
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

#[track_caller]
fn use_playback(
    window: &mut Window,
    cx: &mut App,
    words: &[TimedWord],
    default_position: f64,
) -> Playback {
    let start_position = clamped(default_position);
    let start_word = word_index_at(words, start_position);
    let start_inked = inked_of(start_position);
    let start_second = second_of(start_position);
    let start_clock = PlaybackClock {
        position: start_position,
        started_at: None,
    };
    let kept_words = use_hook(window, cx, || CopyValue::new(words.to_vec()));
    let clock = use_hook(window, cx, || CopyValue::new(start_clock));
    let is_playing = use_signal(window, cx, || false);
    let is_ended = use_signal(window, cx, || false);
    let rate_index = use_signal(window, cx, || 0);
    let announcement = use_signal(window, cx, String::new);
    let inked = use_signal(window, cx, || start_inked);
    let second = use_signal(window, cx, || start_second);
    let word_index = use_signal(window, cx, || start_word);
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

fn name_of_word(word_index: usize) -> String {
    format!("{WORD_NAME}={word_index}")
}

/// Scrolls the transcript only when the word read is out of sight, and leaves a third of the box above it.
fn keep_in_sight(word_index: usize, glides: bool) {
    let selector = format!("[data-{WORD_NAME}=\"{word_index}\"]");
    let Some((starts, scroll_top, _)) = page::reading_of(&selector) else {
        return;
    };
    let Some(top) = starts.first().copied() else {
        return;
    };
    let bottom = top + WORD_HEIGHT;
    let view_bottom = scroll_top + TRANSCRIPT_HEIGHT;
    let is_above = top < scroll_top;
    let is_below = bottom > view_bottom;
    let is_in_sight = !is_above && !is_below;
    if is_in_sight {
        return;
    }
    page::start_on(&selector, TRANSCRIPT_HEIGHT / 3.0, glides);
}

struct Wave {
    key: Key,
    levels: Vec<f64>,
    inked: usize,
}

component!(Wave);

impl Wave {
    #[track_caller]
    pub fn new(levels: Vec<f64>) -> Self {
        Self {
            key: Key::here(),
            levels,
            inked: 0,
        }
    }

    pub fn inked(mut self, inked: usize) -> Self {
        self.inked = inked;
        self
    }
}

impl RenderOnce for Wave {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { levels, inked, .. } = self;

        div().look(wave_look()).data("aria-hidden", true).children(
            levels.into_iter().enumerate().map(|(index, level)| {
                div()
                    .id(index)
                    .look(column_look())
                    .data(format!("inked={}", inked_text_of(index, inked)), true)
                    .children((0..dots_of(level)).map(|dot| div().id(dot).look(dot_look())))
            }),
        )
    }
}

struct PositionClock {
    key: Key,
    second: u64,
}

component!(PositionClock);

impl PositionClock {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            second: 0,
        }
    }

    pub fn second(mut self, second: u64) -> Self {
        self.second = second;
        self
    }
}

impl RenderOnce for PositionClock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { second, .. } = self;

        let text = clock_text_of(second);
        div().look(clock_look()).child(
            div()
                .look(Look::new())
                .data("aria-hidden", true)
                .child(text),
        )
    }
}

struct Transcript {
    key: Key,
    playback: Playback,
}

component!(Transcript);

impl Transcript {
    #[track_caller]
    pub fn new(playback: Playback) -> Self {
        Self {
            key: Key::here(),
            playback,
        }
    }
}

impl RenderOnce for Transcript {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { playback, .. } = self;

        let words = playback.words.cloned();
        let current = (playback.word_index)();
        html::tag()
            .data("transcript", true)
            .look(transcript_look())
            .children(words.into_iter().enumerate().flat_map(|(index, word)| {
                Roots::new()
                    .child(
                        html::tag()
                            .key(index)
                            .look(word_look_of(index, current))
                            .data(name_of_word(index), true)
                            .on_click(move |_| playback.seek_to(word.start))
                            .child(word.text),
                    )
                    .child(" ")
            }))
    }
}

struct VoiceNote {
    key: Key,
    label: &'static str,
    playback: Playback,
    levels: Vec<f64>,
    pressed: Option<PressKey>,
    is_demonstrated: bool,
}

component!(VoiceNote);

impl VoiceNote {
    #[track_caller]
    pub fn new(playback: Playback, levels: Vec<f64>) -> Self {
        Self {
            key: Key::here(),
            label: "",
            playback,
            levels,
            pressed: None,
            is_demonstrated: false,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn pressed(mut self, pressed: PressKey) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_demonstrated(mut self, is_demonstrated: bool) -> Self {
        self.is_demonstrated = is_demonstrated;
        self
    }
}

impl RenderOnce for VoiceNote {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            playback,
            levels,
            pressed,
            is_demonstrated,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let gate = try_use_context::<ClockGateContext>(window, cx);
        let is_on_screen = is_gate_open(gate);
        let is_playing = (playback.is_playing)();
        let is_running = is_playing && is_on_screen;
        let now = use_now(window, cx, FRAME_MS, is_running);
        let was_running = use_hook(window, cx, || CopyValue::new(false));
        use_reactive_effect(window, cx, (is_running,), move |(is_running,)| {
            let was = *was_running.peek();
            if was == is_running {
                return;
            }
            was_running.set(is_running);
            playback.follow_running(is_running);
        });
        use_effect(window, cx, move || {
            let _tick = now();
            let running = *was_running.peek();
            if !running {
                return;
            }
            let time = now_ms();
            playback.on_frame(time);
        });
        use_effect(window, cx, move || {
            let word_index = (playback.word_index)();
            let is_still = should_reduce_motion();
            let Some(word_index) = word_index else {
                return;
            };
            keep_in_sight(word_index, !is_still);
        });
        let pointer = use_pointer_area(window, cx);
        let scrub = move |step: PointerStep, spot: PointerSpot| {
            let is_scrubbing = matches!(step, PointerStep::Press | PointerStep::Drag);
            if is_scrubbing {
                playback.seek_to_share(spot.share_x());
            }
        };
        let seek_from_keys = move |event: KeyDownEvent| {
            let key = html::key_of(&event);
            let Some(action) = key_action_of(&key) else {
                return;
            };
            prevent_default();
            playback.run_key(action);
        };
        let is_ended = (playback.is_ended)();
        let play_key = play_key_of(is_playing, is_ended);
        let is_play_pressed = pressed == Some(PressKey::Play);
        let is_rate_pressed = pressed == Some(PressKey::Rate);
        let rate_index = (playback.rate_index)();
        let rate_look = cn([
            Look::new().w(rems(3.5)).tabular(),
            pressed_quiet_of(is_rate_pressed),
        ]);
        let second = (playback.second)();
        let duration_seconds = second_of(NOTE_DURATION);
        let inked = (playback.inked)();
        let announcement = (playback.announcement)();
        let message = spoken_unless(is_demonstrated, &announcement).to_string();
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::Region)
            .aria_label(label)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        Button::new()
                            .look(pressed_solid_of(is_play_pressed))
                            .size(ButtonSize::IconLg)
                            .aria_label(play_key.label())
                            .on_click(move |_| playback.toggle_play())
                            .child(
                                Swap::new()
                                    .swap_key(play_key.key())
                                    .content(move || play_glyph_of(play_key)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                            .child(
                                html::tag()
                                    .look(slider_look())
                                    .role(Role::Slider)
                                    .tabindex(0)
                                    .aria_label("Position")
                                    .aria_min_numeric_value(0f64)
                                    .aria_max_numeric_value((duration_seconds) as f64)
                                    .aria_numeric_value((second) as f64)
                                    .aria_value(value_text_of(second))
                                    .on_key_down(seek_from_keys)
                                    .child(Wave::new(levels).inked(inked))
                                    .child(pointer.layer(scrub)),
                            )
                            .child(PositionClock::new().second(second)),
                    )
                    .child(
                        Button::new()
                            .look(rate_look)
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .aria_label(rate_label_of(rate_index))
                            .on_click(move |_| playback.change_rate())
                            .child(
                                WordRoll::new()
                                    .text(rate_text_of(rate_index))
                                    .labels(rate_labels())
                                    .value(rate_of(rate_index)),
                            ),
                    ),
            )
            .child(Transcript::new(playback))
            .child(LiveRegion::new().message(message))
    }
}

pub struct Voice02 {
    key: Key,
}

component!(Voice02);
ndekoui_gpui::default_new!(Voice02);

#[allow(dead_code)]
impl Voice02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Voice02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = use_hook(window, cx, note_words);
        let start_position = start_position_of(&words);
        let levels = use_hook(window, cx, || levels_of(&words));
        let playback = use_playback(window, cx, &words, start_position);
        let (pressed, press) = use_press::<PressKey>(window, cx);
        let fast_play_ms = fast_play_ms_of(start_position);
        let last_hold_ms = fast_play_ms + END_HOLD_MS;
        let steps = vec![
            AutoplayStep::new(FIRST_PRESS_MS, {
                let press = press.clone();
                move || press.call(PressKey::Play)
            }),
            AutoplayStep::new(PRESS_LEAD, move || playback.toggle_play()),
            AutoplayStep::new(NORMAL_SPEED_MS, move || press.call(PressKey::Rate)),
            AutoplayStep::new(PRESS_LEAD, move || playback.change_rate()),
            AutoplayStep::new(last_hold_ms, hold),
        ];
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || playback.reset(start_position));
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([root_look(), Look::new().min_h(kept.min_height())]))
            .child(
                ClockGate::new()
                    .is_active(autoplay.is_in_view())
                    .child(
                        div()
                            .look(card_look())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mb_3()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(NOTE_LABEL),
                            )
                            .child(
                                VoiceNote::new(playback, levels)
                                    .label(NOTE_LABEL)
                                    .when_some(pressed(), |parent, pressed| parent.pressed(pressed))
                                    .is_demonstrated(autoplay.is_autoplaying()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_1()
                                    .text_size(px(11.0)),
                            )
                            .child("Illustrative recording: the playback is simulated by a clock"),
                    ),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
