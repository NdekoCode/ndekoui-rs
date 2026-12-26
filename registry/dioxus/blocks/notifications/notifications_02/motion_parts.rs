use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const SWAP: &str = "relative inline-flex";

const SWAP_CONTENT: &str = "inline-flex items-center gap-[inherit]";

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const HEIGHT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(ENTER),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        opacity_transition: Some(EXIT),
        ..Target::NONE
    },
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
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
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

#[derive(Clone, PartialEq)]
struct SwapContent {
    key: String,
    element: Element,
}

fn key_of_content(content: &SwapContent) -> String {
    content.key.clone()
}

#[component]
pub fn Swap(#[props(into)] swap_key: String, children: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_variants_of(should_reduce_motion());
    let content = SwapContent {
        key: swap_key,
        element: children,
    };
    let list = use_swap(&content, key_of_content);
    let rows = list.rows();
    rsx! {
        span { class: SWAP,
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

#[component]
fn SwapRow(content: SwapContent, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: SWAP_CONTENT,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content.element}
        }
    }
}

#[component]
pub fn MorphText(#[props(into)] text: String) -> Element {
    rsx! {
        Swap { swap_key: text.clone(), "{text}" }
    }
}

pub fn height_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    HEIGHT_PRESENCE
}

pub fn fade_presence() -> PresenceMotion {
    FADE_PRESENCE
}
