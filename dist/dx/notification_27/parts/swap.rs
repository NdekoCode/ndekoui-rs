use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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

fn variants_of(should_reduce_motion: bool) -> PresenceMotion {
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
pub fn Swap(
    #[props(into)] swap_key: String,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = variants_of(should_reduce_motion());
    let content = SwapContent {
        key: swap_key,
        element: children,
    };
    let list = use_swap(&content, key_of_content);
    let rows = list.rows();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["flex", &caller_classes]);
    rsx! {
        for row in rows {
            SwapRow {
                key: "{row.key}",
                content: row.item,
                presence: row.presence,
                motion,
                class: classes.clone(),
            }
        }
    }
}

#[component]
fn SwapRow(
    content: SwapContent,
    presence: PresenceRow,
    motion: PresenceMotion,
    class: String,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content.element}
        }
    }
}
