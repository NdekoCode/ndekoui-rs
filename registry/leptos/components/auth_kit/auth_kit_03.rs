use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::UserRoundPlusIcon;

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::password_rules::{
    RuleList, StrengthMeter, are_met, level_of, rules_of,
};
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};

const WORK_MS: u64 = 1100;

fn password_problem_of(password: &str, email: &str) -> Option<String> {
    if password.is_empty() {
        return Some("Choose a password".to_string());
    }
    let rules = rules_of(password, email);
    let is_accepted = are_met(&rules);
    if !is_accepted {
        return Some("Meet every rule below first".to_string());
    }
    None
}

fn key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "form"
}

#[component]
pub fn AuthKit03() -> impl IntoView {
    let is_done = RwSignal::new(false);
    let is_creating = RwSignal::new(false);
    let email = RwSignal::new(String::new());
    let email_error = RwSignal::new(None::<String>);
    let password = RwSignal::new(String::new());
    let password_error = RwSignal::new(None::<String>);

    let finish = move || {
        is_creating.set(false);
        is_done.set(true);
    };
    use_after(move || is_creating.get(), WORK_MS, finish);

    let change_email = move |text: String| {
        email.set(text);
        email_error.set(None);
    };
    let change_password = move |text: String| {
        password.set(text);
        password_error.set(None);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_creating.get_untracked() {
            return;
        }
        let typed_email = email.get_untracked();
        let typed_password = password.get_untracked();
        let email_problem = email_problem_of(&typed_email);
        let password_problem = password_problem_of(&typed_password, &typed_email);
        let has_email = email_problem.is_none();
        let has_password = password_problem.is_none();
        email_error.set(email_problem);
        password_error.set(password_problem);
        is_creating.set(has_email && has_password);
    };
    let start_over = move |_: ()| {
        email.set(String::new());
        password.set(String::new());
        is_done.set(false);
    };

    let rules = Signal::derive(move || rules_of(&password.read(), &email.read()));
    let level = Signal::derive(move || {
        let current_rules = rules.get();
        level_of(&password.read(), &current_rules)
    });
    let done_step = move || {
        view! {
            <DoneStep
                title="Your account is ready"
                action="Create another account"
                on_action=start_over
            >
                "We sent a confirmation to "
                <span class="text-foreground [overflow-wrap:anywhere]">{move || email.get()}</span>
                ". You can start before opening it."
            </DoneStep>
        }
        .into_any()
    };
    let form_step = move || {
        view! {
            <AuthHead
                mark=|| view! { <AuthMark><UserRoundPlusIcon /></AuthMark> }
                title="Create your Halden account"
            >
                "The rules check themselves off as you type."
            </AuthHead>
            <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                <EmailField
                    label="Email"
                    value=email
                    error=email_error
                    read_only=is_creating
                    on_value_change=change_email
                />
                <PasswordField
                    label="Password"
                    value=password
                    error=password_error
                    autocomplete="new-password"
                    read_only=is_creating
                    on_value_change=change_password
                >
                    <StrengthMeter level=level />
                </PasswordField>
                <RuleList rules=rules />
                <SubmitButton
                    label="Create account"
                    working_label="Creating account"
                    is_working=is_creating
                />
            </form>
        }
        .into_any()
    };
    let shown_step = move || match is_done.get() {
        true => done_step(),
        false => form_step(),
    };
    let step_key = Signal::derive(move || key_of(is_done.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
