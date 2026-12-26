use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

const DIGIT_SHIFT_PX: f64 = 8.0;

const DIGIT_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: DIGIT_TRANSITION,
    delay: 0.0,
    exit_transition: DIGIT_TRANSITION,
    exit_delay: 0.0,
};

pub fn direction_of(previous: usize, next: usize) -> f64 {
    if next < previous {
        return -1.0;
    }
    1.0
}

fn digit_variants_of(direction: f64) -> PresenceMotion {
    let offset = direction * DIGIT_SHIFT_PX;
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
        transition: DIGIT_TRANSITION,
        delay: 0.0,
        exit_transition: DIGIT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn variants_of(should_reduce_motion: bool, direction: f64) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    digit_variants_of(direction)
}

#[component]
pub fn SlidingCount(
    #[prop(into)] count: Signal<usize>,
    #[prop(into)] direction: Signal<f64>,
    class: &'static str,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || variants_of(should_reduce_motion.get(), direction.get()));
    let swap = use_swap(count, |count: &usize| *count);
    view! {
        <For each=move || swap.rows() key=|row| row.key let:row>
            <CountSlide count=row.item presence=row.presence motion=motion class=class />
        </For>
    }
}

#[component]
fn CountSlide(
    count: usize,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    class: &'static str,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class=class style=move || presence.style() node_ref=presence.node()>
            {count}
        </span>
    }
}
