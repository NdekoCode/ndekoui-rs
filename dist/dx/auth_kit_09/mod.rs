use dioxus::prelude::*;
use ndekoui_dioxus::icons::Building2Icon;

use crate::components::auth_kit_09::parts::done_step::DoneStep;
use crate::components::auth_kit_09::parts::email::email_problem_of;
use crate::components::auth_kit_09::parts::email_field::EmailField;
use crate::components::auth_kit_09::parts::preview_note::PreviewNote;
use crate::components::auth_kit_09::parts::step_action::StepAction;
use crate::components::auth_kit_09::parts::timing::use_after;
use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::chat_motion::Fold;
use crate::components::company_mark::CompanyMark;
use crate::components::selected_mark::SelectedMark;

const REDIRECT_MS: u64 = 1600;

const UNKNOWN: &str = "No organization has set up single sign-on for this domain";

#[derive(Debug, PartialEq, Eq)]
struct Organization {
    name: &'static str,
    domain: &'static str,
    provider: &'static str,
}

const ORGANIZATIONS: [Organization; 2] = [
    Organization {
        name: "Fernhollow",
        domain: "fernhollow.example",
        provider: "Fernhollow staff portal",
    },
    Organization {
        name: "Tarn and Ash",
        domain: "tarnandash.example",
        provider: "Studio directory",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Email,
    Redirecting,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Email | Step::Redirecting => "email",
        Step::Done => "done",
    }
}

fn organization_index_of(email: &str) -> Option<usize> {
    let trimmed = email.trim();
    let (_, domain) = trimmed.split_once('@')?;
    let lowered = domain.to_lowercase();
    ORGANIZATIONS
        .iter()
        .position(|organization| organization.domain == lowered)
}

fn name_of(index: Option<usize>) -> &'static str {
    let organization = index.and_then(|index| ORGANIZATIONS.get(index));
    organization.map_or("your organization", |organization| organization.name)
}

fn provider_of(index: Option<usize>) -> &'static str {
    let organization = index.and_then(|index| ORGANIZATIONS.get(index));
    organization.map_or("its sign in page", |organization| organization.provider)
}

fn action_label_of(index: Option<usize>) -> String {
    if index.is_none() {
        return "Continue".to_string();
    }
    let name = name_of(index);
    format!("Continue with {name}")
}

fn sso_problem_of(email: &str) -> Option<String> {
    let problem = email_problem_of(email);
    if problem.is_some() {
        return problem;
    }
    let is_unknown = organization_index_of(email).is_none();
    is_unknown.then(|| UNKNOWN.to_string())
}

#[component]
pub fn AuthKit09() -> Element {
    let mut step = use_signal(|| Step::Email);
    let mut email = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut last_found = use_signal(|| None::<usize>);
    let found = organization_index_of(&email.read());
    let is_found = found.is_some();
    let is_redirecting = step() == Step::Redirecting;

    use_after(
        move || step() == Step::Redirecting,
        REDIRECT_MS,
        move || step.set(Step::Done),
    );
    let change_email = move |text: String| {
        let next_found = organization_index_of(&text);
        if next_found.is_some() {
            last_found.set(next_found);
        }
        email.set(text);
        error.set(None);
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if *step.peek() == Step::Redirecting {
            return;
        }
        let problem = sso_problem_of(&email.peek());
        let is_ready = problem.is_none();
        error.set(problem);
        if is_ready {
            step.set(Step::Redirecting);
        }
    };
    let start_over = move |_: ()| {
        email.set(String::new());
        step.set(Step::Email);
    };

    let shown = last_found();
    let shown_name = name_of(shown);
    let shown_provider = provider_of(shown);
    let current = step();
    let shown_step = match current {
        Step::Done => rsx! {
            DoneStep {
                title: "Signed in through {shown_name}",
                action: "Try another address",
                on_action: start_over,
                "Your access follows your work account. When it closes, so does this one."
            }
        },
        _ => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        Building2Icon {}
                    }
                },
                title: "Single sign-on",
                "Your work email tells us which organization to ask."
            }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col",
                EmailField {
                    label: "Work email",
                    value: email(),
                    error: error(),
                    read_only: is_redirecting,
                    on_value_change: change_email,
                }
                Fold { open: is_found,
                    div { role: "status", class: "pt-3",
                        div { class: "bg-foreground/[0.03] flex items-center gap-3 rounded-lg p-3",
                            CompanyMark { seed: shown_name }
                            span { class: "flex min-w-0 flex-1 flex-col",
                                span { class: "truncate text-[13px] font-medium", "{shown_name}" }
                                span { class: "text-muted-foreground truncate text-xs",
                                    "Signs in with {shown_provider}"
                                }
                            }
                            SelectedMark { label: "Organization found" }
                        }
                    }
                }
                SubmitButton {
                    label: action_label_of(found),
                    working_label: "Opening {shown_provider}",
                    is_working: is_redirecting,
                    class: "mt-4",
                }
            }
            if is_redirecting {
                StepAction { is_quiet: true, on_action: move |_| step.set(Step::Email), "Cancel" }
            }
            PreviewNote { text: "Domains this preview knows: fernhollow.example and tarnandash.example" }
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
