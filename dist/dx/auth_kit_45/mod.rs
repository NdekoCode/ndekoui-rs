use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, LoaderCircleIcon, XIcon};

use crate::components::auth_kit_45::parts::account_picture::{PicturePicker, PictureShape};
use crate::components::use_timeouts::use_timeouts;
use crate::components::auth_card::{AuthCard, AuthHead, ErrorPresence, StepSwap, SubmitButton};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;

const CHECK_MS: u64 = 500;

const SAVE_MS: u64 = 1100;

const MIN_USERNAME: usize = 3;

const MAX_USERNAME: usize = 20;

const TAKEN: [&str; 3] = ["ines", "admin", "halden"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum NameCheck {
    Empty,
    Short,
    Checking,
    Free,
    Taken,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Saving,
    Saved,
}

fn check_of(username: &str, checked: &str) -> NameCheck {
    if username.is_empty() {
        return NameCheck::Empty;
    }
    if username.len() < MIN_USERNAME {
        return NameCheck::Short;
    }
    if username != checked {
        return NameCheck::Checking;
    }
    if TAKEN.contains(&username) {
        return NameCheck::Taken;
    }
    NameCheck::Free
}

fn line_of(check: NameCheck, username: &str) -> String {
    match check {
        NameCheck::Empty => "People mention you with it. You can change it later.".to_string(),
        NameCheck::Short => format!("At least {MIN_USERNAME} characters"),
        NameCheck::Checking => "Checking".to_string(),
        NameCheck::Free => format!("@{username} is yours"),
        NameCheck::Taken => format!("@{username} belongs to someone else"),
    }
}

fn tone_of(check: NameCheck) -> &'static str {
    match check {
        NameCheck::Free => "text-success-foreground text-xs",
        NameCheck::Taken => "text-destructive-ink text-xs",
        _ => "text-muted-foreground text-xs",
    }
}

fn key_of(check: NameCheck) -> &'static str {
    match check {
        NameCheck::Checking => "checking",
        NameCheck::Free => "free",
        NameCheck::Taken => "taken",
        _ => "none",
    }
}

fn username_of(text: &str) -> String {
    let lower = text.to_lowercase();
    let is_allowed = |character: &char| character.is_ascii_alphanumeric() || *character == '_';
    let allowed = lower.chars().filter(is_allowed);
    allowed.take(MAX_USERNAME).collect()
}

fn name_problem_of(name: &str) -> Option<String> {
    if name.trim().is_empty() {
        return Some("Tell people what to call you".to_string());
    }
    None
}

fn seed_of(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "New person".to_string();
    }
    trimmed.to_string()
}

fn step_key_of(phase: Phase) -> &'static str {
    if phase == Phase::Saved {
        return "saved";
    }
    "form"
}

fn check_glyph(check: NameCheck) -> Element {
    match check {
        NameCheck::Checking => rsx! {
            LoaderCircleIcon { class: "text-muted-foreground size-4 animate-spin" }
        },
        NameCheck::Free => rsx! {
            CheckIcon { class: "text-success-foreground size-4" }
        },
        NameCheck::Taken => rsx! {
            XIcon { class: "text-destructive-ink size-4" }
        },
        _ => rsx! {},
    }
}

#[component]
pub fn AuthKit45() -> Element {
    let mut picture = use_signal(|| None::<String>);
    let mut name = use_signal(String::new);
    let mut name_error = use_signal(|| None::<String>);
    let mut username = use_signal(String::new);
    let mut checked = use_signal(String::new);
    let mut phase = use_signal(|| Phase::Editing);
    let timeouts = use_timeouts();
    let check = check_of(&username.read(), &checked.read());
    let is_taken = check == NameCheck::Taken;
    let is_free = check == NameCheck::Free;
    let has_error = name_error.read().is_some();
    let seed = seed_of(&name.read());

    use_cleanup_effect(move || {
        let current = username();
        let finish = move || checked.set(current);
        let timer = start_timeout(finish, CHECK_MS);
        on_cleanup(move || timer.clear());
    });

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let problem = name_problem_of(&name.peek());
        let has_problem = problem.is_some();
        name_error.set(problem);
        let is_editing = *phase.peek() == Phase::Editing;
        let can_save = !has_problem && is_free && is_editing;
        if can_save {
            phase.set(Phase::Saving);
            timeouts.schedule(move || phase.set(Phase::Saved), SAVE_MS);
        }
    };
    let edit = move |_: MouseEvent| {
        picture.set(None);
        phase.set(Phase::Editing);
    };
    let step = match phase() {
        Phase::Saved => rsx! {
            div { role: "status", class: "flex flex-col items-center gap-3 text-center",
                if let Some(url) = picture() {
                    img { src: url, alt: "", class: "size-20 rounded-full object-cover" }
                } else {
                    Avatar { seed: seed.clone(), class: "size-20" }
                }
                div { class: "flex min-w-0 flex-col gap-0.5",
                    h2 { class: "text-lg font-semibold text-balance", "{seed}" }
                    p { class: "text-muted-foreground text-[13px]", "@{username}" }
                }
            }
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Lg, class: "w-full", onclick: edit, "Edit the profile" }
        },
        _ => rsx! {
            AuthHead { title: "Complete your profile", "This is how colleagues recognise you." }
            form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-5",
                PicturePicker {
                    shape: PictureShape::Round,
                    label: "Your picture",
                    on_picture: move |url: Option<String>| picture.set(url),
                    fallback: rsx! {
                        Avatar { seed: seed.clone(), class: "size-full" }
                    },
                }
                Field { invalid: has_error, class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Display name" }
                    Input {
                        autocomplete: "name",
                        placeholder: "Ines Valcourt",
                        value: name(),
                        on_value_change: move |value: String| {
                            name.set(value);
                            name_error.set(None);
                        },
                    }
                    ErrorPresence { error: name_error() }
                }
                Field { invalid: is_taken, class: "gap-1.5",
                    FieldLabel { "Username" }
                    div { class: "relative",
                        span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 start-2.5 flex items-center text-base md:text-[13px]", "@" }
                        Input {
                            autocomplete: "username",
                            "autocapitalize": "none",
                            "spellcheck": "false",
                            placeholder: "ines_v",
                            value: username(),
                            on_value_change: move |value: String| username.set(username_of(&value)),
                            class: "ps-8 pe-9 md:ps-7",
                        }
                        span { class: "absolute inset-y-0 end-2.5 flex items-center",
                            Swap { swap_key: key_of(check), {check_glyph(check)} }
                        }
                    }
                    p { "aria-live": "polite", class: tone_of(check), {line_of(check, &username.read())} }
                }
                SubmitButton {
                    label: "Save and continue",
                    working_label: "Saving",
                    is_working: phase() == Phase::Saving,
                    disabled: !is_free,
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

/// The parts this component shares with others of its category.
pub mod parts;
