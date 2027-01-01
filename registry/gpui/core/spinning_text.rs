use std::f32::consts::TAU;

use gpui::{Pixels, Role};
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::letters::LetterMove;
use ndekoui_gpui::motion::{
    Course, CubicBezier, Look as LetterLook, Transition, use_entrance, use_moving_value,
};
use ndekoui_gpui::prelude::*;

const LINEAR: CubicBezier = CubicBezier::new(0.0, 0.0, 1.0, 1.0);

const LETTER_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const FULL_TURN: f32 = 360.0;

const SHOWN: LetterLook = LetterLook {
    opacity: Some(1.0),
    ..LetterLook::NONE
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpinningTextVariants {
    pub hidden: LetterLook,
    pub visible: LetterLook,
    pub stagger: f64,
}

const STILL_LETTERS: SpinningTextVariants = SpinningTextVariants {
    hidden: SHOWN,
    visible: SHOWN,
    stagger: 0.0,
};

/// The part of the present turn, from 0 to 1.
fn turn_at(transition: &Transition, elapsed: f64) -> f32 {
    let course = Course::new(transition);
    let length = course.milliseconds();
    let has_no_length = length <= 0.0;
    if has_no_length {
        return 0.0;
    }
    course.share(elapsed % length) as f32
}

fn digit_width(font_size: Pixels, window: &Window) -> Pixels {
    let text_system = window.text_system();
    let font = window.text_style().font();
    let font_id = text_system.resolve_font(&font);
    let measured = text_system.ch_advance(font_id, font_size);
    measured.unwrap_or(font_size / 2.0)
}

pub struct SpinningText {
    key: Key,
    text: SharedString,
    duration: f64,
    look: Look,
    reverse: bool,
    font_size: f64,
    radius: f64,
    transition: Option<Transition>,
    variants: SpinningTextVariants,
}

component!(SpinningText);
ndekoui_gpui::default_new!(SpinningText);

impl SpinningText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            duration: 10.0,
            look: Look::new(),
            reverse: false,
            font_size: 1.0,
            radius: 5.0,
            transition: None,
            variants: STILL_LETTERS,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    /// The seconds of a full turn.
    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// In rems.
    pub fn font_size(mut self, font_size: f64) -> Self {
        self.font_size = font_size;
        self
    }

    /// In widths of a digit.
    pub fn radius(mut self, radius: f64) -> Self {
        self.radius = radius;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = Some(transition);
        self
    }

    pub fn variants(mut self, variants: SpinningTextVariants) -> Self {
        self.variants = variants;
        self
    }
}

impl RenderOnce for SpinningText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let has_entered = use_entrance(window, cx).get();
        let steady = Transition::tween(self.duration, LINEAR);
        let transition = self.transition.unwrap_or(steady);
        let elapsed = use_running_time(window, cx, !should_reduce_motion);
        let mut turned = turn_at(&transition, elapsed) * FULL_TURN;
        if self.reverse {
            turned = -turned;
        }
        if should_reduce_motion {
            turned = 0.0;
        }
        let font_size = window.rem_size() * self.font_size as f32;
        let characters: Vec<char> = self.text.chars().collect();
        let step = FULL_TURN / characters.len().max(1) as f32;
        let mut letters = Vec::new();
        for (index, character) in characters.into_iter().enumerate() {
            let letter = SpinningLetter {
                key: Key::here().named(index),
                character,
                angle: turned + step * index as f32,
                font_size,
                radius: self.radius as f32,
                variants: self.variants,
                delay: index as f64 * self.variants.stagger,
                has_entered,
            };
            letters.push(letter);
        }
        let look = Look::new().relative();
        div()
            .id("spinning-text")
            .role(Role::Label)
            .aria_label(self.text)
            .look(cn([look, self.look]))
            .children(letters)
    }
}

struct SpinningLetter {
    key: Key,
    character: char,
    /// Clockwise degrees from the top.
    angle: f32,
    font_size: Pixels,
    radius: f32,
    variants: SpinningTextVariants,
    delay: f64,
    has_entered: bool,
}

component!(SpinningLetter);

impl RenderOnce for SpinningLetter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let target = f64::from(u8::from(self.has_entered));
        let share = use_moving_value(window, cx, target, &LETTER_TRANSITION, self.delay);
        let hidden = LetterMove::of(&self.variants.hidden);
        let visible = LetterMove::of(&self.variants.visible);
        let mut moved = hidden.toward(&visible, share as f32);
        if should_reduce_motion {
            let opacity = moved.opacity;
            moved = LetterMove { opacity, ..visible };
        }
        let distance = digit_width(self.font_size, window) * self.radius;
        let radians = self.angle / FULL_TURN * TAU;
        let across = distance * radians.sin() + px(moved.x);
        let down = distance * -radians.cos() + px(moved.y);
        let is_blank = self.character.is_whitespace();
        let look = Look::new()
            .absolute()
            .top(relative(0.5))
            .left(relative(0.5))
            .text_size(self.font_size)
            .whitespace_nowrap()
            .translate_x_calc(-0.5, across)
            .translate_y_calc(-0.5, down)
            .rotate(self.angle + moved.turn)
            .scale_x(moved.scale_x)
            .scale_y(moved.scale_y)
            .opacity(moved.opacity);
        let letter = SharedString::from(self.character.to_string());
        div()
            .look(look)
            .when(!is_blank, |place| place.child(letter))
    }
}
