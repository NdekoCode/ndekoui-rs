use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

/// Rows that arrive or leave a list: their height opens and closes so the
/// rows after them slide.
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

const COUNT: &str = "relative inline-flex overflow-hidden tabular-nums";

/// The new digits come in from the side of the change, and the old ones
/// leave on the other. With reduced motion the offset is 0, a fade.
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

fn plain_number(value: usize) -> String {
    value.to_string()
}

/// What one key shows: the swap keeps the last content of a key that
/// leaves, as the React part keeps the last element of a key.
#[derive(Clone, PartialEq)]
struct SwapContent {
    key: String,
    element: Element,
}

fn key_of_content(content: &SwapContent) -> String {
    content.key.clone()
}

/// An icon or a short label that becomes another one in place.
#[component]
pub fn Swap(
    #[props(into)] swap_key: String,
    #[props(default)] class: &'static str,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_variants_of(should_reduce_motion());
    let content = SwapContent {
        key: swap_key,
        element: children,
    };
    let list = use_swap(&content, key_of_content);
    let rows = list.rows();
    let classes = cn(&["relative inline-flex", class]);
    rsx! {
        span { class: classes,
            for row in rows {
                SwapRow {
                    key: "{row.key}",
                    content: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// One key's content, entering, at rest or leaving.
#[component]
fn SwapRow(content: SwapContent, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "inline-flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content.element}
        }
    }
}

/// A figure as the count draws it: the number the digits roll on, and its
/// text, such as a duration.
#[derive(Clone, PartialEq)]
struct Figure {
    value: usize,
    text: String,
}

fn value_of_figure(figure: &Figure) -> usize {
    figure.value
}

/// A figure the person just changed: the new digits slide in from the side
/// of the change. `text` writes the value, such as a duration; the digits
/// still roll on the number.
#[component]
pub fn RollingCount(
    value: usize,
    #[props(into)] text: Option<String>,
    #[props(default)] class: &'static str,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut shown = use_hook(|| CopyValue::new(shown_of(None, value)));
    let previous = *shown.peek();
    let current = shown_of(Some(&previous), value);
    shown.set(current);
    let motion = motion_of(current.direction, should_reduce_motion());
    let figure_text = text.unwrap_or_else(|| plain_number(value));
    let figure = Figure {
        value,
        text: figure_text,
    };
    let list = use_swap(&figure, value_of_figure);
    let rows = list.rows();
    let classes = cn(&[COUNT, class]);
    rsx! {
        span { class: classes,
            for row in rows {
                CountRow {
                    key: "{row.key}",
                    figure: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// One figure, entering, at rest or leaving.
#[component]
fn CountRow(figure: Figure, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "inline-block",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{figure.text}"
        }
    }
}
