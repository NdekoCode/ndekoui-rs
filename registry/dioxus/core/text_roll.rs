use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::motion::{CubicBezier, Look, Transition, use_entrance};
use ndekoui_dioxus::use_prefers_reduced_motion;

/// motion's `easeIn`.
const EASE_IN: CubicBezier = CubicBezier::new(0.42, 0.0, 1.0, 1.0);

/// Only its ease counts: `duration` gives the length of a tween.
const DEFAULT_TRANSITION: Transition = Transition::tween(0.5, EASE_IN);

const NO_BREAK_SPACE: &str = "\u{a0}";

const LETTER_CLASS: &str =
    "relative inline-block [width:auto] [perspective:10000px] [transform-style:preserve-3d]";

const LEAVING_CLASS: &str =
    "absolute inline-block [transform-origin:50%_25%] [backface-visibility:hidden]";

const ARRIVING_CLASS: &str =
    "absolute inline-block [transform-origin:50%_100%] [backface-visibility:hidden]";

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

const FACING: Look = Look {
    rotate_x: Some(0.0),
    ..Look::NONE
};

const TURNED_AWAY: Look = Look {
    rotate_x: Some(90.0),
    ..Look::NONE
};

/// Where one of a letter's two faces starts, and where it goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextRollFace {
    pub initial: Look,
    pub animate: Look,
}

/// The moves of a letter's two faces, under ndekoui's names: `enter` is the
/// face that shows first and turns away, `exit` the one that takes its
/// place.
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

/// What every letter reads from the roll.
#[derive(Clone, Copy)]
struct RollParts {
    has_entered: bool,
    should_reduce_motion: bool,
    transition: Transition,
}

/// A letter, with the style of its two faces.
struct RollLetter {
    label: String,
    leaving_style: String,
    arriving_style: String,
}

fn default_enter_delay(index: usize) -> f64 {
    index as f64 * 0.1
}

fn default_exit_delay(index: usize) -> f64 {
    index as f64 * 0.1 + 0.2
}

fn delay_of(
    get_delay: Option<Callback<usize, f64>>,
    default: fn(usize) -> f64,
    index: usize,
) -> f64 {
    let Some(get_delay) = get_delay else {
        return default(index);
    };
    get_delay.call(index)
}

/// The transition over `duration`: a spring given its physics keeps its own
/// length, as in motion.
fn timed(transition: Transition, duration: f64) -> Transition {
    match transition {
        Transition::Tween { ease, .. } => Transition::tween(duration, ease),
        other => other,
    }
}

fn label_of(character: char) -> String {
    if character == ' ' {
        return NO_BREAK_SPACE.to_string();
    }
    character.to_string()
}

fn face_style_of(face: TextRollFace, delay: f64, parts: RollParts) -> String {
    if !parts.has_entered {
        return face.initial.style();
    }
    let reduce = parts.should_reduce_motion;
    face.animate.moving_style(&parts.transition, delay, reduce)
}

/// A text whose letters roll into place one after the other when it
/// mounts, each on two faces. Screen readers hear the whole text once, and
/// under reduced motion the letters are in place at once.
#[component]
pub fn TextRoll(
    /// The text to show.
    #[props(into)]
    text: String,
    /// How long a face takes to turn, in seconds.
    #[props(default = 0.5)]
    duration: f64,
    /// How long the first face of the letter at an index waits before it
    /// turns away, in seconds: a tenth of a second per letter when left out.
    get_enter_delay: Option<Callback<usize, f64>>,
    /// How long the second face of the letter at an index waits before it
    /// arrives, in seconds: the first face's delay and 0.2 when left out.
    get_exit_delay: Option<Callback<usize, f64>>,
    #[props(into)] class: Option<String>,
    /// How a face turns: the ease of a tween, or a spring.
    #[props(default = DEFAULT_TRANSITION)]
    transition: Transition,
    /// Where the two faces of a letter start and go.
    #[props(default = ROLL)]
    variants: TextRollVariants,
    /// Called once the last letter is in place.
    on_animation_complete: Option<EventHandler<()>>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let has_entered = use_entrance();
    let parts = RollParts {
        has_entered: has_entered(),
        should_reduce_motion: should_reduce_motion(),
        transition: timed(transition, duration),
    };
    let last_index = text.chars().count().checked_sub(1);
    use_cleanup_effect(move || {
        let is_playing = has_entered();
        if !is_playing {
            return;
        }
        let Some(on_animation_complete) = on_animation_complete else {
            return;
        };
        let Some(last_index) = last_index else {
            return;
        };
        let delay = delay_of(get_exit_delay, default_exit_delay, last_index);
        let delay_ms = delay * MILLISECONDS_PER_SECOND;
        let total_ms = delay_ms + parts.transition.milliseconds();
        let timeout = start_timeout(move || on_animation_complete.call(()), total_ms as u64);
        on_cleanup(move || timeout.clear());
    });
    let mut letters = Vec::new();
    for (index, character) in text.chars().enumerate() {
        let enter_delay = delay_of(get_enter_delay, default_enter_delay, index);
        let exit_delay = delay_of(get_exit_delay, default_exit_delay, index);
        letters.push(RollLetter {
            label: label_of(character),
            leaving_style: face_style_of(variants.enter, enter_delay, parts),
            arriving_style: face_style_of(variants.exit, exit_delay, parts),
        });
    }

    rsx! {
        span { class,
            for (index, letter) in letters.into_iter().enumerate() {
                span {
                    key: "{index}",
                    class: LETTER_CLASS,
                    "aria-hidden": "true",
                    span { class: LEAVING_CLASS, style: letter.leaving_style, "{letter.label}" }
                    span { class: ARRIVING_CLASS, style: letter.arriving_style, "{letter.label}" }
                    span { class: "invisible", "{letter.label}" }
                }
            }
            span { class: "sr-only", "{text}" }
        }
    }
}
