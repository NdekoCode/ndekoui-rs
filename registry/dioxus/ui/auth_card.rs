#![allow(dead_code, reason = "a screen uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::LoaderCircleIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::field::{ErrorMatch, FieldError};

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

const SHELL: &str =
    "bg-foreground/[0.035] hairline-ring ring-border w-full max-w-[25rem] min-w-0 rounded-2xl p-1";

const CARD: &str = "bg-card hairline-ring ring-border rounded-xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-[color-mix(in_oklab,var(--card),var(--foreground)_3%)]";

const FOOTER: &str = "text-muted-foreground px-6 py-3 text-center text-[13px] text-pretty";

const SUBMIT: &str = "w-full data-working:data-disabled:opacity-100";

const HEAD: &str = "flex flex-col items-center gap-4 text-center";

const DIVIDER: &str = "text-muted-foreground flex items-center gap-3 text-xs before:h-(--hairline) before:flex-1 before:bg-border after:h-(--hairline) after:flex-1 after:bg-border";

const FOCUS_STEP_TITLE: &str = r#"
const id = await dioxus.recv();
requestAnimationFrame(() => {
  const step = document.getElementById(id);
  const left = document.activeElement?.closest("[data-auth-step]");
  const comesFromSibling = left && left !== step && left.parentElement === step?.parentElement;
  if (!comesFromSibling) {
    return;
  }
  const title = step.querySelector("h2[tabindex='-1']");
  title?.focus({ preventScroll: true });
});
"#;

fn focus_step_title(step_id: &str) {
    let script = document::eval(FOCUS_STEP_TITLE);
    let _ = script.send(step_id.to_string());
}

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

#[derive(Clone, PartialEq)]
struct StepContent {
    key: &'static str,
    element: Element,
}

fn key_of_content(content: &StepContent) -> &'static str {
    content.key
}

#[component]
fn StepRow(content: StepContent, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let id = use_id();
    let step_id = id.clone();
    rsx! {
        div {
            id,
            "data-auth-step": "",
            class: "flex flex-col gap-6",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| {
                presence.on_mounted(event);
                focus_step_title(&step_id);
            },
            {content.element}
        }
    }
}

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

#[component]
pub fn AuthCard(
    #[props(into)] class: Option<String>,
    footer: Option<Element>,
    children: Element,
) -> Element {
    let extra = class.unwrap_or_default();
    let shell = cn(&[SHELL, &extra]);
    rsx! {
        div { "data-slot": "auth-card", class: shell,
            div { class: CARD,
                AnimatedSize { content_class: "relative flex flex-col gap-6", {children} }
            }
            if let Some(footer) = footer {
                div { class: FOOTER, {footer} }
            }
        }
    }
}

#[component]
pub fn AuthMark(children: Element) -> Element {
    rsx! {
        span { class: "keycap-3d text-foreground flex size-11 items-center justify-center rounded-lg [&>svg]:size-5",
            {children}
        }
    }
}

#[component]
pub fn AuthHead(
    mark: Option<Element>,
    #[props(into)] title: String,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let extra = class.unwrap_or_default();
    let head = cn(&[HEAD, &extra]);
    rsx! {
        div { class: head,
            {mark}
            div { class: "flex flex-col gap-1.5",
                h2 {
                    tabindex: "-1",
                    class: "text-lg font-semibold text-balance outline-none",
                    "{title}"
                }
                div { class: "text-muted-foreground text-[13px] text-pretty", {children} }
            }
        }
    }
}

#[component]
pub fn AuthDivider(#[props(into)] label: String) -> Element {
    rsx! {
        div { class: DIVIDER, "{label}" }
    }
}

#[component]
pub fn ErrorPresence(error: Option<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = error_variants_of(should_reduce_motion());
    let has_error = error.is_some();
    let presence = use_presence(has_error, motion);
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

fn spinners_of(is_working: bool) -> Vec<&'static str> {
    if is_working {
        return vec!["spinner"];
    }
    Vec::new()
}

fn working_label_of(is_working: bool, label: String, working_label: String) -> String {
    if is_working {
        return working_label;
    }
    label
}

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

#[component]
pub fn SubmitButton(
    #[props(into)] label: String,
    #[props(into)] working_label: String,
    is_working: bool,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let extra = class.unwrap_or_default();
    let button_class = cn(&[SUBMIT, &extra]);
    let is_blocked = is_working || disabled;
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
            disabled: is_blocked,
            focusable_when_disabled: true,
            "data-working": is_working.then_some("true"),
            class: button_class,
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

pub fn clock_of(total_seconds: u32) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes}:{seconds:02}")
}
