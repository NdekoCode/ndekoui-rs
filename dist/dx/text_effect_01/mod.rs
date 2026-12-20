use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{Timer, start_timeout};
use ndekoui_dioxus::time::now_ms;

use self::parts::animate::use_scene;
use self::parts::use_play_while_seen::use_play_while_seen;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::speech_envelope::noise_at;
use crate::components::segments::{Segment, Segments};

/// `Cycle` types each phrase in turn and goes round; `Retype` takes the
/// first phrase only, clears it and types it again with a slip it fixes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TypewriterMode {
    #[default]
    Cycle,
    Retype,
}

/// What the line types in place of the right letters, from `at`, before
/// it is noticed and taken back.
#[derive(Clone, Debug, PartialEq)]
struct Slip {
    at: usize,
    typed: String,
}

/// A state of the line, and how long it holds before the next one.
/// `is_selected`: the whole line is selected, the moment before it is
/// cleared. `is_idle`: the hand rests, so the caret blinks.
#[derive(Clone, Debug, PartialEq)]
struct Beat {
    text: String,
    hold_ms: u64,
    is_selected: bool,
    is_idle: bool,
}

/// The time left on a beat that stopped playing, kept so it picks up
/// where it stopped.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pending {
    index: usize,
    remaining: f64,
    started_at: f64,
}

/// A person does not type at a steady pace: each key waits between 60%
/// and 150% of this.
const KEY_MS: f64 = 70.0;

const KEY_STRETCH_MIN: f64 = 0.6;

const KEY_STRETCH_SPAN: f64 = 0.9;

const AFTER_SPACE_MS: f64 = 60.0;

const AFTER_PUNCTUATION_MS: f64 = 220.0;

const BACKSPACE_MS: u64 = 40;

const PHRASE_HOLD_MS: u64 = 2200;

const LINE_HOLD_MS: u64 = 2600;

const SELECTED_MS: u64 = 420;

const CLEARED_MS: u64 = 320;

/// The slip is seen a moment after it was typed, not on the key that
/// made it.
const NOTICE_MS: u64 = 480;

const BEFORE_RETYPE_MS: u64 = 160;

const BEFORE_TYPING_MS: u64 = 280;

const BLINK_KEYFRAMES: &str = r#"[{"offset":0,"opacity":1},{"offset":0.45,"opacity":1},{"offset":0.55,"opacity":0},{"offset":0.95,"opacity":0},{"offset":1,"opacity":1}]"#;

const BLINK_TIMING: &str = r#"{"duration":1060}"#;

const PUNCTUATION: &str = ",.;:!?";

/// The slip swaps two letters of a word at least this long.
const SLIP_WORD_LENGTH: usize = 4;

const CARET: &str = "bg-primary ms-[0.04em] inline-block h-[1.05em] w-[max(2px,0.07em)] rounded-full align-[-0.16em]";

const SHOWN_CARET: &str = "transition-opacity duration-200 data-[shown=false]:opacity-0";

fn characters_of(text: &str) -> Vec<char> {
    text.chars().collect()
}

fn joined(characters: &[char]) -> String {
    characters.iter().collect()
}

fn common_length_of(first: &[char], second: &[char]) -> usize {
    let shortest = first.len().min(second.len());
    let mut pairs = first.iter().zip(second);
    let differs_at = pairs.position(|(left, right)| left != right);
    differs_at.unwrap_or(shortest)
}

/// `Math.round`: a half goes up.
fn js_round(value: f64) -> u64 {
    let lifted = value + 0.5;
    lifted.floor() as u64
}

fn key_hold_of(character: char, index: usize, seed: f64) -> u64 {
    let noise = noise_at(index as f64, seed);
    let stretch = KEY_STRETCH_MIN + noise * KEY_STRETCH_SPAN;
    let hold = KEY_MS * stretch;
    if character == ' ' {
        return js_round(hold + AFTER_SPACE_MS);
    }
    let is_punctuation = PUNCTUATION.contains(character);
    if is_punctuation {
        return js_round(hold + AFTER_PUNCTUATION_MS);
    }
    js_round(hold)
}

fn idle_beat(text: &str, hold_ms: u64) -> Beat {
    Beat {
        text: text.to_string(),
        hold_ms,
        is_selected: false,
        is_idle: true,
    }
}

fn key_beat(text: String, hold_ms: u64) -> Beat {
    Beat {
        text,
        hold_ms,
        is_selected: false,
        is_idle: false,
    }
}

/// The line typed key by key from `start`, a beginning of `target`, to
/// the whole of `target`.
fn typed_beats(start: &str, target: &str, seed: f64) -> Vec<Beat> {
    let characters = characters_of(target);
    let start_length = start.chars().count();
    let mut beats = Vec::new();
    for (index, character) in characters.iter().enumerate().skip(start_length) {
        let typed = joined(&characters[..=index]);
        let hold_ms = key_hold_of(*character, index, seed);
        beats.push(key_beat(typed, hold_ms));
    }
    beats
}

/// The line taken back key by key from `start` to `target`, a beginning
/// of it.
fn deleted_beats(start: &str, target: &str) -> Vec<Beat> {
    let characters = characters_of(start);
    let target_length = target.chars().count();
    let mut beats = Vec::new();
    for length in (target_length..characters.len()).rev() {
        let text = joined(&characters[..length]);
        beats.push(key_beat(text, BACKSPACE_MS));
    }
    beats
}

fn with_last_hold(mut beats: Vec<Beat>, hold_ms: u64) -> Vec<Beat> {
    if let Some(last) = beats.last_mut() {
        last.hold_ms = hold_ms;
    }
    beats
}

/// Each phrase rests, is taken back to what it shares with the next one,
/// then the next is typed.
fn cycle_beats_of(phrases: &[&str]) -> Vec<Beat> {
    let mut beats = Vec::new();
    let count = phrases.len();
    for (index, phrase) in phrases.iter().enumerate() {
        let next_index = (index + 1) % count;
        let next = phrases[next_index];
        let next_characters = characters_of(next);
        let phrase_characters = characters_of(phrase);
        let keep = common_length_of(&phrase_characters, &next_characters);
        let kept = joined(&next_characters[..keep]);
        beats.push(idle_beat(phrase, PHRASE_HOLD_MS));
        let deleting = with_last_hold(deleted_beats(phrase, &kept), BEFORE_TYPING_MS);
        beats.extend(deleting);
        beats.extend(typed_beats(&kept, next, next_index as f64));
    }
    beats
}

/// The line rests, is selected and cleared, then typed again with a slip
/// that is noticed, taken back and fixed.
fn retype_beats_of(text: &str, slip: Option<&Slip>) -> Vec<Beat> {
    let selected = Beat {
        text: text.to_string(),
        hold_ms: SELECTED_MS,
        is_selected: true,
        is_idle: false,
    };
    let mut beats = vec![
        idle_beat(text, LINE_HOLD_MS),
        selected,
        key_beat(String::new(), CLEARED_MS),
    ];
    let Some(slip) = slip else {
        beats.extend(typed_beats("", text, 1.0));
        return beats;
    };
    let characters = characters_of(text);
    let before = joined(&characters[..slip.at]);
    let wrong_line = format!("{before}{}", slip.typed);
    let typed_wrong = characters_of(&slip.typed);
    let slip_end = slip.at + typed_wrong.len();
    let right_end = slip_end.min(characters.len());
    let right_part = &characters[slip.at..right_end];
    let keep = common_length_of(&typed_wrong, right_part);
    let kept_wrong = joined(&typed_wrong[..keep]);
    let back_to = format!("{before}{kept_wrong}");
    let slipping = with_last_hold(typed_beats("", &wrong_line, 1.0), NOTICE_MS);
    let taking_back = with_last_hold(deleted_beats(&wrong_line, &back_to), BEFORE_RETYPE_MS);
    let fixing = typed_beats(&back_to, text, 2.0);
    beats.extend(slipping);
    beats.extend(taking_back);
    beats.extend(fixing);
    beats
}

/// The words of a line, as their start and length.
fn words_of(characters: &[char]) -> Vec<(usize, usize)> {
    let mut words = Vec::new();
    let mut start = None;
    for index in 0..=characters.len() {
        let character = characters.get(index);
        let is_gap = character.is_none_or(|character| *character == ' ');
        let ended = start.take_if(|_| is_gap);
        if let Some(word_start) = ended {
            words.push((word_start, index - word_start));
        }
        let starts_word = !is_gap && start.is_none();
        if starts_word {
            start = Some(index);
        }
    }
    words
}

/// Two letters of a word swapped, as a fast hand does.
fn swap_slip_of(characters: &[char], start: usize, length: usize) -> Option<Slip> {
    let letters = &characters[start..start + length];
    let mut swapped = vec![letters[2], letters[1]];
    swapped.extend_from_slice(&letters[3..]);
    let typed = joined(&swapped);
    let right = joined(&letters[1..]);
    if typed == right {
        return None;
    }
    Some(Slip {
        at: start + 1,
        typed,
    })
}

/// The slip a line makes: two letters swapped in the word of four letters
/// or more nearest its middle.
fn default_slip_of(text: &str) -> Option<Slip> {
    let characters = characters_of(text);
    let middle = characters.len() as f64 / 2.0;
    let mut best = None;
    let mut best_gap = f64::INFINITY;
    for (start, length) in words_of(&characters) {
        let is_long_enough = length >= SLIP_WORD_LENGTH;
        let gap = (start as f64 - middle).abs();
        let is_nearer = gap < best_gap;
        let is_candidate = is_long_enough && is_nearer;
        if !is_candidate {
            continue;
        }
        let slip = swap_slip_of(&characters, start, length);
        if slip.is_some() {
            best = slip;
            best_gap = gap;
        }
    }
    best
}

fn beats_of(mode: TypewriterMode, phrases: &[&str], slip: Option<&Slip>) -> Vec<Beat> {
    if mode == TypewriterMode::Cycle {
        return cycle_beats_of(phrases);
    }
    retype_beats_of(phrases[0], slip)
}

/// Every line the effect can show is laid out unseen in the same place,
/// so the box keeps the size of the longest and nothing around it moves.
fn reserved_lines_of(mode: TypewriterMode, phrases: &[&str], slip: Option<&Slip>) -> Vec<String> {
    if mode == TypewriterMode::Cycle {
        return phrases.iter().map(|phrase| phrase.to_string()).collect();
    }
    let text = phrases[0];
    let Some(slip) = slip else {
        return vec![text.to_string()];
    };
    let characters = characters_of(text);
    let before = joined(&characters[..slip.at]);
    let wrong_line = format!("{before}{}", slip.typed);
    vec![text.to_string(), wrong_line]
}

fn spoken_text_of(mode: TypewriterMode, phrases: &[&str]) -> String {
    if mode == TypewriterMode::Cycle {
        return phrases.join(", ");
    }
    phrases[0].to_string()
}

/// The time a beat has left: what it kept when it stopped, else its
/// whole hold.
fn remaining_of(saved: Option<Pending>, index: usize, hold_ms: f64) -> f64 {
    let Some(saved) = saved else {
        return hold_ms;
    };
    if saved.index != index {
        return hold_ms;
    }
    saved.remaining
}

/// The pending beat with the time it spent taken off.
fn spent_from(pending: Option<Pending>) -> Option<Pending> {
    let left = pending?;
    let spent = now_ms() - left.started_at;
    let still_left = left.remaining - spent;
    Some(Pending {
        remaining: still_left.max(0.0),
        ..left
    })
}

/// The beat the hold timer runs for: none while the line cannot move on.
fn timer_key_of(can_advance: bool, index: usize) -> Option<usize> {
    if !can_advance {
        return None;
    }
    Some(index)
}

/// Moves the line on from the beat `shown`: to the next beat, back to the
/// first one, or done on the last.
fn advance(
    mut index: Signal<usize>,
    mut is_done: Signal<bool>,
    shown: usize,
    count: usize,
    goes_round: bool,
) {
    let next = shown + 1;
    if next < count {
        index.set(next);
        return;
    }
    if goes_round {
        index.set(0);
        return;
    }
    is_done.set(true);
}

/// Plays the beats one after another while `is_playing`, and holds the
/// beat it is on otherwise, with the time it had left. The first beat is
/// the resting line: it shows before playing and under reduced motion. A
/// line that does not go round stops on its last beat, done.
fn use_beats(beats: &[Beat], is_playing: bool, goes_round: bool) -> (Beat, bool) {
    let index = use_signal(|| 0_usize);
    let is_done = use_signal(|| false);
    let mut pending = use_hook(|| CopyValue::new(None::<Pending>));
    let mut timer = use_hook(|| CopyValue::new(None::<Timer>));
    let mut timer_key = use_hook(|| CopyValue::new(None::<usize>));
    use_drop(move || {
        let stopped = timer.write().take();
        if let Some(stopped) = stopped {
            stopped.clear();
        }
    });
    let count = beats.len();
    let shown = index();
    let done = is_done();
    let has_next = count > 1;
    let can_play = is_playing && has_next;
    let can_advance = can_play && !done;
    let key = timer_key_of(can_advance, shown);
    let has_new_key = *timer_key.peek() != key;
    if has_new_key {
        let stopped = timer.write().take();
        if let Some(stopped) = stopped {
            stopped.clear();
            let left = *pending.peek();
            pending.set(spent_from(left));
        }
        timer_key.set(key);
        if key.is_some() {
            let hold_ms = beats[shown].hold_ms as f64;
            let saved = *pending.peek();
            let remaining = remaining_of(saved, shown, hold_ms);
            pending.set(Some(Pending {
                index: shown,
                remaining,
                started_at: now_ms(),
            }));
            let next = move || {
                pending.set(None);
                advance(index, is_done, shown, count, goes_round);
            };
            let started = start_timeout(next, remaining as u64);
            timer.set(Some(started));
        }
    }
    (beats[shown].clone(), done)
}

/// Blinks the caret forever until it is told to stop: a JavaScript
/// function of the caret.
const BLINK_BODY: &str = r#"(caret) => {
const blink = caret.animate(__KEYFRAMES__, { ...__TIMING__, iterations: Infinity });
return () => blink.cancel();
}"#;

fn blink_body_of(is_blinking: bool) -> Option<String> {
    if !is_blinking {
        return None;
    }
    let body = BLINK_BODY.replace("__KEYFRAMES__", BLINK_KEYFRAMES);
    let body = body.replace("__TIMING__", BLINK_TIMING);
    Some(body)
}

/// A line that types itself with human timing: it cycles through
/// phrases, taking each back only as far as it differs from the next, or
/// it clears its line and types it again with a slip it fixes. The caret
/// blinks only while the hand rests. Screen readers read the text once,
/// as plain text; under reduced motion the line rests on its first phrase
/// with no caret.
#[component]
fn Typewriter(
    phrases: &'static [&'static str],
    #[props(default)] mode: TypewriterMode,
    /// Whether `Retype` plays again after it rests. `Cycle` always goes
    /// round.
    #[props(default)]
    is_looping: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let seen = use_play_while_seen();
    let is_cycling = mode == TypewriterMode::Cycle;
    let goes_round = is_cycling || is_looping;
    let slip = use_hook(|| default_slip_of(phrases[0]));
    let beats = use_hook(|| {
        let mut all_beats = beats_of(mode, phrases, slip.as_ref());
        let is_closing = !is_cycling && !is_looping;
        if is_closing {
            all_beats.push(idle_beat(phrases[0], LAST_HOLD_MS));
        }
        all_beats
    });
    let has_typing = beats.len() > 1;
    let (beat, is_done) = use_beats(&beats, seen.is_playing, goes_round);
    let is_moving = !seen.is_still && !is_done;
    let shows_caret = has_typing && is_moving;
    let is_resting_in_play = seen.is_playing && beat.is_idle;
    let is_blinking = shows_caret && is_resting_in_play;
    let caret = use_scene(blink_body_of(is_blinking));
    let reserved = reserved_lines_of(mode, phrases, slip.as_ref());
    let spoken = spoken_text_of(mode, phrases);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative inline-grid text-start", &caller_class]);
    rsx! {
        span {
            class: root_class,
            "data-ndekoui-seen": seen.mark(),
            onmounted: move |event| seen.on_mounted(event),
            span { class: "sr-only", "{spoken}" }
            for (index, line) in reserved.iter().enumerate() {
                span {
                    key: "{index}",
                    aria_hidden: "true",
                    class: "invisible col-start-1 row-start-1 whitespace-pre-wrap",
                    "{line}"
                    span { class: CARET }
                }
            }
            span {
                aria_hidden: "true",
                class: "col-start-1 row-start-1 whitespace-pre-wrap",
                span {
                    "data-selected": beat.is_selected.to_string(),
                    class: "data-[selected=true]:bg-primary/20 rounded-[0.12em] transition-colors duration-100",
                    "{beat.text}"
                }
                span {
                    "data-shown": shows_caret.to_string(),
                    class: cn(&[CARET, SHOWN_CARET]),
                    "data-ndekoui-text-scene": caret.mark(),
                    onmounted: move |event| caret.on_mounted(event),
                }
            }
        }
    }
}

/// A line that plays once blinks this long at the end, then its caret
/// goes.
const LAST_HOLD_MS: u64 = 2400;

const PHRASES: [&str; 4] = ["standup", "design review", "launch", "retro"];

const LINE: [&str; 1] = ["Draft the release notes before Friday"];

/// The demonstration switches when each line has gone round once and
/// rests again.
const CYCLE_SHOWN_MS: f64 = 13600.0;

const RETYPE_SHOWN_MS: f64 = 9000.0;

fn modes() -> Vec<Segment> {
    vec![
        Segment::new("cycle", "Phrases"),
        Segment::new("retype", "Typo"),
    ]
}

fn value_of(mode: TypewriterMode) -> String {
    if mode == TypewriterMode::Retype {
        return "retype".to_string();
    }
    "cycle".to_string()
}

fn mode_of(value: &str) -> TypewriterMode {
    if value == "retype" {
        return TypewriterMode::Retype;
    }
    TypewriterMode::Cycle
}

/// A headline whose last word types itself, then a line typed again with
/// a slip it fixes. It shows both in turn while nobody takes over.
#[component]
pub fn TextEffect01() -> Element {
    let mut mode = use_signal(|| TypewriterMode::Cycle);
    let steps = vec![
        AutoplayStep::new(CYCLE_SHOWN_MS, move || mode.set(TypewriterMode::Retype)),
        AutoplayStep::new(RETYPE_SHOWN_MS, move || mode.set(TypewriterMode::Cycle)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(0.0)
        .on_reset(move || mode.set(TypewriterMode::Cycle));
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let current = mode();
    let is_cycling = current == TypewriterMode::Cycle;
    rsx! {
        div {
            class: "@container flex min-h-36 w-full max-w-[34rem] flex-col gap-5",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            p { class: "text-2xl leading-tight font-semibold text-balance @md:text-3xl",
                // Each mode mounts its own line in its own branch, as React
                // does for a new key.
                if is_cycling {
                    "Notes for every "
                    Typewriter { phrases: &PHRASES }
                }
                if !is_cycling {
                    Typewriter {
                        mode: TypewriterMode::Retype,
                        phrases: &LINE,
                        is_looping: true,
                    }
                }
            }
            Segments {
                value: value_of(current),
                segments: modes(),
                on_value_change: move |value: String| mode.set(mode_of(&value)),
                label: "Typewriter",
                class: "self-start",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
