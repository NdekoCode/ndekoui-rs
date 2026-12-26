use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SWAP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const SWAP: &str = "relative inline-flex items-center";

const SWAP_CONTENT: &str = "inline-flex items-center";

const FOLD: &str = "transition-opacity ease-(--ease-out-strong)";

const FOLD_OPEN: &str = "opacity-100 duration-200";

const FOLD_CLOSED: &str = "h-0 opacity-0 duration-100";

#[derive(Clone, PartialEq)]
struct SwapContent {
    key: String,
    element: Element,
}

fn key_of_content(content: &SwapContent) -> String {
    content.key.clone()
}

fn swap_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    SWAP_PRESENCE
}

fn fold_state_of(open: bool) -> &'static str {
    if open {
        return FOLD_OPEN;
    }
    FOLD_CLOSED
}

fn inert_of(open: bool) -> Option<bool> {
    if open {
        return None;
    }
    Some(true)
}

#[component]
pub fn Swap(
    #[props(into)] swap_key: String,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_presence_of(should_reduce_motion());
    let content = SwapContent {
        key: swap_key,
        element: children,
    };
    let list = use_swap(&content, key_of_content);
    let rows = list.rows();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SWAP, &caller_classes]);

    rsx! {
        span { "data-slot": "swap", class: classes,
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
pub fn Fold(
    open: bool,
    #[props(into)] id: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(into)] content_class: Option<String>,
    children: Element,
) -> Element {
    let state = fold_state_of(open);
    let caller_classes = content_class.unwrap_or_default();
    let fold_class = cn(&[FOLD, state, &caller_classes]);
    let inert = inert_of(open);

    rsx! {
        AnimatedSize { class,
            div {
                id,
                "data-slot": "fold",
                "data-open": "{open}",
                inert,
                class: fold_class,
                {children}
            }
        }
    }
}
