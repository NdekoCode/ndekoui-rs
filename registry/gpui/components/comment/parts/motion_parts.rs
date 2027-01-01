use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;

pub const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

pub const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

pub const EXIT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const HEIGHT_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const HEIGHT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: HEIGHT_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: HEIGHT_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

pub fn height_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    HEIGHT_PRESENCE
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

const COUNT_SLIDE: f64 = 8.0;

const COUNT_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

fn count_look() -> Look {
    Look::new().relative().flex().overflow_hidden().tabular()
}

fn count_variants_of(offset: f64) -> PresenceMotion {
    let enter = Target {
        opacity: Some(0.0),
        y: Some(offset),
        ..Target::NONE
    };
    let center = Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    };
    let leave = Target {
        opacity: Some(0.0),
        y: Some(-offset),
        ..Target::NONE
    };
    PresenceMotion {
        initial: enter,
        animate: center,
        exit: leave,
        transition: COUNT_TRANSITION,
        delay: 0.0,
        exit_transition: COUNT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn direction_of(previous: usize, next: usize) -> f64 {
    if next < previous {
        return -1.0;
    }
    1.0
}

fn offset_of(direction: f64, should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    direction * COUNT_SLIDE
}

fn motion_of(direction: f64, should_reduce_motion: bool) -> PresenceMotion {
    let offset = offset_of(direction, should_reduce_motion);
    count_variants_of(offset)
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

fn plain_number(value: usize) -> String {
    value.to_string()
}

#[derive(Clone, PartialEq)]
struct SwapContent {
    key: String,
    element: Drawing,
}

fn key_of_content(content: &SwapContent) -> String {
    content.key.clone()
}

pub struct Swap {
    key: Key,
    swap_key: String,
    look: Look,
    content: Drawing,
}

component!(Swap);
ndekoui_gpui::default_new!(Swap);

#[allow(dead_code)]
impl Swap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            swap_key: String::new(),
            look: Look::new(),
            content: Drawing::default(),
        }
    }

    pub fn swap_key(mut self, swap_key: impl Into<String>) -> Self {
        self.swap_key = swap_key.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn content(mut self, content: impl Into<Drawing>) -> Self {
        self.content = content.into();
        self
    }
}

impl RenderOnce for Swap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            swap_key,
            look,
            content,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = swap_variants_of(should_reduce_motion());
        let content = SwapContent {
            key: swap_key,
            element: content,
        };
        let list = use_swap(window, cx, &content, key_of_content);
        let rows = list.rows();
        let looks = cn([Look::new().relative().flex(), look]);
        div().look(looks).children(
            rows.into_iter()
                .map(|row| SwapRow::new(row.item, row.presence, motion).key(row.key.clone())),
        )
    }
}

struct SwapRow {
    key: Key,
    content: SwapContent,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(content: SwapContent, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            content,
            presence,
            motion,
        }
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(content.element)
            .carried(presence)
    }
}

#[derive(Clone, PartialEq)]
struct Figure {
    value: usize,
    text: String,
}

fn value_of_figure(figure: &Figure) -> usize {
    figure.value
}

pub struct RollingCount {
    key: Key,
    value: usize,
    text: Option<String>,
    look: Look,
}

component!(RollingCount);
ndekoui_gpui::default_new!(RollingCount);

#[allow(dead_code)]
impl RollingCount {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0,
            text: None,
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: usize) -> Self {
        self.value = value;
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for RollingCount {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value, text, look, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let shown = use_hook(window, cx, || CopyValue::new(shown_of(None, value)));
        let previous = *shown.peek();
        let current = shown_of(Some(&previous), value);
        shown.set(current);
        let motion = motion_of(current.direction, should_reduce_motion());
        let figure_text = text.unwrap_or_else(|| plain_number(value));
        let figure = Figure {
            value,
            text: figure_text,
        };
        let list = use_swap(window, cx, &figure, value_of_figure);
        let rows = list.rows();
        let looks = cn([count_look(), look]);
        div().look(looks).children(
            rows.into_iter()
                .map(|row| CountRow::new(row.item, row.presence, motion).key(row.key)),
        )
    }
}

struct CountRow {
    key: Key,
    figure: Figure,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(CountRow);

impl CountRow {
    #[track_caller]
    pub fn new(figure: Figure, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            figure,
            presence,
            motion,
        }
    }
}

impl RenderOnce for CountRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            figure,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().block(), presence.look()]))
            .child(figure.text.clone())
            .carried(presence)
    }
}
