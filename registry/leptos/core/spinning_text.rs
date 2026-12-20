use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, KeyframeLoop, Look, LoopTrack, Transition, use_entrance, use_keyframe_loop,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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
    #[prop(into)]
    text: Signal<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
    /// How long a turn takes, in seconds.
    #[prop(default = 10.0)]
    duration: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Turns the circle to the left.
    #[prop(optional)]
    reverse: bool,
    /// The size of the letters, in `rem`.
    #[prop(default = 1.0)]
    font_size: f64,
    /// The radius of the circle, in `ch`.
    #[prop(default = 5.0)]
    radius: f64,
    /// How a turn moves, instead of `duration` at a steady pace.
    #[prop(optional)]
    transition: Option<Transition>,
    /// How the letters enter when the text mounts: they are there from the
    /// start when left out.
    #[prop(default = STILL_LETTERS)]
    variants: SpinningTextVariants,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let has_entered = use_entrance();
    let steady = Transition::tween(duration, LINEAR);
    let turn = transition.unwrap_or(steady);
    let spin = Signal::derive(move || spin_of(&turn, reverse, should_reduce_motion.get()));
    let looped = use_keyframe_loop(spin);
    let look_of = move |index: usize| {
        if !has_entered.get() {
            return variants.hidden.style();
        }
        let delay = index as f64 * variants.stagger;
        let reduce = should_reduce_motion.get();
        variants
            .visible
            .moving_style(&LETTER_TRANSITION, delay, reduce)
    };
    let letters = move || {
        let characters: Vec<char> = text.with(|text| text.chars().collect());
        let total = characters.len();
        let mut letters = Vec::new();
        for (index, character) in characters.into_iter().enumerate() {
            let place = format!(
                "--index:{index};--total:{total};--font-size:{font_size};--radius:{radius};{LETTER_PLACE}"
            );
            let letter_style = move || {
                let look = look_of(index);
                format!("{place};{look}")
            };
            letters.push(view! {
                <span aria-hidden="true" class=LETTER_CLASS style=letter_style>
                    {character.to_string()}
                </span>
            });
        }
        letters
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative", &caller_class])
    };

    view! {
        <div node_ref=looped class=root_class style=move || style.get()>
            {letters}
            <span class="sr-only">{move || text.get()}</span>
        </div>
    }
}
