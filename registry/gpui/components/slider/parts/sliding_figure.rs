use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::SliderChangeReason;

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

pub struct SlidingFigure {
    key: Key,
    readout: Readout,
    look: Look,
    text: Callback<f64, String>,
}

component!(SlidingFigure);

#[allow(dead_code)]
impl SlidingFigure {
    #[track_caller]
    pub fn new(readout: Readout, text: impl Fn(f64) -> String + 'static) -> Self {
        Self {
            key: Key::here(),
            readout,
            look: Look::new(),
            text: Callback::new(text),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SlidingFigure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            readout,
            look,
            text,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = variants_of(should_reduce_motion(), readout.direction);
        let swap = use_swap(window, cx, &readout, |readout: &Readout| readout.slide_key);
        let swap_rows = swap.rows();
        div()
            .children(swap_rows.into_iter().map(|row| {
                FigureSlide::new(row.item, row.presence, motion, {
                    let text = text.clone();
                    move |event| text.call(event)
                })
                .key(row.key.to_string())
                .look(look.clone())
            }))
            .into_any_element()
    }
}

struct FigureSlide {
    key: Key,
    readout: Readout,
    presence: PresenceRow,
    motion: PresenceMotion,
    look: Look,
    text: Callback<f64, String>,
}

component!(FigureSlide);

impl FigureSlide {
    #[track_caller]
    pub fn new(
        readout: Readout,
        presence: PresenceRow,
        motion: PresenceMotion,
        text: impl Fn(f64) -> String + 'static,
    ) -> Self {
        Self {
            key: Key::here(),
            readout,
            presence,
            motion,
            look: Look::new(),
            text: Callback::new(text),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for FigureSlide {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            readout,
            presence,
            motion,
            look,
            text,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let shown = text.call(readout.value);
        div()
            .look(cn([look, presence.look()]))
            .child(shown)
            .carried(presence)
    }
}
