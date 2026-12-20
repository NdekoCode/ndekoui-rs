use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::LoaderCircleIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::field::{ErrorMatch, FieldError};

const PRODUCT_NAME: &str = "Tidewell";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const STEP_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const STEP_OUT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const STEP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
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
    animate: SHOWN,
    exit: STEP_HIDDEN,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const ERROR_VARIANTS: PresenceMotion = PresenceMotion {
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

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-7";

fn step_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    STEP_VARIANTS
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn error_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ERROR_VARIANTS
}

#[component]
fn BrandMark() -> Element {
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
                "stroke": "white",
                "stroke-opacity": "0.7",
                "stroke-width": "1.8",
                "stroke-linecap": "round",
            }
            path {
                "d": "M5 15.5q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0",
                "fill": "none",
                "stroke": "white",
                "stroke-width": "1.8",
                "stroke-linecap": "round",
            }
        }
    }
}

/// A focused page: the window colour, the mark and its name, one card in
/// the middle.
#[component]
pub fn AuthFrame(footer: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col",
            header { class: "flex h-14 shrink-0 items-center gap-2 px-4 sm:px-6",
                BrandMark {}
                span { class: "text-sm font-semibold", "{PRODUCT_NAME}" }
            }
            main { class: "flex flex-1 flex-col items-center px-4 pt-4 pb-16 sm:justify-center sm:pt-0",
                div { class: "flex w-full max-w-[25rem] flex-col gap-4",
                    div { class: CARD,
                        AnimatedSize { content_class: "relative", {children} }
                    }
                    p { class: "text-muted-foreground px-2 text-center text-xs text-balance",
                        "{footer}"
                    }
                }
            }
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

/// The step's mark: its icon on a raised tile.
#[component]
pub fn MarkTile(children: Element) -> Element {
    rsx! {
        span { class: "keycap-3d text-muted-foreground flex size-10 items-center justify-center rounded-lg",
            {children}
        }
    }
}

/// Puts the focus on a mounted element.
fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

/// The step's mark, title and lead. With `auto_focus_title` the title takes
/// the focus when the step opens, so screen readers hear where they are.
#[component]
pub fn CardHead(
    mark: Element,
    title: &'static str,
    #[props(default)] auto_focus_title: bool,
    children: Element,
) -> Element {
    let mount_title = move |event: MountedEvent| {
        if auto_focus_title {
            focus_mounted(event);
        }
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            {mark}
            div { class: "flex flex-col gap-1.5",
                h1 {
                    tabindex: "-1",
                    onmounted: mount_title,
                    class: "text-xl font-semibold text-balance outline-none",
                    "{title}"
                }
                p { class: "text-muted-foreground text-[13px] text-pretty", {children} }
            }
        }
    }
}

/// Rendered inside a `Field`, so the error is tied to its control. It grows
/// in and folds away.
#[component]
pub fn ErrorPresence(error: Option<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = error_variants_of(should_reduce_motion());
    let has_error = error.is_some();
    let presence = use_presence(has_error, motion);
    // The error folds away with the last words it showed.
    let mut kept_error = use_hook(|| CopyValue::new(String::new()));
    if let Some(text) = error {
        kept_error.set(text);
    }
    let shown_error = kept_error.cloned();
    rsx! {
        if presence.is_mounted() {
            div {
                class: "overflow-hidden",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                FieldError { matching: ErrorMatch::Always, class: "pt-1.5", "{shown_error}" }
            }
        }
    }
}

/// The working spinner, as a list of none or one.
fn spinners_of(is_working: bool) -> Vec<&'static str> {
    if is_working {
        return vec!["spinner"];
    }
    Vec::new()
}

fn working_label_of(is_working: bool, label: &'static str, working_label: &'static str) -> String {
    if is_working {
        return working_label.to_string();
    }
    label.to_string()
}

/// The spinner, entering and leaving its place.
#[component]
fn SpinnerRow(presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            LoaderCircleIcon { class: "animate-spin" }
        }
    }
}

/// One label, entering and leaving its place.
#[component]
fn LabelRow(
    label: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    class: Option<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}

/// Becomes its working state in place: a spinner joins the label and the
/// pill resizes to it.
#[component]
pub fn SubmitButton(label: &'static str, working_label: &'static str, is_working: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let spinners = spinners_of(is_working);
    let shown_label = working_label_of(is_working, label, working_label);
    let spinner_list = use_presence_list(
        &spinners,
        |spinner: &&'static str| *spinner,
        PresenceMode::PopLayout,
    );
    let spinner_rows = spinner_list.rows();
    let label_list = use_swap(&shown_label, String::clone);
    let label_rows = label_list.rows();
    rsx! {
        Button {
            r#type: "submit",
            size: ButtonSize::Lg,
            disabled: is_working,
            focusable_when_disabled: true,
            class: "w-full data-disabled:opacity-100 sm:w-auto",
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "relative flex items-center gap-2",
                for row in spinner_rows {
                    SpinnerRow {
                        key: "{row.key}",
                        presence: row.presence,
                        motion: variants,
                    }
                }
                for row in label_rows {
                    LabelRow {
                        key: "{row.key}",
                        label: row.item,
                        presence: row.presence,
                        motion: variants,
                    }
                }
            }
        }
    }
}

/// A label that swaps in place as its text changes, the box resizing to it.
#[component]
pub fn SwapLabel(text: String) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let list = use_swap(&text, String::clone);
    let rows = list.rows();
    rsx! {
        AnimatedSize {
            r#as: AnimatedSizeAs::Span,
            axis: SizeAxis::Width,
            content_class: "relative flex",
            for row in rows {
                LabelRow {
                    key: "{row.key}",
                    label: row.item,
                    presence: row.presence,
                    motion: variants,
                    class: "tabular-nums",
                }
            }
        }
    }
}

/// Counts down once a second while it is above zero. Setting the seconds
/// starts it again.
pub fn use_countdown() -> Signal<u32> {
    let mut seconds = use_signal(|| 0_u32);
    use_cleanup_effect(move || {
        let current = seconds();
        if current == 0 {
            return;
        }
        let tick = move || seconds.set(current - 1);
        let timer = start_timeout(tick, 1000);
        on_cleanup(move || timer.clear());
    });
    seconds
}

/// The seconds as a clock, as `0:30`.
pub fn clock_of(total_seconds: u32) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes}:{seconds:02}")
}
