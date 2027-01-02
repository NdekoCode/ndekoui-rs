use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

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

pub struct SlidingCount {
    key: Key,
    count: usize,
    direction: f64,
    look: Look,
}

component!(SlidingCount);
ndekoui_gpui::default_new!(SlidingCount);

#[allow(dead_code)]
impl SlidingCount {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            count: 0,
            direction: 0.0,
            look: Look::new(),
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn direction(mut self, direction: f64) -> Self {
        self.direction = direction;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SlidingCount {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            count,
            direction,
            look,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = variants_of(should_reduce_motion(), direction);
        let swap = use_swap(window, cx, &count, |count: &usize| *count);
        let rows = swap.rows();
        div()
            .children(rows.into_iter().map(|row| {
                CountSlide::new(row.presence, motion)
                    .key(row.key)
                    .look(look.clone())
                    .count(row.item)
            }))
            .into_any_element()
    }
}

struct CountSlide {
    key: Key,
    count: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    look: Look,
}

component!(CountSlide);

impl CountSlide {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            count: 0,
            presence,
            motion,
            look: Look::new(),
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CountSlide {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            count,
            presence,
            motion,
            look,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([look, presence.look()]))
            .child(count.to_string())
            .carried(presence)
    }
}
