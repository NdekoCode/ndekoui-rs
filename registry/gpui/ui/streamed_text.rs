#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::f64::consts::TAU;
use std::ops::Range;

use gpui::{
    Bounds, HighlightStyle, Pixels, Point, StyledText, TextLayout, canvas, fill, point, size,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::theme;
use ndekoui_gpui::time::{Ticker, now_ms};

use crate::components::lib::words::{leading_space_of, words_of};

const FADE_MS: u32 = 300;

const PULSE_MS: f64 = 2000.0;

const CARET_WIDTH: Pixels = px(2.0);

const CARET_GAP: Pixels = px(2.0);

const CARET_DROP: f32 = 0.2;

fn shown_word() -> Look {
    Look::new()
        .relative()
        .opacity(1.0)
        .transition(Moves::OPACITY, 300, Curve::OutStrong)
        .starting(|look| look.opacity(0.0))
}

fn waiting_word() -> Look {
    Look::new().opacity(0.0)
}

async fn tick(count: Signal<usize>, total: usize, step_ms: u32, per_step: usize) {
    let delay_ms = u64::from(step_ms);
    let mut ticker = Ticker::every_ms(delay_ms);
    while ticker.next().await {
        let next = *count.peek() + per_step;
        count.set(next.min(total));
    }
}

fn stop(ticker: CopyValue<Option<Task>>) {
    let running = ticker.write().take();
    if let Some(task) = running {
        task.cancel();
    }
}

#[track_caller]
pub fn use_revealed_count(
    window: &mut Window,
    cx: &mut App,
    total: usize,
    is_running: bool,
    step_ms: u32,
    per_step: usize,
) -> usize {
    let count = use_signal(window, cx, || 0_usize);
    let current = count.get();
    let is_below_total = current < total;
    let is_ticking = is_running && is_below_total;
    let ticker = use_hook(window, cx, || CopyValue::new(None::<Task>));
    let dependencies = (is_ticking, total, step_ms, per_step);
    use_reactive_effect(
        window,
        cx,
        dependencies,
        move |(is_ticking, total, step_ms, per_step)| {
            stop(ticker);
            if !is_ticking {
                return;
            }
            let task = spawn(tick(count, total, step_ms, per_step));
            ticker.set(Some(task));
        },
    );
    use_drop(window, cx, move || stop(ticker));
    current
}

pub fn shown_count_of(is_streaming: bool, count: usize, total: usize) -> usize {
    if is_streaming {
        return count;
    }
    total
}

pub fn ink_class_of(is_streaming: bool, is_shown: bool) -> Option<Look> {
    if !is_streaming {
        return None;
    }
    if is_shown {
        return Some(shown_word());
    }
    Some(waiting_word())
}

pub struct StreamCaret {
    key: Key,
}

component!(StreamCaret);
ndekoui_gpui::default_new!(StreamCaret);

impl StreamCaret {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for StreamCaret {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = Look::new()
            .absolute()
            .left(relative(1.0))
            .ml(CARET_GAP)
            .w(CARET_WIDTH)
            .rounded_full()
            .bg(theme().foreground.opacity(0.5))
            .animate(Animation::Pulse)
            .using(|look, vars| {
                let letter = vars.em(1.0);
                look.top(letter * CARET_DROP).h(letter)
            });
        div().look(look)
    }
}

/// Where the caret stands after the last word shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaretPlace {
    AfterWord,
    AfterSpace,
}

impl CaretPlace {
    fn gap(self) -> Pixels {
        match self {
            Self::AfterWord => CARET_GAP,
            Self::AfterSpace => px(0.0),
        }
    }
}

fn pulse_at(now: f64) -> f32 {
    let turn = now % PULSE_MS / PULSE_MS;
    let wave = (turn * TAU).cos();
    let opacity = 0.75 + 0.25 * wave;
    opacity as f32
}

fn paint_caret(at: Point<Pixels>, pulse: f32, window: &mut Window) {
    let rem_size = window.rem_size();
    let letter = window.text_style().font_size.to_pixels(rem_size);
    let line_height = window.line_height();
    let drop = (line_height - letter) / 2.0;
    let color = theme().foreground.opacity(0.5 * pulse);
    let bounds = Bounds {
        origin: point(at.x, at.y + drop),
        size: size(CARET_WIDTH, letter),
    };
    let caret = fill(bounds, color).corner_radii(CARET_WIDTH);
    window.paint_quad(caret);
}

fn caret_of(layout: TextLayout, index: usize, place: CaretPlace, pulse: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let end = layout.position_for_index(index);
            let Some(end) = end else {
                return;
            };
            let at = point(end.x + place.gap(), end.y);
            paint_caret(at, pulse, window);
        },
    )
    .absolute()
    .size_0()
}

/// Remembers when each piece came, and says how visible it is now.
#[derive(Clone, Default)]
struct Arrivals(Vec<f64>);

impl Arrivals {
    fn note(&mut self, shown: usize, now: f64, step_ms: u32) {
        self.0.truncate(shown);
        while self.0.len() < shown {
            let index = self.0.len() as f64;
            let delay = index * f64::from(step_ms);
            self.0.push(now + delay);
        }
    }

    fn faded_at(&self, index: usize, now: f64, fade_ms: u32) -> f32 {
        let Some(arrival) = self.0.get(index) else {
            return 1.0;
        };
        let elapsed = now - arrival;
        let share = elapsed / f64::from(fade_ms.max(1));
        let left = 1.0 - share.clamp(0.0, 1.0);
        let eased = left.powi(4);
        eased as f32
    }
}

/// One text whose pieces fade in as they come, without ever moving the ones already there.
pub struct FadingText {
    key: Key,
    pieces: Vec<String>,
    shown: usize,
    fades: bool,
    fade_ms: u32,
    step_ms: u32,
    caret: Option<CaretPlace>,
    look: Look,
}

component!(FadingText);
ndekoui_gpui::default_new!(FadingText);

impl FadingText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            pieces: Vec::new(),
            shown: 0,
            fades: true,
            fade_ms: FADE_MS,
            step_ms: 0,
            caret: None,
            look: Look::new(),
        }
    }

    pub fn pieces(mut self, pieces: Vec<String>) -> Self {
        self.pieces = pieces;
        self
    }

    pub fn shown(mut self, shown: usize) -> Self {
        self.shown = shown;
        self
    }

    pub fn fades(mut self, fades: bool) -> Self {
        self.fades = fades;
        self
    }

    pub fn fade_ms(mut self, fade_ms: u32) -> Self {
        self.fade_ms = fade_ms;
        self
    }

    pub fn step_ms(mut self, step_ms: u32) -> Self {
        self.step_ms = step_ms;
        self
    }

    pub fn caret(mut self, caret: Option<CaretPlace>) -> Self {
        self.caret = caret;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for FadingText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let arrivals = use_hook(window, cx, || CopyValue::new(Arrivals::default()));
        let now = now_ms();
        let shown = self.shown.min(self.pieces.len());
        arrivals.with_mut(|arrivals| arrivals.note(shown, now, self.step_ms));
        let mut text = String::new();
        let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
        let mut caret_index = 0;
        let mut is_fading = false;
        for (index, piece) in self.pieces.iter().enumerate() {
            let start = text.len();
            text.push_str(piece);
            let end = text.len();
            let is_shown = index < shown;
            if is_shown {
                caret_index = end;
            }
            let mut faded = arrivals.peek().faded_at(index, now, self.fade_ms);
            let jumps = is_shown && should_reduce_motion;
            if !self.fades || jumps {
                faded = 0.0;
            }
            if faded <= 0.0 {
                continue;
            }
            if is_shown {
                is_fading = true;
            }
            let ink = HighlightStyle {
                fade_out: Some(faded),
                ..HighlightStyle::default()
            };
            highlights.push((start..end, ink));
        }
        let mut pulse = 1.0;
        if !should_reduce_motion {
            pulse = pulse_at(now);
        }
        let is_pulsing = self.caret.is_some() && !should_reduce_motion;
        if is_fading || is_pulsing {
            window.request_animation_frame();
        }
        let text = SharedString::from(text);
        let styled = StyledText::new(text.clone()).with_highlights(highlights);
        let layout = styled.layout().clone();
        let caret = self
            .caret
            .map(|place| caret_of(layout, caret_index, place, pulse));
        div()
            .relative()
            .look(self.look)
            .child(breaking(text, styled))
            .children(caret)
    }
}

fn spaced_words_of(words: Vec<String>) -> Vec<String> {
    let mut pieces = Vec::new();
    for (index, word) in words.into_iter().enumerate() {
        let space = leading_space_of(index);
        pieces.push(format!("{space}{word}"));
    }
    pieces
}

fn arrived_words_of(words: Vec<String>, shown: usize) -> Vec<String> {
    let arrived = words.into_iter().take(shown);
    arrived.map(|word| format!("{word} ")).collect()
}

pub struct StreamedWords {
    key: Key,
    words: Vec<String>,
    shown: usize,
    is_streaming: bool,
    keeps_place: bool,
    look: Look,
}

component!(StreamedWords);
ndekoui_gpui::default_new!(StreamedWords);

impl StreamedWords {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            words: Vec::new(),
            shown: 0,
            is_streaming: false,
            keeps_place: true,
            look: Look::new(),
        }
    }

    pub fn words(mut self, words: Vec<String>) -> Self {
        self.words = words;
        self
    }

    pub fn shown(mut self, shown: usize) -> Self {
        self.shown = shown;
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn keeps_place(mut self, keeps_place: bool) -> Self {
        self.keeps_place = keeps_place;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for StreamedWords {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let is_streaming = self.is_streaming;
        let text = FadingText::new().look(self.look);
        if !self.keeps_place {
            let pieces = arrived_words_of(self.words, self.shown);
            let shown = pieces.len();
            let caret = is_streaming.then_some(CaretPlace::AfterSpace);
            return text.pieces(pieces).shown(shown).caret(caret);
        }
        let has_caret = is_streaming && self.shown > 0;
        let caret = has_caret.then_some(CaretPlace::AfterWord);
        text.pieces(spaced_words_of(self.words))
            .shown(self.shown)
            .fades(is_streaming)
            .caret(caret)
    }
}

pub struct StreamedText {
    key: Key,
    text: SharedString,
    is_streaming: bool,
    is_active: bool,
    word_ms: u32,
}

component!(StreamedText);
ndekoui_gpui::default_new!(StreamedText);

impl StreamedText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            is_streaming: false,
            is_active: false,
            word_ms: 0,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn word_ms(mut self, word_ms: u32) -> Self {
        self.word_ms = word_ms;
        self
    }
}

impl RenderOnce for StreamedText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = words_of(&self.text);
        let total = words.len();
        let is_streaming = self.is_streaming;
        let is_running = is_streaming && self.is_active;
        let count = use_revealed_count(window, cx, total, is_running, self.word_ms, 1);
        let shown = shown_count_of(is_streaming, count, total);
        StreamedWords::new()
            .words(words)
            .shown(shown)
            .is_streaming(is_streaming)
    }
}

pub struct StreamedInk {
    key: Key,
    text: SharedString,
    is_streaming: bool,
    word_ms: u32,
}

component!(StreamedInk);
ndekoui_gpui::default_new!(StreamedInk);

impl StreamedInk {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            is_streaming: false,
            word_ms: 0,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn word_ms(mut self, word_ms: u32) -> Self {
        self.word_ms = word_ms;
        self
    }
}

impl RenderOnce for StreamedInk {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let words: Vec<String> = self.text.split(' ').map(String::from).collect();
        let pieces = spaced_words_of(words);
        let shown = pieces.len();
        FadingText::new()
            .pieces(pieces)
            .shown(shown)
            .fades(self.is_streaming)
            .step_ms(self.word_ms)
    }
}
