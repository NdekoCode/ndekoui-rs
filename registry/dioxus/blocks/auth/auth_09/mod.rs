pub mod data;
pub mod parts;
pub mod password_field;
pub mod profile_card;
pub mod rules;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftIcon, CheckIcon, FeatherIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{
    CREATE_MS, DONE, PRODUCT_NAME, STEP_COUNT, STEPS, TOPIC_LIMIT, TOPICS, headline_problem_of,
    position_of,
};
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::password_field::{PasswordField, RuleList};
use self::profile_card::ProfileCard;
use self::rules::{email_problem_of, password_problem_of, required_problem_of};

const TOPIC: &str = "hairline-ring ring-foreground/12 bg-card text-muted-foreground hover:text-foreground aria-pressed:bg-primary/[0.08] aria-pressed:text-primary-ink aria-pressed:ring-primary/40 focus-visible:ring-ring/25 flex h-9 cursor-pointer items-center gap-1.5 rounded-full px-3.5 text-[13px] font-medium outline-none transition-[background-color,color,scale,opacity] duration-150 focus-visible:ring-[3px] active:scale-[0.97] disabled:pointer-events-none disabled:opacity-50 motion-reduce:active:scale-100";

fn key_of(step: usize) -> &'static str {
    let info = STEPS.get(step);
    let Some(info) = info else {
        return "done";
    };
    info.key
}

fn fill_of(index: usize, step: usize) -> &'static str {
    if index <= step {
        return "bg-primary block h-1 origin-left rounded-full transition-[scale] duration-200 ease-(--ease-out-strong)";
    }
    "bg-primary block h-1 origin-left scale-x-0 rounded-full transition-[scale] duration-200 ease-(--ease-out-strong)"
}

#[component]
fn Progress(step: usize) -> Element {
    let position = position_of(step + 1);
    let info = STEPS.get(step);
    let name = info.map_or("Done", |info| info.name);
    rsx! {
        div { class: "flex flex-col gap-2",
            div {
                role: "progressbar",
                aria_label: "Sign-up progress",
                aria_valuemin: "1",
                aria_valuemax: "{STEP_COUNT}",
                aria_valuenow: "{position}",
                aria_valuetext: "Step {position} of {STEP_COUNT}, {name}",
                class: "grid grid-cols-4 gap-1.5",
                for index in 0..STEP_COUNT {
                    span { key: "{index}", class: "bg-foreground/[0.08] block overflow-hidden rounded-full",
                        span { class: fill_of(index, step) }
                    }
                }
            }
            p { class: "text-muted-foreground text-xs tabular-nums",
                "Step {position} of {STEP_COUNT}, {name}"
            }
        }
    }
}

#[component]
fn ReviewRow(label: &'static str, value: String, on_edit: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex items-center gap-3 py-2.5",
            div { class: "min-w-0 flex-1",
                dt { class: "text-muted-foreground text-xs", "{label}" }
                dd { class: "truncate text-[13px] font-medium", "{value}" }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                aria_label: "Edit {label}",
                onclick: move |_| on_edit.call(()),
                "Edit"
            }
        }
    }
}

#[component]
pub fn Auth09() -> Element {
    let mut step = use_signal(|| 0_usize);
    let mut has_moved = use_signal(|| false);
    let mut is_creating = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);
    let mut password = use_signal(String::new);
    let mut password_error = use_signal(|| None::<String>);
    let mut name = use_signal(String::new);
    let mut name_error = use_signal(|| None::<String>);
    let mut headline = use_signal(String::new);
    let mut headline_error = use_signal(|| None::<String>);
    let mut topics = use_signal(Vec::<&'static str>::new);

    use_delay(is_creating, CREATE_MS, move || {
        is_creating.set(false);
        step.set(DONE);
    });

    let mut go_to = move |next: usize| {
        has_moved.set(true);
        step.set(next);
    };

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if is_creating() {
            return;
        }
        let current = *step.peek();
        let has_problem = match current {
            0 => {
                let email_problem = email_problem_of(&email.peek());
                let password_problem = password_problem_of(&password.peek());
                let has_email_problem = email_problem.is_some();
                let has_password_problem = password_problem.is_some();
                email_error.set(email_problem);
                password_error.set(password_problem);
                has_email_problem || has_password_problem
            }
            1 => {
                let name_problem = required_problem_of(&name.peek(), "Enter your name");
                let headline_problem = headline_problem_of(&headline.peek());
                let has_name_problem = name_problem.is_some();
                let has_headline_problem = headline_problem.is_some();
                name_error.set(name_problem);
                headline_error.set(headline_problem);
                has_name_problem || has_headline_problem
            }
            _ => false,
        };
        if has_problem {
            focus_problem();
            return;
        }
        let is_last = current + 1 == STEP_COUNT;
        if is_last {
            is_creating.set(true);
            return;
        }
        go_to(current + 1);
    };

    let mut toggle_topic = move |topic: &'static str| {
        let is_chosen = topics.peek().contains(&topic);
        if is_chosen {
            topics.write().retain(|chosen| *chosen != topic);
            return;
        }
        topics.write().push(topic);
    };

    let start_again = move |_| {
        email.set(String::new());
        password.set(String::new());
        name.set(String::new());
        headline.set(String::new());
        topics.set(Vec::new());
        step.set(0);
    };

    let current = step();
    let takes_focus = *has_moved.peek();
    let chosen = topics();
    let is_full = chosen.len() == TOPIC_LIMIT;
    let topic_line = chosen.join(", ");
    let shown_topics = match chosen.is_empty() {
        true => "None picked".to_string(),
        false => topic_line,
    };
    let shown_headline = match headline.read().trim().is_empty() {
        true => "Left empty".to_string(),
        false => headline.read().trim().to_string(),
    };

    let fields = match current {
        0 => rsx! {
            TextField {
                label: "Email",
                kind: "email",
                autocomplete: "email",
                placeholder: "name@company.com",
                value: email,
                error: email_error,
            }
            PasswordField {
                label: "Choose a password",
                autocomplete: "new-password",
                value: password,
                error: password_error,
            }
            RuleList { password }
        },
        1 => rsx! {
            TextField {
                label: "Your name",
                autocomplete: "name",
                placeholder: "Oriane Veldt",
                value: name,
                error: name_error,
            }
            TextField {
                label: "One line about you",
                placeholder: "Makes boxes out of old maps",
                hint: "Optional, up to 60 characters.",
                value: headline,
                error: headline_error,
            }
        },
        2 => rsx! {
            div {
                role: "group",
                aria_label: "Topics",
                class: "flex flex-wrap gap-2",
                for topic in TOPICS {
                    button {
                        key: "{topic}",
                        r#type: "button",
                        aria_pressed: chosen.contains(&topic).to_string(),
                        disabled: is_full && !chosen.contains(&topic),
                        onclick: move |_| toggle_topic(topic),
                        class: TOPIC,
                        if chosen.contains(&topic) {
                            CheckIcon { class: "size-3.5" }
                        }
                        "{topic}"
                    }
                }
            }
            p { aria_live: "polite", class: "text-muted-foreground text-xs tabular-nums",
                "{chosen.len()} of {TOPIC_LIMIT} picked"
            }
        },
        _ => rsx! {
            dl { class: "hairline-divide-y divide-border bg-card hairline-ring ring-border rounded-xl px-4 py-1",
                ReviewRow {
                    label: "Email",
                    value: email.read().trim().to_string(),
                    on_edit: move |_| go_to(0),
                }
                ReviewRow {
                    label: "Name",
                    value: name.read().trim().to_string(),
                    on_edit: move |_| go_to(1),
                }
                ReviewRow {
                    label: "One line",
                    value: shown_headline,
                    on_edit: move |_| go_to(1),
                }
                ReviewRow {
                    label: "Topics",
                    value: shown_topics,
                    on_edit: move |_| go_to(2),
                }
            }
        },
    };

    let is_last = current + 1 == STEP_COUNT;
    let submit_label = match is_last {
        true => "Create account",
        false => "Continue",
    };

    let shown_step = match STEPS.get(current) {
        Some(info) => rsx! {
            StepTitle { title: info.title, takes_focus, "{info.line}" }
            form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-5",
                {fields}
                div { class: "flex gap-2",
                    if current > 0 {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Lg,
                            disabled: is_creating(),
                            onclick: move |_| go_to(current - 1),
                            ArrowLeftIcon {}
                            "Back"
                        }
                    }
                    SubmitButton {
                        label: submit_label,
                        working_label: "Creating account",
                        is_working: is_creating(),
                        class: "min-w-0 flex-1",
                    }
                }
            }
        },
        None => rsx! {
            StatusOrb { tone: StatusOrbTone::Success }
            StepTitle { title: "Welcome, {name.read().trim()}", takes_focus: true,
                "Your profile is live. Confirm your email within a week to keep posting."
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: start_again,
                "Create another account"
            }
        },
    };

    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-background text-foreground grid min-h-dvh w-full lg:grid-cols-[minmax(0,1fr)_26rem]",
            main { class: "flex min-w-0 flex-col gap-10 px-5 py-6 sm:px-10",
                BrandLine { name: PRODUCT_NAME,
                    FeatherIcon { class: "size-4" }
                }
                div { class: "mx-auto flex w-full max-w-md flex-1 flex-col justify-center gap-8",
                    Progress { step: current }
                    AnimatedSize { content_class: "relative",
                        StepSwap { step_key: key_of(current), {shown_step} }
                    }
                }
            }
            aside {
                aria_label: "Your profile card",
                class: "bg-sidebar flex flex-col items-center justify-center gap-4 px-5 py-10",
                ProfileCard { name, headline, topics }
                p { class: "text-muted-foreground text-xs", "How members will see you" }
            }
        }
    }
}
