use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::Building2Icon;

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::selected_mark::SelectedMark;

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
pub fn AuthKit09() -> impl IntoView {
    let step = RwSignal::new(Step::Email);
    let email = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let last_found = RwSignal::new(None::<usize>);
    let found = Memo::new(move |_| email.with(|email| organization_index_of(email)));
    let is_found = Signal::derive(move || found.get().is_some());
    let is_redirecting = Memo::new(move |_| step.get() == Step::Redirecting);

    use_after(
        move || step.get() == Step::Redirecting,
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
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if step.get_untracked() == Step::Redirecting {
            return;
        }
        let problem = email.with_untracked(|email| sso_problem_of(email));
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

    let shown_name = Signal::derive(move || name_of(last_found.get()).to_string());
    let shown_provider = Signal::derive(move || provider_of(last_found.get()));
    let done_title = Signal::derive(move || format!("Signed in through {}", shown_name.get()));
    let action_label = Signal::derive(move || action_label_of(found.get()));
    let working_label = Signal::derive(move || format!("Opening {}", shown_provider.get()));
    let done_step = move || {
        view! {
            <DoneStep title=done_title action="Try another address" on_action=start_over>
                "Your access follows your work account. When it closes, so does this one."
            </DoneStep>
        }
        .into_any()
    };
    let email_step = move || {
        view! {
            <AuthHead
                mark=|| view! { <AuthMark><Building2Icon /></AuthMark> }
                title="Single sign-on"
            >
                "Your work email tells us which organization to ask."
            </AuthHead>
            <form novalidate=true on:submit=submit class="flex flex-col">
                <EmailField
                    label="Work email"
                    value=email
                    error=error
                    read_only=is_redirecting
                    on_value_change=change_email
                />
                <Fold open=is_found>
                    <div role="status" class="pt-3">
                        <div class="bg-foreground/[0.03] flex items-center gap-3 rounded-lg p-3">
                            <CompanyMark seed=shown_name />
                            <span class="flex min-w-0 flex-1 flex-col">
                                <span class="truncate text-[13px] font-medium">
                                    {move || shown_name.get()}
                                </span>
                                <span class="text-muted-foreground truncate text-xs">
                                    "Signs in with "
                                    {move || shown_provider.get()}
                                </span>
                            </span>
                            <SelectedMark label="Organization found" />
                        </div>
                    </div>
                </Fold>
                <SubmitButton
                    label=action_label
                    working_label=working_label
                    is_working=is_redirecting
                    class="mt-4"
                />
            </form>
            <Show when=move || is_redirecting.get()>
                <StepAction is_quiet=true on_action=move |_: ()| step.set(Step::Email)>
                    "Cancel"
                </StepAction>
            </Show>
            <PreviewNote text="Domains this preview knows: fernhollow.example and tarnandash.example" />
        }
        .into_any()
    };
    let is_done = Memo::new(move |_| step.get() == Step::Done);
    let shown_step = move || match is_done.get() {
        true => done_step(),
        false => email_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
