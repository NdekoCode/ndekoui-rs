use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

const SHIFT_PX: f64 = 8.0;

const SLIDE_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

fn count_look() -> Look {
    Look::new().relative().flex().overflow_hidden().tabular()
}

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

pub struct SlidingCount {
    key: Key,
    value: usize,
    format: Callback<usize, String>,
    look: Option<Look>,
}

component!(SlidingCount);

#[allow(dead_code)]
impl SlidingCount {
    #[track_caller]
    pub fn new(format: impl Fn(usize) -> String + 'static) -> Self {
        Self {
            key: Key::here(),
            value: 0,
            format: Callback::new(format),
            look: None,
        }
    }

    pub fn value(mut self, value: usize) -> Self {
        self.value = value;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for SlidingCount {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            format,
            look,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let shown = use_hook(window, cx, || CopyValue::new(shown_of(None, value)));
        let previous = *shown.peek();
        let current = shown_of(Some(&previous), value);
        shown.set(current);
        let motion = variants_of(should_reduce_motion(), current.direction);
        let text = format.call(value);
        let list = use_swap(window, cx, &text, String::clone);
        let rows = list.rows();
        let caller_looks = look.unwrap_or_default();
        let looks = cn([count_look(), caller_looks]);
        div().look(looks).children(rows.into_iter().map(|row| {
            CountRow::new(row.presence, motion)
                .key(row.key.to_string())
                .text(row.item.to_string())
        }))
    }
}

struct CountRow {
    key: Key,
    text: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(CountRow);

impl CountRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            presence,
            motion,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for CountRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().whitespace_nowrap(), presence.look()]))
            .child(text)
            .carried(presence)
    }
}
