use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BotIcon, HandIcon};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::auth_kit_24::parts::done_step::DoneStep;
use crate::components::auth_kit_24::parts::step_action::StepAction;
use crate::components::auth_kit_24::parts::timing::use_after;
use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap};
use crate::components::button::{Button, ButtonSize, ButtonVariant};

const HOLD_MS: u64 = 2000;

const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

const EARLY: &str = "Almost. Keep holding until the button is full";

const ANSWERS: [&str; 3] = ["Harbor", "Heron", "Hammer"];

const RIGHT_ANSWER: &str = "Heron";

const HOLD_BUTTON: &str = "h-12 w-full touch-manipulation select-none [-webkit-touch-callout:none]";

const HOLD_CONTENT: &str = "flex items-center justify-center gap-2";

const FILL_LAYER: &str = "bg-primary text-primary-foreground pointer-events-none absolute inset-0 flex items-center justify-center gap-2 rounded-[inherit]";

const FILL_BY_CLIP: &str = "[clip-path:inset(0_100%_0_0)] transition-[clip-path] duration-200 ease-(--ease-out-strong) group-data-filled/button:[clip-path:inset(0)] group-data-filled/button:duration-2000 group-data-filled/button:ease-linear";

const FILL_BY_FADE: &str = "opacity-0 transition-opacity duration-200 ease-(--ease-out-strong) group-data-filled/button:opacity-100 group-data-filled/button:duration-2000 group-data-filled/button:ease-linear";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Hold,
    Question,
    Verified,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Hold => "hold",
        Step::Question => "question",
        Step::Verified => "verified",
    }
}

fn fill_motion_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return FILL_BY_FADE;
    }
    FILL_BY_CLIP
}

fn filled_mark_of(is_filled: bool) -> Option<&'static str> {
    is_filled.then_some("true")
}

fn is_hold_key(event: &KeyboardEvent) -> bool {
    let key = event.key().to_string();
    HOLD_KEYS.contains(&key.as_str())
}

#[component]
fn HoldButton(on_held: EventHandler<()>, on_early: EventHandler<()>) -> Element {
    let mut is_holding = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let finish = move || {
        is_holding.set(false);
        on_held.call(());
    };
    use_after(move || *is_holding.read(), HOLD_MS, finish);

    let mut release = move || {
        let was_holding = *is_holding.peek();
        if !was_holding {
            return;
        }
        is_holding.set(false);
        on_early.call(());
    };
    let press_pointer = move |event: PointerEvent| {
        let is_primary_button = event.trigger_button() == Some(MouseButton::Primary);
        if is_primary_button {
            is_holding.set(true);
        }
    };
    let press_key = move |event: KeyboardEvent| {
        if !is_hold_key(&event) {
            return;
        }
        event.prevent_default();
        if event.is_auto_repeating() {
            return;
        }
        is_holding.set(true);
    };
    let release_key = move |event: KeyboardEvent| {
        if is_hold_key(&event) {
            release();
        }
    };
    let fill_motion = fill_motion_of(should_reduce_motion());
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::Lg,
            class: HOLD_BUTTON,
            "data-filled": filled_mark_of(is_holding()),
            onpointerdown: press_pointer,
            onpointerup: move |_| release(),
            onpointerleave: move |_| release(),
            onpointercancel: move |_| release(),
            onkeydown: press_key,
            onkeyup: release_key,
            onblur: move |_| release(),
            oncontextmenu: move |event: MouseEvent| event.prevent_default(),
            span { class: HOLD_CONTENT,
                HandIcon {}
                "Press and hold"
            }
            span { "aria-hidden": "true", class: cn(&[FILL_LAYER, fill_motion]),
                HandIcon {}
                "Press and hold"
            }
        }
    }
}

#[component]
pub fn AuthKit24() -> Element {
    let mut step = use_signal(|| Step::Hold);
    let mut problem = use_signal(|| None::<String>);
    let mut open = move |next: Step| {
        problem.set(None);
        step.set(next);
    };
    let mut pick = move |answer: &'static str| {
        if answer == RIGHT_ANSWER {
            open(Step::Verified);
            return;
        }
        let text = format!("{answer} is not a bird. Pick another word");
        problem.set(Some(text));
    };

    let current = step();
    let shown_step = match current {
        Step::Hold => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        BotIcon {}
                    }
                },
                title: "One quick check",
                "Hold the button for two seconds. A finger, a mouse, the space bar or Enter all work."
            }
            div {
                HoldButton {
                    on_held: move |_| open(Step::Verified),
                    on_early: move |_| problem.set(Some(EARLY.to_string())),
                }
                div { role: "status",
                    ErrorPresence { error: problem() }
                }
            }
            StepAction { is_quiet: true, on_action: move |_| open(Step::Question),
                "I cannot hold a button"
            }
        },
        Step::Question => rsx! {
            AuthHead { title: "Which one is a bird", "Pick one word instead of holding the button." }
            div {
                div { role: "group", "aria-label": "Answers", class: "grid gap-2 sm:grid-cols-3",
                    for answer in ANSWERS {
                        Button {
                            key: "{answer}",
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Lg,
                            onclick: move |_| pick(answer),
                            "{answer}"
                        }
                    }
                }
                div { role: "status",
                    ErrorPresence { error: problem() }
                }
            }
            StepAction { is_quiet: true, on_action: move |_| open(Step::Hold), "Back to the button" }
        },
        Step::Verified => rsx! {
            DoneStep {
                title: "Thank you, you are through",
                action: "Check again",
                on_action: move |_| open(Step::Hold),
                "We look at how the check was done, never at who you are."
            }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(current), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
