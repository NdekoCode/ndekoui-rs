use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, LayoutSlide, Length, PresenceMotion, Target, Transition, TravelGroup, use_travel,
};

/// How a swapped content crossfades.
pub const SWAP_TRANSITION: Transition =
    Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const MORPH_SPRING: Transition = Transition::spring(0.3, 0.0);

const PRESENCE_IN: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const PRESENCE_OUT: Transition = Transition::tween(0.14, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_SWAP: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: ICON_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_SWAP: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SWAP: PresenceMotion = PresenceMotion {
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

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const CHIP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: CHIP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: CHIP_HIDDEN,
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

/// What a swap changes: an icon shrinks out of focus, a label only blurs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwapKind {
    #[default]
    Icon,
    Label,
}

/// How a swapped content leaves and arrives.
pub fn swap_variants_of(should_reduce_motion: bool, kind: SwapKind) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_SWAP;
    }
    if kind == SwapKind::Label {
        return LABEL_SWAP;
    }
    ICON_SWAP
}

/// A row added to or removed from a list: its height opens or collapses,
/// so the rows after it slide.
pub fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

pub fn chip_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    CHIP_PRESENCE
}

pub fn morph_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MORPH_SPRING
}

/// The mark behind the picked choice of a group; it travels to the next
/// pick, as an element with a `layoutId`.
#[component]
pub fn TravelMark(
    travel: TravelGroup,
    #[prop(into)] transition: Signal<Transition>,
    class: &'static str,
) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() aria-hidden="true" class=class></span> }
}

/// The list as the page last drew it. It follows `source`, and before each
/// change the children of the slide's element slide to their new places,
/// as items with `layout`.
pub fn use_slid_list<T>(
    source: Memo<Vec<T>>,
    slide: LayoutSlide,
    transition: Transition,
    should_reduce_motion: Signal<bool>,
) -> RwSignal<Vec<T>>
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let drawn = RwSignal::new(source.get_untracked());
    // Effects run after mount, and never on the server. The children slide
    // to their new places, measured before the page shows the new ones.
    Effect::new(move |_| {
        let next = source.get();
        let is_drawn = drawn.with_untracked(|items| *items == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(transition, reduce);
        drawn.set(next);
    });
    drawn
}
