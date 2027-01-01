use std::ops::Range;

use ndekoui_gpui::js_sin;
use ndekoui_gpui::letters::{LetterMove, LetterPart, Letters, letter_parts};
use ndekoui_gpui::motion::{Carry, Course, CubicBezier, Transition, use_ancestor_activity};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

#[allow(dead_code, reason = "an app uses only some of the directions")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Text3DFlipDirection {
    #[default]
    Up,
    Down,
    Left,
    Right,
}

#[allow(dead_code, reason = "an app uses only some of the orders")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Text3DFlipStaggerFrom {
    #[default]
    First,
    Last,
    Center,
    Random,
    Index(usize),
}

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const RETURN_SPEED: f64 = 0.7;

const RETURN_STAGGER: f64 = 0.6;

const FADE: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

/// The letter is the face of a block: half of its depth, in line heights, then in font sizes.
const VERTICAL_DEPTH: f32 = 0.5;

const HORIZONTAL_DEPTH: f32 = 0.3;

const QUARTER_TURN: f32 = 90.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Face {
    Front,
    Back,
}

fn shuffled_rank_of(index: usize, last_index: f64) -> f64 {
    let position = index as f64 + 1.0;
    let angle = position * 12.9898;
    let wave = js_sin(angle) * 43758.5453;
    let fraction = wave - wave.floor();
    let spread = last_index.max(0.0);
    fraction * spread
}

fn rank_of(index: usize, count: usize, from: Text3DFlipStaggerFrom) -> f64 {
    let place = index as f64;
    let last_index = count as f64 - 1.0;
    match from {
        Text3DFlipStaggerFrom::First => place,
        Text3DFlipStaggerFrom::Last => last_index - place,
        Text3DFlipStaggerFrom::Center => {
            let middle = last_index / 2.0;
            (place - middle).abs()
        }
        Text3DFlipStaggerFrom::Random => shuffled_rank_of(index, last_index),
        Text3DFlipStaggerFrom::Index(first) => {
            let distance = index.abs_diff(first);
            distance as f64
        }
    }
}

/// Every letter but the spaces.
fn turning_parts(text: &str) -> Vec<Range<usize>> {
    let mut parts = letter_parts(text);
    parts.retain(|part| &text[part.clone()] != " ");
    parts
}

/// One quarter turn of the letters, from where each of them was.
#[derive(Clone, Debug, PartialEq)]
struct FlipRun {
    is_flipped: bool,
    started_at: Option<f64>,
    from: Vec<f64>,
}

#[derive(Clone, Copy)]
struct FlipPace {
    stagger_from: Text3DFlipStaggerFrom,
    stagger: f64,
    duration: f64,
    should_reduce_motion: bool,
}

impl FlipPace {
    fn course_of(&self, index: usize, count: usize, is_flipped: bool) -> Course {
        if self.should_reduce_motion {
            return Course::new(&FADE);
        }
        let rank = rank_of(index, count, self.stagger_from);
        let mut duration = self.duration;
        let mut stagger = self.stagger;
        if !is_flipped {
            duration *= RETURN_SPEED;
            stagger *= RETURN_STAGGER;
        }
        let turn = Transition::tween(duration, EASE_OUT_STRONG);
        Course::delayed(&turn, rank * stagger)
    }
}

/// How far each letter is turned: 0 shows the front, 1 the back.
#[track_caller]
fn use_flip(
    window: &mut Window,
    cx: &mut App,
    is_flipped: bool,
    count: usize,
    pace: FlipPace,
) -> Vec<f64> {
    let side = f64::from(u8::from(is_flipped));
    let run = use_hook(window, cx, || {
        CopyValue::new(FlipRun {
            is_flipped,
            started_at: None,
            from: vec![side; count],
        })
    });
    let now = now_ms();
    let shares_of = |run: &FlipRun| {
        let target = f64::from(u8::from(run.is_flipped));
        let mut shares = Vec::new();
        let mut is_moving = false;
        for index in 0..count {
            let from = run.from.get(index).copied().unwrap_or(target);
            let Some(started_at) = run.started_at else {
                shares.push(target);
                continue;
            };
            let course = pace.course_of(index, count, run.is_flipped);
            let elapsed = now - started_at;
            is_moving = is_moving || !course.is_over(elapsed);
            shares.push(from + (target - from) * course.share(elapsed));
        }
        (shares, is_moving)
    };
    let has_turned = run.peek().is_flipped != is_flipped;
    if has_turned {
        let (from, _) = shares_of(&run.peek());
        run.set(FlipRun {
            is_flipped,
            started_at: Some(now),
            from,
        });
    }
    let (shares, is_moving) = shares_of(&run.peek());
    if is_moving {
        window.request_animation_frame();
    } else {
        run.write().started_at = None;
    }
    shares
}

/// The face of a turning block, seen from the front.
fn face_move(
    face: Face,
    share: f64,
    part: LetterPart,
    direction: Text3DFlipDirection,
) -> LetterMove {
    let mut away = share as f32;
    let mut side = 1.0;
    if face == Face::Back {
        away = 1.0 - away;
        side = -1.0;
    }
    let angle = (away * QUARTER_TURN).to_radians();
    let shown = angle.cos();
    let gone = angle.sin() * side;
    let line_height = f32::from(part.bounds.size.height);
    let font_size = f32::from(part.font_size);
    let down = gone * line_height * VERTICAL_DEPTH;
    let across = gone * font_size * HORIZONTAL_DEPTH;
    let upright = LetterMove {
        scale_y: shown,
        ..LetterMove::REST
    };
    let sideways = LetterMove {
        scale_x: shown,
        ..LetterMove::REST
    };
    match direction {
        Text3DFlipDirection::Up => LetterMove {
            y: -down,
            ..upright
        },
        Text3DFlipDirection::Down => LetterMove { y: down, ..upright },
        Text3DFlipDirection::Left => LetterMove {
            x: -across,
            ..sideways
        },
        Text3DFlipDirection::Right => LetterMove {
            x: across,
            ..sideways
        },
    }
}

fn fading_move(face: Face, share: f64) -> LetterMove {
    let mut opacity = share as f32;
    if face == Face::Front {
        opacity = 1.0 - opacity;
    }
    LetterMove {
        opacity,
        ..LetterMove::REST
    }
}

pub struct Text3DFlip {
    key: Key,
    text: SharedString,
    look: Look,
    text_look: Look,
    back_look: Look,
    direction: Text3DFlipDirection,
    stagger_from: Text3DFlipStaggerFrom,
    stagger: f64,
    duration: f64,
    flipped: Option<bool>,
}

component!(Text3DFlip);
ndekoui_gpui::default_new!(Text3DFlip);

impl Text3DFlip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            look: Look::new(),
            text_look: Look::new(),
            back_look: Look::new(),
            direction: Text3DFlipDirection::default(),
            stagger_from: Text3DFlipStaggerFrom::default(),
            stagger: 0.03,
            duration: 0.5,
            flipped: None,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn text_look(mut self, text_look: Look) -> Self {
        self.text_look = text_look;
        self
    }

    pub fn back_look(mut self, back_look: Look) -> Self {
        self.back_look = back_look;
        self
    }

    pub fn direction(mut self, direction: Text3DFlipDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn stagger_from(mut self, stagger_from: Text3DFlipStaggerFrom) -> Self {
        self.stagger_from = stagger_from;
        self
    }

    pub fn stagger(mut self, stagger: f64) -> Self {
        self.stagger = stagger;
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn flipped(mut self, flipped: bool) -> Self {
        self.flipped = Some(flipped);
        self
    }
}

impl RenderOnce for Text3DFlip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let activity = use_ancestor_activity(window, cx, self.flipped.is_none());
        let is_active = activity.is_hovered.get() || activity.is_focused.get();
        let is_flipped = self.flipped.unwrap_or(is_active);
        let parts = turning_parts(&self.text);
        let pace = FlipPace {
            stagger_from: self.stagger_from,
            stagger: self.stagger,
            duration: self.duration,
            should_reduce_motion,
        };
        let shares = use_flip(window, cx, is_flipped, parts.len(), pace);
        let direction = self.direction;
        let text = self.text;
        let face_of = |face: Face| {
            let shares = shares.clone();
            let draw = move |part: LetterPart| {
                let share = shares.get(part.index).copied().unwrap_or(0.0);
                if should_reduce_motion {
                    return fading_move(face, share);
                }
                face_move(face, share, part, direction)
            };
            Letters::new(text.clone(), parts.clone(), draw)
        };
        let back_look = Look::new().absolute().inset_0();
        div()
            .look(cn([Look::new().relative(), self.look]))
            .child(div().look(self.text_look).child(face_of(Face::Front)))
            .child(
                div()
                    .look(cn([back_look, self.back_look]))
                    .child(face_of(Face::Back)),
            )
            .carried(activity)
    }
}
