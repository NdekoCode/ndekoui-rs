use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, EyeIcon, EyeOffIcon};
use ndekoui_dioxus::use_id;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{AuthCard, AuthHead, ErrorPresence, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const SAVE_MS: u64 = 1200;

const CURRENT_PASSWORD: &str = "harbour-lamp-42";

const MIN_LENGTH: usize = 12;

const RULE: &str = "flex items-center gap-2 text-xs transition-colors duration-150";

const RULE_MARK: &str = "flex size-4 shrink-0 items-center justify-center rounded-full transition-colors duration-150 [&>svg]:size-3";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Saving,
    Saved,
}

type Rule = (&'static str, bool);

fn rules_of(next: &str, current: &str) -> [Rule; 3] {
    let is_long = next.chars().count() >= MIN_LENGTH;
    let has_letter = next.chars().any(char::is_alphabetic);
    let has_other = next.chars().any(|character| !character.is_alphabetic());
    let is_mixed = has_letter && has_other;
    let is_new = !next.is_empty() && next != current;
    [
        ("12 characters or more", is_long),
        ("Letters with a number or a symbol", is_mixed),
        ("Different from the current one", is_new),
    ]
}

fn passes_all(rules: [Rule; 3]) -> bool {
    rules.iter().all(|(_, is_met)| *is_met)
}

fn current_problem_of(current: &str) -> Option<String> {
    if current.is_empty() {
        return Some("Enter your current password".to_string());
    }
    if current != CURRENT_PASSWORD {
        return Some("This is not your current password".to_string());
    }
    None
}

fn rule_tone_of(is_met: bool) -> &'static str {
    if is_met {
        return "text-foreground";
    }
    "text-muted-foreground"
}

fn mark_tone_of(is_met: bool) -> &'static str {
    if is_met {
        return "bg-success/15 text-success-foreground";
    }
    "bg-foreground/[0.06] text-transparent"
}

fn input_type_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "text";
    }
    "password"
}

fn reveal_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide password";
    }
    "Show password"
}

fn saved_line_of(signs_out: bool) -> &'static str {
    if signs_out {
        return "Your 3 other devices are signed out. This one stays open.";
    }
    "Your other devices stay signed in."
}

fn step_key_of(phase: Phase) -> &'static str {
    if phase == Phase::Saved {
        return "saved";
    }
    "form"
}

#[component]
fn PasswordInput(
    value: String,
    autocomplete: &'static str,
    on_value_change: EventHandler<String>,
) -> Element {
    let mut is_shown = use_signal(|| false);
    rsx! {
        div { class: "relative",
            Input {
                r#type: input_type_of(is_shown()),
                autocomplete,
                value,
                on_value_change: move |next: String| on_value_change.call(next),
                class: "pe-9",
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "text-muted-foreground absolute inset-y-0 end-0.5 my-auto",
                aria_label: reveal_label_of(is_shown()),
                onclick: move |_| is_shown.toggle(),
                if is_shown() {
                    EyeOffIcon { class: "size-4" }
                } else {
                    EyeIcon { class: "size-4" }
                }
            }
        }
    }
}

#[component]
pub fn AuthKit34() -> Element {
    let mut current = use_signal(String::new);
    let mut current_error = use_signal(|| None::<String>);
    let mut next = use_signal(String::new);
    let mut signs_out = use_signal(|| true);
    let mut phase = use_signal(|| Phase::Editing);
    let timeouts = use_timeouts();
    let checkbox_id = use_id();
    let rules = rules_of(&next.read(), &current.read());
    let is_weak = !passes_all(rules);
    let has_error = current_error.read().is_some();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let problem = current_problem_of(&current.peek());
        let has_problem = problem.is_some();
        current_error.set(problem);
        let is_editing = *phase.peek() == Phase::Editing;
        let can_save = !has_problem && !is_weak && is_editing;
        if can_save {
            phase.set(Phase::Saving);
            timeouts.schedule(move || phase.set(Phase::Saved), SAVE_MS);
        }
    };
    let restart = move |_: MouseEvent| {
        current.set(String::new());
        next.set(String::new());
        phase.set(Phase::Editing);
    };
    let step = match phase() {
        Phase::Saved => rsx! {
            DrawnCheck { tone: DrawnCheckTone::Success, class: "self-center" }
            div { role: "status", class: "flex flex-col gap-1.5 text-center",
                h2 { class: "text-lg font-semibold text-balance", "Password changed" }
                p { class: "text-muted-foreground text-[13px] text-pretty", {saved_line_of(signs_out())} }
            }
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Lg, onclick: restart, "Change it again" }
        },
        _ => rsx! {
            AuthHead { title: "Change your password",
                "For this demo the current one is "
                span { class: "text-foreground font-medium", "{CURRENT_PASSWORD}" }
            }
            form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-5",
                Field { invalid: has_error, class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Current password" }
                    PasswordInput {
                        value: current(),
                        autocomplete: "current-password",
                        on_value_change: move |value: String| {
                            current.set(value);
                            current_error.set(None);
                        },
                    }
                    ErrorPresence { error: current_error() }
                }
                Field { class: "gap-1.5",
                    FieldLabel { "New password" }
                    PasswordInput {
                        value: next(),
                        autocomplete: "new-password",
                        on_value_change: move |value: String| next.set(value),
                    }
                    ul { class: "flex flex-col gap-1.5 pt-1.5",
                        for (label, is_met) in rules {
                            li { key: "{label}", class: cn(&[RULE, rule_tone_of(is_met)]),
                                span { class: cn(&[RULE_MARK, mark_tone_of(is_met)]), CheckIcon {} }
                                "{label}"
                                if is_met {
                                    span { class: "sr-only", "done" }
                                }
                            }
                        }
                    }
                }
                label { r#for: checkbox_id.clone(), class: "bg-foreground/[0.03] flex cursor-pointer items-start gap-3 rounded-lg p-3 text-[13px]",
                    Checkbox {
                        id: checkbox_id.clone(),
                        checked: signs_out(),
                        on_checked_change: move |is_on: bool| signs_out.set(is_on),
                    }
                    span { class: "flex flex-col gap-0.5",
                        span { class: "font-medium", "Sign out my 3 other devices" }
                        span { class: "text-muted-foreground text-xs text-pretty",
                            "Best if you think someone knows your password"
                        }
                    }
                }
                SubmitButton {
                    label: "Change password",
                    working_label: "Changing",
                    is_working: phase() == Phase::Saving,
                    disabled: is_weak,
                }
            }
        },
    };
    rsx! {
        AuthCard {
            StepSwap { step_key: step_key_of(phase()), {step} }
        }
    }
}
