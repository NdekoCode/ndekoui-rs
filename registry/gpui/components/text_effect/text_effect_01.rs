use gpui::{
    Bounds, Corners, HighlightStyle, Pixels, StyledText, TextLayout, canvas, fill, point, size,
};
use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::motion::{Transition, use_moving_value};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use super::parts::use_play_while_seen::use_play_while_seen;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::speech_envelope::noise_at;
use crate::components::ui::segments::{Segment, Segments};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum TypewriterMode {
    #[default]
    Cycle,
    Retype,
}

#[derive(Clone, Debug, PartialEq)]
struct Slip {
    at: usize,
    typed: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Beat {
    text: String,
    hold_ms: u64,
    is_selected: bool,
    is_idle: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pending {
    index: usize,
    remaining: f64,
    started_at: f64,
}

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

const NOTICE_MS: u64 = 480;

const BEFORE_RETYPE_MS: u64 = 160;

const BEFORE_TYPING_MS: u64 = 280;

const BLINK_MS: u64 = 1060;

const CARET_GAP_EM: f32 = 0.04;

const CARET_WIDTH_EM: f32 = 0.07;

const CARET_HEIGHT_EM: f32 = 1.05;

const CARET_LEAST_WIDTH: Pixels = px(2.0);

const SELECTED_SHARE: f64 = 0.2;

const SELECT_S: f64 = 0.1;

const PUNCTUATION: &str = ",.;:!?";

const SLIP_WORD_LENGTH: usize = 4;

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

fn remaining_of(saved: Option<Pending>, index: usize, hold_ms: f64) -> f64 {
    let Some(saved) = saved else {
        return hold_ms;
    };
    if saved.index != index {
        return hold_ms;
    }
    saved.remaining
}

fn spent_from(pending: Option<Pending>) -> Option<Pending> {
    let left = pending?;
    let spent = now_ms() - left.started_at;
    let still_left = left.remaining - spent;
    Some(Pending {
        remaining: still_left.max(0.0),
        ..left
    })
}

fn timer_key_of(can_advance: bool, index: usize) -> Option<usize> {
    if !can_advance {
        return None;
    }
    Some(index)
}

fn advance(
    index: Signal<usize>,
    is_done: Signal<bool>,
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

#[track_caller]
fn use_beats(
    window: &mut Window,
    cx: &mut App,
    beats: &[Beat],
    is_playing: bool,
    goes_round: bool,
) -> (Beat, bool) {
    let index = use_signal(window, cx, || 0_usize);
    let is_done = use_signal(window, cx, || false);
    let pending = use_hook(window, cx, || CopyValue::new(None::<Pending>));
    let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
    let timer_key = use_hook(window, cx, || CopyValue::new(None::<usize>));
    let stop = move || {
        let stopped = timer.with_mut(|timer| timer.take());
        if let Some(stopped) = stopped {
            stopped.clear();
            let left = pending.get();
            pending.set(spent_from(left));
        }
    };
    use_drop(window, cx, stop);
    let count = beats.len();
    let shown = index.get();
    let done = is_done.get();
    let has_next = count > 1;
    let can_play = is_playing && has_next;
    let can_advance = can_play && !done;
    let key = timer_key_of(can_advance, shown);
    let has_new_key = timer_key.get() != key;
    if has_new_key {
        stop();
        timer_key.set(key);
        if key.is_some() {
            let hold_ms = beats[shown].hold_ms as f64;
            let saved = pending.get();
            let remaining = remaining_of(saved, shown, hold_ms);
            pending.set(Some(Pending {
                index: shown,
                remaining,
                started_at: now_ms(),
            }));
            let next = move || {
                timer.set(None);
                pending.set(None);
                advance(index, is_done, shown, count, goes_round);
            };
            let started = start_timeout(next, remaining as u64);
            timer.set(Some(started));
        }
    }
    (beats[shown].clone(), done)
}

fn blink(time: f32) -> Pose {
    let mut opacity = 1.0;
    if time > 0.45 {
        let fading = (time - 0.45) / 0.1;
        opacity = 1.0 - fading.min(1.0);
    }
    if time > 0.95 {
        opacity = (time - 0.95) / 0.05;
    }
    Pose {
        opacity,
        ..Pose::REST
    }
}

const BLINK: Animation = Animation::Custom(Keyframes {
    ms: BLINK_MS,
    is_endless: true,
    curve: Curve::Linear,
    pose: blink,
});

fn caret_width_of(font_size: Pixels) -> Pixels {
    let width = font_size * CARET_WIDTH_EM;
    width.max(CARET_LEAST_WIDTH)
}

/// Paints the caret after the last letter, on the line where it stands.
fn paint_caret(layout: &TextLayout, end: usize, color: Hsla, window: &mut Window) {
    let Some(place) = layout.position_for_index(end) else {
        return;
    };
    let font_size = window.text_style().font_size.to_pixels(window.rem_size());
    let width = caret_width_of(font_size);
    let height = font_size * CARET_HEIGHT_EM;
    let left = place.x + font_size * CARET_GAP_EM;
    let spare = layout.line_height() - height;
    let top = place.y + spare / 2.0;
    let bounds = Bounds::new(point(left, top), size(width, height));
    let corners = Corners::all(width / 2.0);
    window.paint_quad(fill(bounds, color).corner_radii(corners));
}

/// Room for the caret at the end of a line.
fn line_look() -> Look {
    Look::new().col_start(1).row_start(1).using(|look, vars| {
        let gap = vars.em(CARET_GAP_EM);
        let width = caret_width_of(vars.em(1.0));
        look.pr(gap + width)
    })
}

struct Typewriter {
    key: Key,
    phrases: &'static [&'static str],
    mode: TypewriterMode,
    is_looping: bool,
}

component!(Typewriter);

impl Typewriter {
    #[track_caller]
    fn new(phrases: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            phrases,
            mode: TypewriterMode::Cycle,
            is_looping: false,
        }
    }

    fn mode(mut self, mode: TypewriterMode) -> Self {
        self.mode = mode;
        self
    }

    fn is_looping(mut self, is_looping: bool) -> Self {
        self.is_looping = is_looping;
        self
    }
}

impl RenderOnce for Typewriter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            phrases,
            mode,
            is_looping,
            ..
        } = self;

        let seen = use_play_while_seen(window, cx);
        let is_cycling = mode == TypewriterMode::Cycle;
        let goes_round = is_cycling || is_looping;
        let slip = use_hook(window, cx, || CopyValue::new(default_slip_of(phrases[0])));
        let slip = slip.with(Clone::clone);
        let beats = use_hook(window, cx, || {
            let mut all_beats = beats_of(mode, phrases, slip.as_ref());
            let is_closing = !is_cycling && !is_looping;
            if is_closing {
                all_beats.push(idle_beat(phrases[0], LAST_HOLD_MS));
            }
            CopyValue::new(all_beats)
        });
        let beats = beats.with(Clone::clone);
        let has_typing = beats.len() > 1;
        let (beat, is_done) = use_beats(window, cx, &beats, seen.is_playing, goes_round);
        let is_moving = !seen.is_still && !is_done;
        let shows_caret = has_typing && is_moving;
        let is_resting_in_play = seen.is_playing && beat.is_idle;
        let is_blinking = shows_caret && is_resting_in_play;
        let reserved = reserved_lines_of(mode, phrases, slip.as_ref());
        let spoken = spoken_text_of(mode, phrases);

        let mut selected_goal = 0.0;
        if beat.is_selected {
            selected_goal = SELECTED_SHARE;
        }
        let select = Transition::tween(SELECT_S, EASE_OUT_STRONG);
        let selected = use_moving_value(window, cx, selected_goal, &select, 0.0);
        let primary = theme().primary;
        let highlight = HighlightStyle {
            background_color: Some(primary.opacity(selected as f32)),
            ..HighlightStyle::default()
        };
        let end = beat.text.len();
        let has_highlight = selected > 0.0 && end > 0;
        let mut highlights = Vec::new();
        if has_highlight {
            highlights.push((0..end, highlight));
        }
        let typed = StyledText::new(beat.text).with_highlights(highlights);
        let layout = typed.layout().clone();

        let mut caret_look = Look::new()
            .absolute()
            .inset_0()
            .transition(Moves::OPACITY, 200, Curve::OutStrong)
            .opacity(f32::from(u8::from(shows_caret)));
        if is_blinking {
            caret_look = caret_look.animate(BLINK);
        }
        let caret = canvas(
            |_, _, _| (),
            move |_, (), window, _| paint_caret(&layout, end, primary, window),
        );

        div()
            .look(Look::new().relative().grid().max_w_full().text_left())
            .child(div().look(Look::new().sr_only()).child(spoken))
            .children(reserved.into_iter().enumerate().map(|(index, line)| {
                div()
                    .id(index)
                    .look(cn([line_look(), Look::new().invisible()]))
                    .child(line)
            }))
            .child(
                div()
                    .look(cn([line_look(), Look::new().relative()]))
                    .child(typed)
                    .child(div().look(caret_look).child(caret.size_full())),
            )
            .child(seen.probe())
    }
}

const LAST_HOLD_MS: u64 = 2400;

const PHRASES: [&str; 4] = ["standup", "design review", "launch", "retro"];

const LINE: [&str; 1] = ["Draft the release notes before Friday"];

const LEAST_HEIGHT: Pixels = px(144.0);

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

pub struct TextEffect01 {
    key: Key,
}

component!(TextEffect01);
ndekoui_gpui::default_new!(TextEffect01);

impl TextEffect01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffect01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = use_signal(window, cx, || TypewriterMode::Cycle);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(CYCLE_SHOWN_MS, move || mode.set(TypewriterMode::Retype)),
                AutoplayStep::new(RETYPE_SHOWN_MS, move || mode.set(TypewriterMode::Cycle)),
            ],
            AutoplayOptions::new()
                .loop_after(0.0)
                .on_reset(move || mode.set(TypewriterMode::Cycle)),
        );
        let kept = use_kept_height(window, cx);
        let current = mode.get();
        let is_cycling = current == TypewriterMode::Cycle;
        let sentence = Look::new()
            .flex()
            .flex_wrap()
            .text_2xl()
            .line_height(relative(1.25))
            .font_weight(FontWeight::SEMIBOLD)
            .at_container(px(448.0), |look| {
                look.text_3xl().line_height(relative(1.25))
            });

        div()
            .look(
                Look::new()
                    .container()
                    .relative()
                    .flex()
                    .min_h(kept.min_height().max(LEAST_HEIGHT))
                    .w_full()
                    .max_w(rems(34.0))
                    .flex_col()
                    .gap_5(),
            )
            .child(
                div()
                    .look(sentence)
                    .when(is_cycling, |line| {
                        line.child("Notes for every ")
                            .child(Typewriter::new(&PHRASES))
                    })
                    .when(!is_cycling, |line| {
                        line.child(
                            Typewriter::new(&LINE)
                                .mode(TypewriterMode::Retype)
                                .is_looping(true),
                        )
                    }),
            )
            .child(
                Segments::new()
                    .value(value_of(current))
                    .segments(modes())
                    .on_value_change(move |value: String| mode.set(mode_of(&value)))
                    .label("Typewriter")
                    .look(Look::new().self_start()),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
