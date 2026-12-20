use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, KeyframeLoop, Look, LoopTrack, Transition, use_entrance, use_keyframe_loop,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

const LINEAR: CubicBezier = CubicBezier::new(0.0, 0.0, 1.0, 1.0);

/// How motion fades a letter whose look carries no transition.
const LETTER_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const LETTER_CLASS: &str = "absolute top-1/2 left-1/2 inline-block";

/// Puts a letter at its place on the circle.
const LETTER_PLACE: &str = "font-size:calc(var(--font-size, 2) * 1rem);transform:translate(-50%, -50%)\nrotate(calc(360deg / var(--total) * var(--index)))\ntranslateY(calc(var(--radius, 5) * -1ch));transform-origin:center";

const FULL_TURN: f64 = 360.0;

const SHOWN: Look = Look {
    opacity: Some(1.0),
    ..Look::NONE
};

/// How the letters enter when the text mounts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpinningTextVariants {
    /// How a letter looks before it enters.
    pub hidden: Look,
    /// How it looks once it is in.
    pub visible: Look,
    /// How long each letter waits after the one before, in seconds.
    pub stagger: f64,
}

const STILL_LETTERS: SpinningTextVariants = SpinningTextVariants {
    hidden: SHOWN,
    visible: SHOWN,
    stagger: 0.0,
};

/// One turn after the other, without end. Under reduced motion the text
/// stays still.
fn spin_of(transition: &Transition, reverse: bool, should_reduce_motion: bool) -> KeyframeLoop {
    if should_reduce_motion {
        return KeyframeLoop::still();
    }
    let mut turn = FULL_TURN;
    if reverse {
        turn = -FULL_TURN;
    }
    let timing = transition.css_timing();
    let track = LoopTrack {
        property: "transform",
        values: vec!["rotate(0deg)".to_string(), format!("rotate({turn}deg)")],
        keyframe_easing: None,
        easing: timing.easing,
        duration_ms: transition.milliseconds(),
        delay_ms: 0.0,
    };
    KeyframeLoop {
        tracks: vec![track],
    }
}

/// A text set on a circle that turns without end. Screen readers hear it
/// once, as a line. Under reduced motion the circle stays still.
#[component]
pub fn SpinningText(
    /// The text on the circle. End it with a space, so its end and its
    /// start stay apart.
    #[props(into)]
    text: String,
    #[props(into)] style: Option<String>,
    /// How long a turn takes, in seconds.
    #[props(default = 10.0)]
    duration: f64,
    #[props(into)] class: Option<String>,
    /// Turns the circle to the left.
    #[props(default)]
    reverse: bool,
    /// The size of the letters, in `rem`.
    #[props(default = 1.0)]
    font_size: f64,
    /// The radius of the circle, in `ch`.
    #[props(default = 5.0)]
    radius: f64,
    /// How a turn moves, instead of `duration` at a steady pace.
    transition: Option<Transition>,
    /// How the letters enter when the text mounts: they are there from the
    /// start when left out.
    #[props(default = STILL_LETTERS)]
    variants: SpinningTextVariants,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let has_entered = use_entrance();
    let steady = Transition::tween(duration, LINEAR);
    let turn = transition.unwrap_or(steady);
    let spin = spin_of(&turn, reverse, reduce);
    let looped = use_keyframe_loop(&spin);
    let total = text.chars().count();
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative", &caller_class]);
    let mut letters = Vec::new();
    for (index, character) in text.chars().enumerate() {
        let look = letter_look_of(&variants, index, has_entered(), reduce);
        let letter_style = format!(
            "--index:{index};--total:{total};--font-size:{font_size};--radius:{radius};{LETTER_PLACE};{look}"
        );
        letters.push((character, letter_style));
    }

    rsx! {
        div {
            class: root_class,
            style,
            "data-ndekoui-loop": looped.mark(),
            onmounted: move |event| looped.on_mounted(event),
            for (index, (character, letter_style)) in letters.into_iter().enumerate() {
                span {
                    key: "{index}",
                    "aria-hidden": "true",
                    class: LETTER_CLASS,
                    style: letter_style,
                    "{character}"
                }
            }
            span { class: "sr-only", "{text}" }
        }
    }
}

/// How the letter at `index` looks, on its way in or in place.
fn letter_look_of(
    variants: &SpinningTextVariants,
    index: usize,
    has_entered: bool,
    should_reduce_motion: bool,
) -> String {
    if !has_entered {
        return variants.hidden.style();
    }
    let delay = index as f64 * variants.stagger;
    variants
        .visible
        .moving_style(&LETTER_TRANSITION, delay, should_reduce_motion)
}
