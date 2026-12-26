use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::slider::SliderChangeReason;
use ndekoui_dioxus::use_prefers_reduced_motion;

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

#[derive(Clone, Copy, PartialEq)]
pub struct Readout {
    pub value: f64,
    pub slide_key: u32,
    pub direction: f64,
}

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

pub fn value_of_readout(readout: &Readout) -> f64 {
    readout.value
}

pub fn readout_at(readouts: &[Readout], index: usize) -> Readout {
    let found = readouts.get(index);
    found.copied().unwrap_or_else(|| readout_of(0.0))
}

pub fn readouts_after(current: &[Readout], values: &[f64], should_slide: bool) -> Vec<Readout> {
    let mut next = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let previous = readout_at(current, index);
        next.push(readout_after(previous, *value, should_slide));
    }
    next
}

pub fn slides_on(reason: SliderChangeReason) -> bool {
    reason != SliderChangeReason::Drag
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
pub fn SlidingFigure(
    readout: Readout,
    class: &'static str,
    text: Callback<f64, String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = variants_of(should_reduce_motion(), readout.direction);
    let swap = use_swap(&readout, |readout: &Readout| readout.slide_key);
    let swap_rows = swap.rows();
    rsx! {
        for row in swap_rows {
            FigureSlide {
                key: "{row.key}",
                readout: row.item,
                presence: row.presence,
                motion,
                class,
                text,
            }
        }
    }
}

#[component]
fn FigureSlide(
    readout: Readout,
    presence: PresenceRow,
    motion: PresenceMotion,
    class: &'static str,
    text: Callback<f64, String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let shown = text.call(readout.value);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{shown}"
        }
    }
}
