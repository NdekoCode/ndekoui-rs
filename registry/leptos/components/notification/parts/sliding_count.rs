use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

const SHIFT_PX: f64 = 8.0;

const SLIDE_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const COUNT: &str = "relative inline-flex overflow-hidden tabular-nums";

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SLIDE_TRANSITION,
    delay: 0.0,
    exit_transition: SLIDE_TRANSITION,
    exit_delay: 0.0,
};

/// The new figure comes in from the side the count moved towards, and the
/// old one leaves on the other.
fn slide_variants_of(direction: f64) -> PresenceMotion {
    let offset = direction * SHIFT_PX;
    let enter = Target {
        opacity: Some(0.0),
        y: Some(offset),
        ..Target::NONE
    };
    let visible = Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    };
    let exit = Target {
        opacity: Some(0.0),
        y: Some(-offset),
        ..Target::NONE
    };
    PresenceMotion {
        initial: enter,
        animate: visible,
        exit,
        transition: SLIDE_TRANSITION,
        delay: 0.0,
        exit_transition: SLIDE_TRANSITION,
        exit_delay: 0.0,
    }
}

fn variants_of(should_reduce_motion: bool, direction: f64) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    slide_variants_of(direction)
}

fn direction_of(previous: usize, next: usize) -> f64 {
    if next > previous {
        return 1.0;
    }
    -1.0
}

/// The figure shown and the way it last moved.
#[derive(Clone, Copy, PartialEq)]
struct Shown {
    value: usize,
    direction: f64,
}

fn shown_of(previous: Option<&Shown>, value: usize) -> Shown {
    let Some(previous) = previous else {
        return Shown {
            value,
            direction: 1.0,
        };
    };
    if previous.value == value {
        return *previous;
    }
    let direction = direction_of(previous.value, value);
    Shown { value, direction }
}

/// A figure the person just changed: it slides in the direction of the
/// change.
#[component]
pub fn SlidingCount(
    #[prop(into)] value: Signal<usize>,
    /// Writes the figure in words, with its singular branch.
    format: fn(usize) -> String,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let shown = Memo::new(move |previous: Option<&Shown>| shown_of(previous, value.get()));
    let motion = Signal::derive(move || {
        let direction = shown.get().direction;
        variants_of(should_reduce_motion.get(), direction)
    });
    let text = Signal::derive(move || format(value.get()));
    let list = use_swap(text, String::clone);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[COUNT, &caller_classes])
    };
    view! {
        <span class=classes>
            <For each=move || list.rows() key=|row| row.key.clone() let:row>
                <CountRow text=row.item presence=row.presence motion=motion />
            </For>
        </span>
    }
}

/// One figure, entering, at rest or leaving.
#[component]
fn CountRow(text: String, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="whitespace-nowrap" style=move || presence.style() node_ref=presence.node()>
            {text}
        </span>
    }
}
