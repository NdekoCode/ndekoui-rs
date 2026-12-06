//! A figure that slides up or down as its value changes, the way the
//! sliders' readouts move, and follows a drag in place.

use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::slider::SliderChangeReason;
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

/// The value a figure shows, the key of its slide and the way the last
/// slide went.
#[derive(Clone, Copy, PartialEq)]
pub struct Readout {
    pub value: f64,
    pub slide_key: u32,
    pub direction: f64,
}

/// A figure at rest on `value`.
pub fn readout_of(value: f64) -> Readout {
    Readout {
        value,
        slide_key: 0,
        direction: 1.0,
    }
}

fn direction_of(previous: f64, next: f64) -> f64 {
    if next < previous {
        return -1.0;
    }
    1.0
}

/// The figure once it shows `value`: a new slide the way the value moved,
/// or the same slide when the change should not slide or changed nothing.
pub fn readout_after(current: Readout, value: f64, should_slide: bool) -> Readout {
    let has_changed = value != current.value;
    let is_sliding = should_slide && has_changed;
    if !is_sliding {
        return Readout { value, ..current };
    }
    let direction = direction_of(current.value, value);
    let slide_key = current.slide_key + 1;
    Readout {
        value,
        slide_key,
        direction,
    }
}

/// The value a figure shows.
pub fn value_of_readout(readout: &Readout) -> f64 {
    readout.value
}

/// The figure of the thumb at `index`, at rest on zero when it has none.
pub fn readout_at(readouts: &[Readout], index: usize) -> Readout {
    let found = readouts.get(index);
    found.copied().unwrap_or_else(|| readout_of(0.0))
}

/// The figures of every thumb once they show `values`.
pub fn readouts_after(current: &[Readout], values: &[f64], should_slide: bool) -> Vec<Readout> {
    let mut next = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let previous = readout_at(current, index);
        next.push(readout_after(previous, *value, should_slide));
    }
    next
}

/// Whether a change slides the figure: every change but a drag's.
pub fn slides_on(reason: SliderChangeReason) -> bool {
    reason != SliderChangeReason::Drag
}

/// The new figure comes in from the side the value moved towards, and
/// the old one leaves on the other, as motion's `custom` looks.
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

/// The slides of a figure, each a `<span>` with `class` that writes its
/// value with `text`.
#[component]
pub fn SlidingFigure(
    #[prop(into)] readout: Signal<Readout>,
    class: &'static str,
    #[prop(into)] text: Callback<f64, String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || {
        let direction = readout.get().direction;
        variants_of(should_reduce_motion.get(), direction)
    });
    let swap = use_swap(readout, |readout: &Readout| readout.slide_key);
    view! {
        <For each=move || swap.rows() key=|row| row.key let:row>
            <FigureSlide
                readout=row.item
                live=readout
                presence=row.presence
                motion=motion
                class=class
                text=text
            />
        </For>
    }
}

/// One slide of the figure: it follows the value while its slide is the
/// current one, and keeps its last figure while it leaves.
#[component]
fn FigureSlide(
    readout: Readout,
    live: Signal<Readout>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    class: &'static str,
    text: Callback<f64, String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let own_key = readout.slide_key;
    let shown = Memo::new(move |previous: Option<&f64>| {
        let current = live.get();
        let is_own = current.slide_key == own_key;
        if is_own {
            return current.value;
        }
        previous.copied().unwrap_or(readout.value)
    });
    view! {
        <span class=class style=move || presence.style() node_ref=presence.node()>
            {move || text.run(shown.get())}
        </span>
    }
}
