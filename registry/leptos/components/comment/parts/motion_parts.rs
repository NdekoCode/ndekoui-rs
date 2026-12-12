use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

/// Lets a row's content follow its signals while its key is the current
/// one, and holds it still once the key changes.
fn follow_or_hold(content: &Owner, is_current: bool) {
    if is_current {
        content.resume();
        return;
    }
    content.pause();
}

/// An icon or a short label that becomes another one in place.
#[component]
pub fn Swap(
    #[prop(into)] swap_key: Signal<String>,
    #[prop(optional)] class: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let list = use_swap(swap_key, String::clone);
    let classes = cn(&["relative inline-flex", class]);
    view! {
        <span class=classes>
            <For each=move || list.rows() key=|row| row.key.clone() let:row>
                <SwapRow
                    row_key=row.key
                    swap_key=swap_key
                    presence=row.presence
                    motion=motion
                    content=children.clone()
                />
            </For>
        </span>
    }
}

/// One key's content, entering, at rest or leaving.
#[component]
fn SwapRow(
    row_key: String,
    swap_key: Signal<String>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    content: ChildrenFn,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let content_owner = Owner::new();
    let held_owner = content_owner.clone();
    // Runs as soon as the key changes, before the content's own effects,
    // so the leaving content never draws the next key's state.
    ImmediateEffect::new_scoped(move || {
        let is_current = swap_key.with(|current| *current == row_key);
        follow_or_hold(&held_owner, is_current);
    });
    // The content draws under its own owner, so its effects hold with it.
    let content_view = content_owner.with(|| content());
    let drawn = OwnedView::new_with_owner(content_view, content_owner);
    view! {
        <span class="inline-flex" style=move || presence.style() node_ref=presence.node()>
            {drawn}
        </span>
    }
}

/// A figure the person just changed: the new digits slide in from the side
/// of the change. `format` writes the value, such as a duration; the digits
/// still roll on the number.
#[component]
pub fn RollingCount(
    #[prop(into)] value: Signal<usize>,
    #[prop(optional)] format: Option<fn(usize) -> String>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let shown = Memo::new(move |previous: Option<&Shown>| shown_of(previous, value.get()));
    let motion = Signal::derive(move || {
        let direction = shown.get().direction;
        motion_of(direction, should_reduce_motion.get())
    });
    let list = use_swap(value, |figure: &usize| *figure);
    let write = format.unwrap_or(plain_number);
    let classes = cn(&[COUNT, class]);
    view! {
        <span class=classes>
            <For each=move || list.rows() key=|row| row.key let:row>
                <CountRow figure=row.item write=write presence=row.presence motion=motion />
            </For>
        </span>
    }
}

/// One figure, entering, at rest or leaving.
#[component]
fn CountRow(
    figure: usize,
    write: fn(usize) -> String,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="inline-block" style=move || presence.style() node_ref=presence.node()>
            {write(figure)}
        </span>
    }
}
