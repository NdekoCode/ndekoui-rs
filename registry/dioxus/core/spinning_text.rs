use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, KeyframeLoop, Look, LoopTrack, Transition, use_entrance, use_keyframe_loop,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

const LINEAR: CubicBezier = CubicBezier::new(0.0, 0.0, 1.0, 1.0);

const LETTER_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const LETTER_CLASS: &str = "absolute top-1/2 left-1/2 inline-block";

const LETTER_PLACE: &str = "font-size:calc(var(--font-size, 2) * 1rem);transform:translate(-50%, -50%)\nrotate(calc(360deg / var(--total) * var(--index)))\ntranslateY(calc(var(--radius, 5) * -1ch));transform-origin:center";

const FULL_TURN: f64 = 360.0;

const SHOWN: Look = Look {
    opacity: Some(1.0),
    ..Look::NONE
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpinningTextVariants {
    pub hidden: Look,
    pub visible: Look,
    pub stagger: f64,
}

const STILL_LETTERS: SpinningTextVariants = SpinningTextVariants {
    hidden: SHOWN,
    visible: SHOWN,
    stagger: 0.0,
};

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

#[component]
pub fn SpinningText(
    #[props(into)] text: String,
    #[props(into)] style: Option<String>,
    #[props(default = 10.0)] duration: f64,
    #[props(into)] class: Option<String>,
    #[props(default)] reverse: bool,
    #[props(default = 1.0)] font_size: f64,
    #[props(default = 5.0)] radius: f64,
    transition: Option<Transition>,
    #[props(default = STILL_LETTERS)] variants: SpinningTextVariants,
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
