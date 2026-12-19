use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    Length, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::field::{ErrorMatch, FieldError};

use super::data::PRODUCT_NAME;

const STEP_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const STEP_OUT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const STEP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(2.0),
    ..Target::NONE
};

const STEP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FOLDED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const UNFOLDED: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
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

const STEP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: STEP_HIDDEN,
    animate: STEP_SHOWN,
    exit: STEP_HIDDEN,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const PROBLEM_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FOLDED,
    animate: UNFOLDED,
    exit: FOLDED,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @md:p-7";

fn step_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    STEP_VARIANTS
}

fn problem_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PROBLEM_VARIANTS
}

/// The product mark: two waves on a rounded tile.
#[component]
fn ProductMark() -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "aria-hidden": "true",
            class: "size-6 shrink-0",
            rect {
                "width": "24",
                "height": "24",
                "rx": "6",
                class: "fill-primary",
            }
            path {
                "d": "M5 10q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0",
                "fill": "none",
                "stroke-opacity": "0.7",
                "stroke-width": "1.8",
                "stroke-linecap": "round",
                class: "stroke-primary-foreground",
            }
            path {
                "d": "M5 15.5q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0",
                "fill": "none",
                "stroke-width": "1.8",
                "stroke-linecap": "round",
                class: "stroke-primary-foreground",
            }
        }
    }
}

/// A focused page that follows its own width: the window colour, the product mark, one card in
/// the middle. `mark` and `on_mounted` let the session find the block; `aside` sits at the end of
/// the top bar; `announcer` is the live region of the page, outside the card that resizes.
#[component]
pub fn AuthFrame(
    mark: Option<String>,
    on_mounted: EventHandler<MountedEvent>,
    aside: Element,
    footer: &'static str,
    announcer: Element,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-ndekoui-autoplay": mark,
            onmounted: move |event| on_mounted.call(event),
            class: "bg-sidebar text-foreground @container flex min-h-dvh w-full flex-col",
            header { class: "flex h-14 shrink-0 items-center gap-2 px-4 @xl:px-6",
                ProductMark {}
                span { class: "text-sm font-semibold", "{PRODUCT_NAME}" }
                span { class: "ms-auto flex items-center", {aside} }
            }
            main { class: "flex flex-1 flex-col items-center px-4 pt-4 pb-16 @xl:justify-center @xl:pt-0",
                div { class: "flex w-full max-w-[25rem] flex-col gap-4",
                    div { class: CARD,
                        AnimatedSize { content_class: "relative", {children} }
                    }
                    p { class: "text-muted-foreground px-2 text-center text-xs text-balance",
                        "{footer}"
                    }
                }
            }
            {announcer}
        }
    }
}

/// What one step shows: the swap keeps the last content of a step that
/// leaves, as the React item keeps the last element of a key.
#[derive(Clone, PartialEq)]
struct StepContent {
    key: &'static str,
    element: Element,
}

fn key_of_content(content: &StepContent) -> &'static str {
    content.key
}

/// One step, entering, at rest or leaving.
#[component]
fn StepRow(content: StepContent, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            class: "flex flex-col gap-6",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content.element}
        }
    }
}

/// The card resizes around it while one step gives way to the next.
#[component]
pub fn StepSwap(step_key: &'static str, children: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = step_variants_of(should_reduce_motion());
    let content = StepContent {
        key: step_key,
        element: children,
    };
    let list = use_swap(&content, key_of_content);
    let rows = list.rows();
    rsx! {
        for row in rows {
            StepRow {
                key: "{row.key}",
                content: row.item,
                presence: row.presence,
                motion,
            }
        }
    }
}

/// The title takes the focus when a person moves to its step, so a screen reader says where they
/// are. The demonstration never moves the focus there.
#[component]
pub fn CardHead(mark: Element, #[props(into)] title: String, children: Element) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            {mark}
            div { class: "flex flex-col gap-1.5",
                h1 {
                    "data-step-heading": "true",
                    tabindex: "-1",
                    class: "text-xl font-semibold text-balance outline-none",
                    "{title}"
                }
                div { class: "text-muted-foreground text-[13px] text-pretty", {children} }
            }
        }
    }
}

/// Rendered inside a `Field`, so the control points to it. It grows in and folds away.
#[component]
pub fn FieldProblem(problem: Option<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = problem_variants_of(should_reduce_motion());
    let has_problem = problem.is_some();
    let presence = use_presence(has_problem, motion);
    // The problem folds away with the last words it showed.
    let mut kept_problem = use_hook(|| CopyValue::new(String::new()));
    if let Some(text) = problem {
        kept_problem.set(text);
    }
    let shown_problem = kept_problem.cloned();
    rsx! {
        if presence.is_mounted() {
            div {
                class: "overflow-hidden",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                FieldError { matching: ErrorMatch::Always, class: "pt-1.5", "{shown_problem}" }
            }
        }
    }
}
