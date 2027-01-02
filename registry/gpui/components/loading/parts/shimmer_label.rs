use std::ops::Range;

use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::letters::{LetterMove, Letters, letter_parts};
use ndekoui_gpui::motion::{
    InViewOptions, PresenceMotion, PresenceRow, Target, Transition, use_in_view_within,
    use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

use super::loops::{Beat, beat, lap_at, value_at};

const LETTER_STEP_MS: f64 = 70.0;

const GLINT_RISE_MS: f64 = 140.0;

const GLINT_FALL_MS: f64 = 260.0;

const GLINT_PEAK: f64 = 0.85;

const PASS_REST_MS: f64 = 900.0;

const SINE: Curve = Curve::Bezier(0.37, 0.0, 0.63, 1.0);

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const RISE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    RISE
}

/// The letters the light passes over: every one but the spaces.
fn lit_letters_of(text: &str) -> Vec<Range<usize>> {
    letter_parts(text)
        .into_iter()
        .filter(|part| !text[part.clone()].trim().is_empty())
        .collect()
}

fn period_of(letter_count: usize) -> f64 {
    let sweep = letter_count as f64 * LETTER_STEP_MS;
    sweep + GLINT_RISE_MS + GLINT_FALL_MS + PASS_REST_MS
}

fn glint_of(period_ms: f64) -> [Beat; 4] {
    let lit_at = GLINT_RISE_MS / period_ms;
    let gone_at = (GLINT_RISE_MS + GLINT_FALL_MS) / period_ms;
    [
        beat(0.0, 0.0, SINE),
        beat(lit_at, GLINT_PEAK, SINE),
        beat(gone_at, 0.0, Curve::Linear),
        beat(1.0, 0.0, Curve::Linear),
    ]
}

/// A letter lit by the light, or left in the colour of the label.
fn lit(glint: f64) -> LetterMove {
    if glint <= 0.0 {
        return LetterMove::REST;
    }
    let base = theme().muted_foreground;
    let light = theme().foreground.opacity(glint as f32);
    LetterMove {
        color: Some(base.blend(light)),
        ..LetterMove::REST
    }
}

fn tone_of(is_done: bool) -> Hsla {
    if is_done {
        return theme().foreground;
    }
    theme().muted_foreground
}

struct ShimmerRow {
    key: Key,
    text: SharedString,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_looping: bool,
}

component!(ShimmerRow);

impl RenderOnce for ShimmerRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence, self.motion);
        let elapsed_ms = use_running_time(window, cx, self.is_looping);
        let parts = lit_letters_of(&self.text);
        let period_ms = period_of(parts.len());
        let glint = glint_of(period_ms);
        let is_looping = self.is_looping;
        let letters = Letters::new(self.text, parts, move |part| {
            if !is_looping {
                return LetterMove::REST;
            }
            let delay_ms = part.index as f64 * LETTER_STEP_MS;
            let lap = lap_at(elapsed_ms, period_ms, delay_ms);
            lit(value_at(&glint, lap))
        });
        div().look(presence.look()).child(letters).carried(presence)
    }
}

/// The words of a status, with a light that passes over their letters while the work goes on.
pub struct ShimmerLabel {
    key: Key,
    text: SharedString,
    is_done: bool,
    can_loop: bool,
    look: Look,
}

component!(ShimmerLabel);

impl ShimmerLabel {
    #[track_caller]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            key: Key::here(),
            text: text.into(),
            is_done: false,
            can_loop: false,
            look: Look::new(),
        }
    }

    pub fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }

    pub fn can_loop(mut self, can_loop: bool) -> Self {
        self.can_loop = can_loop;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ShimmerLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = presence_of(prefers_reduced_motion(cx));
        let view = use_in_view_within(window, cx, InViewOptions::default());
        let is_looping = self.can_loop && view.is_in_view();
        let list = use_swap(window, cx, &self.text, SharedString::clone);
        let rows = list.rows().into_iter().map(|row| {
            let shimmer_row = ShimmerRow {
                key: Key::here(),
                text: row.item,
                presence: row.presence,
                motion,
                is_looping,
            };
            shimmer_row.key(row.key)
        });
        let label = Look::new()
            .relative()
            .min_w_0()
            .text_color(tone_of(self.is_done))
            .transition(Moves::COLORS, 200, Curve::Default);
        div()
            .look(cn([label, self.look]))
            .children(rows)
            .child(view.probe())
    }
}
