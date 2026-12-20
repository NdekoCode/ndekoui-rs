//! The poster of ndekoui's Cursor page, as `app/docs/cursor/cursor-1.tsx`
//! draws it: the cursor opens into a label over the poster.

use std::rc::Rc;

use dioxus::html::geometry::PixelsRect;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ImageIcon, PlusIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, SpringOptions, Target, Transition, use_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::cursor::{Cursor, CursorVariants};

const FADE_IN: Transition = Transition::tween(0.15, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const FOLLOW_SPRING: SpringOptions = SpringOptions {
    bounce: Some(0.001),
    ..SpringOptions::NONE
};

const SHRUNK: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.3),
    ..Target::NONE
};

const FULL: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const CURSOR_VARIANTS: CursorVariants = CursorVariants {
    initial: SHRUNK,
    animate: FULL,
    exit: SHRUNK,
};

/// motion's own spring for a scale, which the label takes.
const LABEL_SPRING: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(550.0),
    damping: Some(30.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});

/// motion's own easing for an opacity.
const LABEL_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

fn label_look_of(opacity: f64, scale: f64, reduces_motion: bool) -> Target {
    let scale = (!reduces_motion).then_some(scale);
    Target {
        opacity: Some(opacity),
        scale,
        opacity_transition: Some(LABEL_FADE),
        ..Target::NONE
    }
}

fn label_motion_of(reduces_motion: bool) -> PresenceMotion {
    let hidden = label_look_of(0.0, 0.6, reduces_motion);
    PresenceMotion {
        initial: hidden,
        animate: label_look_of(1.0, 1.0, reduces_motion),
        exit: hidden,
        transition: LABEL_SPRING,
        delay: 0.0,
        exit_transition: LABEL_SPRING,
        exit_delay: 0.0,
    }
}

fn pill_size_of(is_hovering: bool) -> &'static str {
    if is_hovering {
        return "width:80px;height:32px";
    }
    "width:16px;height:16px"
}

fn pill_style_of(is_hovering: bool, reduces_motion: bool) -> String {
    let size = pill_size_of(is_hovering);
    if reduces_motion {
        return size.to_string();
    }
    format!(
        "{size};transition:width 300ms cubic-bezier(0.25, 0.1, 0.35, 1),height 300ms cubic-bezier(0.25, 0.1, 0.35, 1)"
    )
}

fn is_point_inside(rect: &PixelsRect, x: f64, y: f64) -> bool {
    let is_within_x = x >= rect.min_x() && x <= rect.max_x();
    let is_within_y = y >= rect.min_y() && y <= rect.max_y();
    is_within_x && is_within_y
}

/// The label of the pill, which comes and goes with the poster.
#[component]
fn PillLabel(is_shown: bool, reduces_motion: bool) -> Element {
    let presence = use_presence(is_shown, label_motion_of(reduces_motion));

    rsx! {
        if presence.is_mounted() {
            div {
                class: "inline-flex w-full items-center justify-center",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                div { class: "text-background inline-flex items-center text-[13px] font-medium",
                    "More "
                    PlusIcon { class: "ml-1 size-4" }
                }
            }
        }
    }
}

#[component]
pub fn Cursor1() -> Element {
    let mut is_hovering = use_signal(|| false);
    let mut target = use_signal(|| None::<Rc<MountedData>>);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let reduces_motion = prefers_reduced_motion();

    let follow = move |(x, y): (f64, f64)| async move {
        let element = target.peek().clone();
        let Some(element) = element else {
            return;
        };
        let Ok(rect) = element.get_client_rect().await else {
            return;
        };
        let is_inside = is_point_inside(&rect, x, y);
        if is_inside != *is_hovering.peek() {
            is_hovering.set(is_inside);
        }
    };
    let pill_style = pill_style_of(is_hovering(), reduces_motion);

    rsx! {
        div { class: "flex h-[400px] w-full items-center justify-center",
            Cursor {
                attach_to_parent: true,
                variants: CURSOR_VARIANTS,
                spring_config: FOLLOW_SPRING,
                transition: FADE_IN,
                on_position_change: follow,
                div {
                    style: pill_style,
                    class: "bg-foreground/70 flex items-center justify-center rounded-full backdrop-blur-md",
                    PillLabel { is_shown: is_hovering(), reduces_motion }
                }
            }
            div { onmounted: move |event| target.set(Some(event.data())),
                div { class: "bg-primary/10 flex h-52 w-48 flex-col justify-between rounded-xl p-4",
                    span { class: "gem-plate grid size-9 place-items-center rounded-lg [--gem:var(--primary)]",
                        ImageIcon { class: "size-4" }
                    }
                    span { class: "flex flex-col",
                        span { class: "text-foreground text-sm font-medium", "Riverside market" }
                        span { class: "text-muted-foreground text-xs", "Poster series, 2025" }
                    }
                }
            }
        }
    }
}
