use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

/// Where the code stands.
#[derive(Clone, Copy, PartialEq)]
enum CodeStatus {
    Entry,
    Invalid,
    Verified,
}

/// What the dialog shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Step {
    Entry,
    Verified,
}

const CORRECT_CODE: &str = "6548";

const CODE_LENGTH: usize = 4;

const LATER_POSITIONS: [usize; 3] = [2, 3, 4];

const BRAND_STYLE: &str = "--gem:var(--primary)";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const MARK_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const MARK_VARIANTS: PresenceMotion = PresenceMotion {
    initial: MARK_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: MARK_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const CONTENT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const CONTENT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: CONTENT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: CONTENT_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn mark_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    MARK_VARIANTS
}

fn content_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    CONTENT_VARIANTS
}

fn step_of(status: CodeStatus) -> Step {
    if status == CodeStatus::Verified {
        return Step::Verified;
    }
    Step::Entry
}

fn title_of(step: Step) -> &'static str {
    match step {
        Step::Entry => "Enter the confirmation code",
        Step::Verified => "Email confirmed",
    }
}

fn description_of(step: Step) -> String {
    match step {
        Step::Entry => format!(
            "We sent a 4-digit code to amara@example.com. For this preview, use {CORRECT_CODE}."
        ),
        Step::Verified => "Your address is verified. You can close this window.".to_string(),
    }
}

fn digit_label_of(position: usize) -> String {
    format!("Digit {position} of {CODE_LENGTH}")
}

fn focus_by_id(id: &str) {
    let script = format!("document.getElementById({id:?})?.focus()");
    document::eval(&script);
}

/// What the code entry and the close button read.
#[derive(Clone, PartialEq)]
struct CodeEntry {
    code: Signal<String>,
    status: Signal<CodeStatus>,
    otp_id: String,
    close_id: String,
    content_variants: PresenceMotion,
}

#[component]
fn AcmeMark() -> Element {
    rsx! {
        span {
            "aria-hidden": "true",
            style: BRAND_STYLE,
            class: "gem-plate flex size-10 shrink-0 items-center justify-center rounded-xl",
            svg {
                "viewBox": "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                "stroke-width": "2.25",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                class: "size-5",
                path { "d": "M12 4.5 20 19H4l8-14.5Z" }
                path { "d": "M8.75 14h6.5" }
            }
        }
    }
}

/// The mark of a step: the brand while the code is due, a success orb
/// once it is confirmed.
#[component]
fn MarkSwap(step: Step, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if step == Step::Verified {
                StatusOrb { tone: StatusOrbTone::Success }
            } else {
                AcmeMark {}
            }
        }
    }
}

/// The title of a step, entering and leaving its place.
#[component]
fn TitleSwap(step: Step, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let title = title_of(step);
    rsx! {
        span {
            class: "block",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{title}"
        }
    }
}

/// The description of a step, entering and leaving its place.
#[component]
fn DescriptionSwap(step: Step, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let description = description_of(step);
    rsx! {
        span {
            class: "block",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{description}"
        }
    }
}

/// The body of a step: the code entry, or the close button once confirmed.
#[component]
fn BodySwap(step: Step, presence: PresenceRow, entry: CodeEntry) -> Element {
    let presence = use_row_presence(presence, entry.content_variants);
    let close_class = button_variants(ButtonVariant::Default, ButtonSize::Lg);
    if step == Step::Verified {
        return rsx! {
            div {
                class: "flex justify-center",
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                DialogClose { class: close_class, id: "{entry.close_id}", "Close" }
            }
        };
    }
    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            CodeFields { entry }
        }
    }
}

/// The code's label, its four slots, the error, and the resend link.
#[component]
fn CodeFields(entry: CodeEntry) -> Element {
    let CodeEntry {
        mut code,
        mut status,
        otp_id,
        ..
    } = entry;
    let is_invalid = status() == CodeStatus::Invalid;
    let error = use_presence(is_invalid, FADE_VARIANTS);
    let focus_id = otp_id.clone();
    let update_code = move |next_code: String| {
        let is_retyping = !next_code.is_empty();
        code.set(next_code);
        let was_invalid = *status.peek() == CodeStatus::Invalid;
        if was_invalid && is_retyping {
            status.set(CodeStatus::Entry);
        }
    };
    let verify_code = move |complete_code: String| {
        if complete_code == CORRECT_CODE {
            status.set(CodeStatus::Verified);
            return;
        }
        status.set(CodeStatus::Invalid);
        code.set(String::new());
        focus_by_id(&focus_id);
    };
    rsx! {
        label { r#for: "{otp_id}", class: "sr-only", "Confirmation code" }
        OtpField {
            id: "{otp_id}",
            length: CODE_LENGTH,
            value: code(),
            on_value_change: update_code,
            on_value_complete: verify_code,
            OtpFieldInput { aria_invalid: "{is_invalid}" }
            for position in LATER_POSITIONS {
                OtpFieldInput {
                    key: "{position}",
                    aria_label: digit_label_of(position),
                    aria_invalid: "{is_invalid}",
                }
            }
        }
        if error.is_mounted() {
            p {
                role: "alert",
                class: "text-destructive-ink text-center text-xs",
                style: error.style(),
                "data-ndekoui-presence": error.mark(),
                onmounted: move |event| error.on_mounted(event),
                "That code does not match. Check the email and try again."
            }
        }
        Button {
            r#type: "button",
            variant: ButtonVariant::Link,
            size: ButtonSize::Sm,
            "Resend code"
        }
    }
}

/// A code check in a dialog: four slots, an error on a wrong code, and a
/// success orb with a close button once the code matches.
#[component]
pub fn Dialog12() -> Element {
    let otp_id = use_id();
    let close_id = format!("{otp_id}-close");
    let mut code = use_signal(String::new);
    let mut status = use_signal(|| CodeStatus::Entry);
    let should_reduce_motion = use_prefers_reduced_motion();
    let mark_variants = mark_variants_of(should_reduce_motion());
    let content_variants = content_variants_of(should_reduce_motion());
    let step = step_of(status());
    let mark_swap = use_swap(&step, |step: &Step| *step);
    let mark_rows = mark_swap.rows();
    let title_swap = use_swap(&step, |step: &Step| *step);
    let title_rows = title_swap.rows();
    let description_swap = use_swap(&step, |step: &Step| *step);
    let description_rows = description_swap.rows();
    let body_swap = use_swap(&step, |step: &Step| *step);
    let body_rows = body_swap.rows();
    let focus_id = close_id.clone();
    // Effects run after the page has the render, and never on the server.
    use_effect(move || {
        let is_verified = status() == CodeStatus::Verified;
        if !is_verified {
            return;
        }
        focus_by_id(&focus_id);
    });
    let entry = CodeEntry {
        code,
        status,
        otp_id,
        close_id,
        content_variants,
    };
    let reset_on_open = move |open: bool| {
        if !open {
            return;
        }
        code.set(String::new());
        status.set(CodeStatus::Entry);
    };
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    rsx! {
        Dialog { on_open_change: reset_on_open,
            DialogTrigger { class: trigger_class, "Confirm email" }
            DialogContent { class: "max-w-md", content_class: "relative gap-5",
                div { class: "flex flex-col items-center gap-4",
                    span { class: "relative flex size-10 items-center justify-center",
                        for row in mark_rows {
                            MarkSwap {
                                key: "{row.key:?}",
                                step: row.item,
                                presence: row.presence,
                                motion: mark_variants,
                            }
                        }
                    }
                    DialogHeader { class: "px-8 text-center",
                        DialogTitle { class: "relative",
                            for row in title_rows {
                                TitleSwap {
                                    key: "{row.key:?}",
                                    step: row.item,
                                    presence: row.presence,
                                    motion: content_variants,
                                }
                            }
                        }
                        DialogDescription { class: "relative",
                            for row in description_rows {
                                DescriptionSwap {
                                    key: "{row.key:?}",
                                    step: row.item,
                                    presence: row.presence,
                                    motion: content_variants,
                                }
                            }
                        }
                    }
                }
                for row in body_rows {
                    BodySwap {
                        key: "{row.key:?}",
                        step: row.item,
                        presence: row.presence,
                        entry: entry.clone(),
                    }
                }
            }
        }
    }
}
