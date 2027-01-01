use ndekoui_gpui::effect::{Timer, start_interval};
use ndekoui_gpui::motion::{
    Carry, CubicBezier, InViewOptions, PresenceMotion, PresenceRow, Target, Transition,
    use_in_view_within, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

pub use ndekoui_gpui::motion::WordRollDirection as WordRotateDirection;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const TURN_IN: Transition = Transition::tween(0.5, EASE_OUT_STRONG);

const TURN_OUT: Transition = Transition::tween(0.35, EASE_OUT_STRONG);

const TURN_OUT_FADE: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FADE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FADE_OUT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const FACING: &str = "translateY(0%)";

const LOWER_SIDE: &str = "translateY(55%)";

const UPPER_SIDE: &str = "translateY(-55%)";

const BLURRED: &str = "blur(4px)";

const SHARP: &str = "blur(0px)";

const LOWER: &[(&str, &str)] = &[("transform", LOWER_SIDE), ("filter", BLURRED)];

const UPPER: &[(&str, &str)] = &[("transform", UPPER_SIDE), ("filter", BLURRED)];

const SHOWN: Target = Target {
    opacity: Some(1.0),
    css: &[("transform", FACING), ("filter", SHARP)],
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

const FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: FADE_IN,
    delay: 0.0,
    exit_transition: FADE_OUT,
    exit_delay: 0.0,
};

const DEFAULT_INTERVAL: f64 = 2.5;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

#[derive(Clone)]
struct ShownWord {
    index: usize,
    text: String,
}

fn key_of_shown(shown: &ShownWord) -> usize {
    shown.index
}

fn arriving_side_of(direction: WordRotateDirection) -> &'static [(&'static str, &'static str)] {
    if direction == WordRotateDirection::Down {
        return UPPER;
    }
    LOWER
}

fn leaving_side_of(direction: WordRotateDirection) -> &'static [(&'static str, &'static str)] {
    if direction == WordRotateDirection::Down {
        return LOWER;
    }
    UPPER
}

fn motion_of(direction: WordRotateDirection, should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    let initial = Target {
        opacity: Some(0.0),
        css: arriving_side_of(direction),
        ..Target::NONE
    };
    let exit = Target {
        opacity: Some(0.0),
        opacity_transition: Some(TURN_OUT_FADE),
        css: leaving_side_of(direction),
        ..Target::NONE
    };
    PresenceMotion {
        initial,
        animate: SHOWN,
        exit,
        transition: TURN_IN,
        delay: 0.0,
        exit_transition: TURN_OUT,
        exit_delay: 0.0,
    }
}

fn current_index_of(index: usize, count: usize) -> usize {
    let slot_count = count.max(1);
    index % slot_count
}

fn next_index_of(index: usize, count: usize) -> usize {
    let current = current_index_of(index, count);
    let following = current + 1;
    following % count
}

fn interval_ms_of(seconds: f64) -> u64 {
    let milliseconds = seconds * MILLISECONDS_PER_SECOND;
    milliseconds.round() as u64
}

fn turn_key_of(is_turning: bool, interval_ms: u64, count: usize) -> Option<(u64, usize)> {
    if !is_turning {
        return None;
    }
    Some((interval_ms, count))
}

fn spoken_text_of(words: &[String], accessible_text: Option<SharedString>) -> SharedString {
    if let Some(accessible_text) = accessible_text {
        return accessible_text;
    }
    let joined = words.join(", ");
    SharedString::from(joined)
}

pub struct WordRotate {
    key: Key,
    words: Vec<String>,
    interval: f64,
    direction: WordRotateDirection,
    paused: bool,
    pause_on_hover: bool,
    on_index_change: Option<EventHandler<usize>>,
    accessible_text: Option<SharedString>,
    look: Look,
}

component!(WordRotate);
ndekoui_gpui::default_new!(WordRotate);

impl WordRotate {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            words: Vec::new(),
            interval: DEFAULT_INTERVAL,
            direction: WordRotateDirection::default(),
            paused: false,
            pause_on_hover: true,
            on_index_change: None,
            accessible_text: None,
            look: Look::new(),
        }
    }

    pub fn words(mut self, words: Vec<String>) -> Self {
        self.words = words;
        self
    }

    pub fn interval(mut self, interval: f64) -> Self {
        self.interval = interval;
        self
    }

    pub fn direction(mut self, direction: WordRotateDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    pub fn pause_on_hover(mut self, pause_on_hover: bool) -> Self {
        self.pause_on_hover = pause_on_hover;
        self
    }

    pub fn on_index_change(mut self, handler: impl Fn(usize) + 'static) -> Self {
        self.on_index_change = Some(Callback::new(handler));
        self
    }

    pub fn accessible_text(mut self, accessible_text: impl Into<SharedString>) -> Self {
        self.accessible_text = Some(accessible_text.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for WordRotate {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let view = use_in_view_within(window, cx, InViewOptions::default());
        let is_window_visible = use_document_visible(window, cx);
        let index = use_signal(window, cx, || 0_usize);
        let is_hovered = use_signal(window, cx, || false);
        let turn_key = use_hook(window, cx, || CopyValue::new(None::<(u64, usize)>));
        let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
        let count = self.words.len();
        let current_index = current_index_of(index.get(), count);
        let has_several_words = count > 1;
        let is_held_by_pointer = self.pause_on_hover && is_hovered.get();
        let is_on_screen = view.is_in_view() && is_window_visible.get();
        let is_held = self.paused || is_held_by_pointer;
        let is_turning = has_several_words && is_on_screen && !is_held;
        let interval_ms = interval_ms_of(self.interval);
        let key = turn_key_of(is_turning, interval_ms, count);
        let on_index_change = self.on_index_change;
        use_reactive_effect(window, cx, key, move |key| {
            let is_same = *turn_key.peek() == key;
            if is_same {
                return;
            }
            turn_key.set(key);
            let stopped = timer.write().take();
            if let Some(stopped) = stopped {
                stopped.clear();
            }
            if key.is_none() {
                return;
            }
            let on_index_change = on_index_change.clone();
            let turn_to_next = move || {
                let next = next_index_of(*index.peek(), count);
                index.set(next);
                if let Some(on_index_change) = &on_index_change {
                    on_index_change.call(next);
                }
            };
            let started = start_interval(turn_to_next, interval_ms);
            timer.set(Some(started));
        });
        let text = self.words.get(current_index).cloned();
        let shown = ShownWord {
            index: current_index,
            text: text.unwrap_or_default(),
        };
        let swap = use_swap(window, cx, &shown, key_of_shown);
        if count == 0 {
            return div().into_any_element();
        }
        let motion = motion_of(self.direction, should_reduce_motion);
        let mut faces = Vec::new();
        for row in swap.rows() {
            let face = DrumFace {
                key: Key::here().named(row.key),
                presence: row.presence,
                motion,
                word: SharedString::from(row.item.text),
            };
            faces.push(face);
        }
        let spoken_text = spoken_text_of(&self.words, self.accessible_text);
        let drum = AnimatedSize::new()
            .r#as(AnimatedSizeAs::Span)
            .axis(SizeAxis::Width)
            .content_look(Look::new().relative())
            .children(faces);
        let look = Look::new().relative().flex().w_fit().items_baseline();
        div()
            .id("word-rotate")
            .on_hover(move |is_over, _, _| is_hovered.set(*is_over))
            .look(cn([look, self.look]))
            .child(div().look(Look::new().sr_only()).child(spoken_text))
            .child(drum)
            .child(view.probe())
            .into_any_element()
    }
}

struct DrumFace {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    word: SharedString,
}

component!(DrumFace);

impl RenderOnce for DrumFace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence, self.motion);
        let look = Look::new().whitespace_nowrap();
        div()
            .look(cn([look, presence.look()]))
            .child(self.word)
            .carried(presence)
    }
}
