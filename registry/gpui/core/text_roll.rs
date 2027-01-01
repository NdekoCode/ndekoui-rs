use gpui::point;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::letters::{LetterMove, LetterPart, Letters, letter_parts};
use ndekoui_gpui::motion::{Course, CubicBezier, Look as LetterLook, Transition};
use ndekoui_gpui::prelude::*;

const EASE_IN: CubicBezier = CubicBezier::new(0.42, 0.0, 1.0, 1.0);

const DEFAULT_TRANSITION: Transition = Transition::tween(0.5, EASE_IN);

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// The line each face turns around, in shares of the height of the letter.
const LEAVING_AXIS: f32 = 0.25;

const ARRIVING_AXIS: f32 = 1.0;

const FACING: LetterLook = LetterLook {
    rotate_x: Some(0.0),
    ..LetterLook::NONE
};

const TURNED_AWAY: LetterLook = LetterLook {
    rotate_x: Some(90.0),
    ..LetterLook::NONE
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextRollFace {
    pub initial: LetterLook,
    pub animate: LetterLook,
}

impl TextRollFace {
    /// The turn is shared in degrees, then seen from the front.
    fn move_at(&self, share: f64) -> LetterMove {
        let from = LetterMove::of(&self.initial);
        let to = LetterMove::of(&self.animate);
        let from_tilt = self.initial.rotate_x.unwrap_or(0.0);
        let to_tilt = self.animate.rotate_x.unwrap_or(0.0);
        let tilt = from_tilt + (to_tilt - from_tilt) * share;
        let seen = tilt.to_radians().cos() as f32;
        let mut moved = from.toward(&to, share as f32);
        moved.scale_y = moved.scale_x * seen.max(0.0);
        moved
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextRollVariants {
    pub enter: TextRollFace,
    pub exit: TextRollFace,
}

const ROLL: TextRollVariants = TextRollVariants {
    enter: TextRollFace {
        initial: FACING,
        animate: TURNED_AWAY,
    },
    exit: TextRollFace {
        initial: TURNED_AWAY,
        animate: FACING,
    },
};

fn default_enter_delay(index: usize) -> f64 {
    index as f64 * 0.1
}

fn default_exit_delay(index: usize) -> f64 {
    index as f64 * 0.1 + 0.2
}

fn delay_of(
    get_delay: Option<&Callback<usize, f64>>,
    default: fn(usize) -> f64,
    index: usize,
) -> f64 {
    let Some(get_delay) = get_delay else {
        return default(index);
    };
    get_delay.call(index)
}

fn timed(transition: Transition, duration: f64) -> Transition {
    match transition {
        Transition::Tween { ease, .. } => Transition::tween(duration, ease),
        other => other,
    }
}

pub struct TextRoll {
    key: Key,
    text: SharedString,
    duration: f64,
    get_enter_delay: Option<Callback<usize, f64>>,
    get_exit_delay: Option<Callback<usize, f64>>,
    look: Look,
    transition: Transition,
    variants: TextRollVariants,
    on_animation_complete: Option<EventHandler<()>>,
}

component!(TextRoll);
ndekoui_gpui::default_new!(TextRoll);

impl TextRoll {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            duration: 0.5,
            get_enter_delay: None,
            get_exit_delay: None,
            look: Look::new(),
            transition: DEFAULT_TRANSITION,
            variants: ROLL,
            on_animation_complete: None,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn get_enter_delay(mut self, get_delay: impl Fn(usize) -> f64 + 'static) -> Self {
        self.get_enter_delay = Some(Callback::new(get_delay));
        self
    }

    pub fn get_exit_delay(mut self, get_delay: impl Fn(usize) -> f64 + 'static) -> Self {
        self.get_exit_delay = Some(Callback::new(get_delay));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = transition;
        self
    }

    pub fn variants(mut self, variants: TextRollVariants) -> Self {
        self.variants = variants;
        self
    }

    pub fn on_animation_complete(mut self, handler: impl Fn(()) + 'static) -> Self {
        self.on_animation_complete = Some(Callback::new(handler));
        self
    }
}

/// One of the two texts, whose letters turn around the same line.
fn face_text(
    text: SharedString,
    face: TextRollFace,
    axis: f32,
    courses: Vec<Course>,
    elapsed: f64,
) -> Letters {
    let parts = letter_parts(&text);
    let draw = move |part: LetterPart| {
        let share = courses[part.index].share(elapsed);
        let height = part.bounds.size.height * axis;
        let pivot = point(part.bounds.center().x, part.bounds.top() + height);
        LetterMove {
            pivot: Some(pivot),
            ..face.move_at(share)
        }
    };
    Letters::new(text, parts, draw)
}

impl RenderOnce for TextRoll {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let transition = timed(self.transition, self.duration);
        let count = self.text.chars().count();
        let mut leaving = Vec::new();
        let mut arriving = Vec::new();
        let mut longest_ms = 0.0_f64;
        for index in 0..count {
            let enter_delay = delay_of(self.get_enter_delay.as_ref(), default_enter_delay, index);
            let exit_delay = delay_of(self.get_exit_delay.as_ref(), default_exit_delay, index);
            let leaves = Course::delayed(&transition, enter_delay);
            let arrives = Course::delayed(&transition, exit_delay);
            longest_ms = longest_ms.max(leaves.milliseconds());
            longest_ms = longest_ms.max(arrives.milliseconds());
            leaving.push(leaves);
            arriving.push(arrives);
        }
        let last_exit_delay = count
            .checked_sub(1)
            .map(|last| delay_of(self.get_exit_delay.as_ref(), default_exit_delay, last));
        let on_animation_complete = self.on_animation_complete;
        use_cleanup_effect(window, cx, move || {
            let Some(on_animation_complete) = on_animation_complete.clone() else {
                return;
            };
            let Some(delay) = last_exit_delay else {
                return;
            };
            let delay_ms = delay * MILLISECONDS_PER_SECOND;
            let total_ms = delay_ms + transition.milliseconds();
            let timeout = start_timeout(move || on_animation_complete.call(()), total_ms as u64);
            on_cleanup(move || timeout.clear());
        });
        let is_over = use_hook(window, cx, || CopyValue::new(false));
        let is_rolling = !should_reduce_motion && !is_over.get();
        let mut elapsed = use_running_time(window, cx, is_rolling);
        is_over.set(elapsed >= longest_ms);
        if should_reduce_motion {
            elapsed = longest_ms;
        }
        let text = self.text;
        let leaving_text = face_text(
            text.clone(),
            self.variants.enter,
            LEAVING_AXIS,
            leaving,
            elapsed,
        );
        let arriving_text = face_text(text, self.variants.exit, ARRIVING_AXIS, arriving, elapsed);
        let over = Look::new().absolute().inset_0();
        div()
            .look(cn([Look::new().relative(), self.look]))
            .child(leaving_text)
            .child(div().look(over).child(arriving_text))
    }
}
