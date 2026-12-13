//! A label that becomes another, its width following.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

const ARRIVE: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LEAVE: Transition = Transition::tween(0.1, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const BLUR_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLUR_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLUR_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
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
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

#[derive(Clone, PartialEq)]
struct LabelContent {
    key: String,
    element: Element,
}

fn key_of_content(content: &LabelContent) -> String {
    content.key.clone()
}

/// A label that becomes another: the text crossfades through a light blur
/// while its width follows. The leaving text keeps what it read.
#[component]
pub fn MorphLabel(
    /// Changes when the label becomes another one.
    #[props(into)]
    value: String,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = variants_of(should_reduce_motion());
    let content = LabelContent {
        key: value,
        element: children,
    };
    let list = use_swap(&content, key_of_content);
    let rows = list.rows();
    rsx! {
        AnimatedSize {
            axis: SizeAxis::Width,
            r#as: AnimatedSizeAs::Span,
            content_class: "relative flex",
            for row in rows {
                LabelRow {
                    key: "{row.key}",
                    content: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// One value of the label, entering, at rest or leaving.
#[component]
fn LabelRow(content: LabelContent, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex whitespace-nowrap",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content.element}
        }
    }
}
