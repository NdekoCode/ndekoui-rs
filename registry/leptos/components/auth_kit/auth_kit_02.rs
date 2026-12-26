use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BoxIcon, MailIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::timing::use_after;

const WORK_MS: u64 = 1000;

const KNOWN_EMAIL: &str = "zola.mbeki@halden.example";

const PREVIEW_PASSWORD: &str = "Harbour-lane-42";

const WRONG: &str = "That password is not right";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Password,
    Email,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Password => "password",
        Step::Email => "email",
        Step::Done => "done",
    }
}

fn name_of(email: &str) -> String {
    if email == KNOWN_EMAIL {
        return "Zola Mbeki".to_string();
    }
    "Halden account".to_string()
}

fn password_problem_of(password: &str) -> Option<String> {
    if password.is_empty() {
        return Some("Enter your password".to_string());
    }
    None
}

#[component]
pub fn AuthKit02() -> impl IntoView {
    let step = RwSignal::new(Step::Password);
    let has_moved = RwSignal::new(false);
    let email = RwSignal::new(KNOWN_EMAIL.to_string());
    let draft = RwSignal::new(String::new());
    let draft_error = RwSignal::new(None::<String>);
    let password = RwSignal::new(String::new());
    let password_error = RwSignal::new(None::<String>);
    let has_failed = RwSignal::new(false);
    let is_checking = RwSignal::new(false);

    let check = move || {
        is_checking.set(false);
        let is_right = password.with_untracked(|text| text == PREVIEW_PASSWORD);
        if is_right {
            step.set(Step::Done);
            return;
        }
        has_failed.set(true);
        password_error.set(Some(WRONG.to_string()));
    };
    use_after(move || is_checking.get(), WORK_MS, check);

    let open_password = move || {
        password.set(String::new());
        password_error.set(None);
        has_failed.set(false);
        has_moved.set(true);
        step.set(Step::Password);
    };
    let change_password = move |text: String| {
        password.set(text);
        password_error.set(None);
    };
    let submit_password = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_checking.get_untracked() {
            return;
        }
        let problem = password.with_untracked(|text| password_problem_of(text));
        let is_ready = problem.is_none();
        password_error.set(problem);
        is_checking.set(is_ready);
    };
    let change_draft = move |text: String| {
        draft.set(text);
        draft_error.set(None);
    };
    let submit_draft = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let problem = draft.with_untracked(|text| email_problem_of(text));
        let is_ready = problem.is_none();
        draft_error.set(problem);
        if !is_ready {
            return;
        }
        let next = draft.with_untracked(|text| text.trim().to_string());
        email.set(next);
        open_password();
    };
    let switch_email = move |_: ev::MouseEvent| {
        draft.set(String::new());
        draft_error.set(None);
        step.set(Step::Email);
    };
    let send_link = move |_: ev::MouseEvent| {
        toast::success("A sign in link would be on its way", ToastOptions::new());
    };
    let forgot = move |_: ev::MouseEvent| {
        toast::message("The reset screen would open here", ToastOptions::new());
    };

    let password_step = move || {
        let name = Signal::derive(move || email.with(|email| name_of(email)));
        let forgot_link = move || {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Link
                    class="h-auto px-0 text-xs"
                    on_click=forgot
                >
                    "Forgot password"
                </Button>
            }
        };
        view! {
            <AuthHead mark=|| view! { <AuthMark><BoxIcon /></AuthMark> } title="Welcome back">
                "One step left to open your workspace."
            </AuthHead>
            <AccountChip name=name email=email>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    disabled=is_checking
                    class="text-primary-ink px-2.5"
                    on_click=switch_email
                >
                    "Change"
                </Button>
            </AccountChip>
            <form novalidate=true on:submit=submit_password class="flex flex-col">
                <PasswordField
                    label="Password"
                    value=password
                    error=password_error
                    autocomplete="current-password"
                    read_only=is_checking
                    auto_focus=has_moved.get_untracked()
                    aside=forgot_link
                    on_value_change=change_password
                />
                <SubmitButton
                    label="Sign in"
                    working_label="Checking"
                    is_working=is_checking
                    class="mt-4"
                />
                <Fold open=has_failed>
                    <div class="pt-4">
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Lg
                            class="w-full"
                            on_click=send_link
                        >
                            <MailIcon />
                            "Email me a sign in link"
                        </Button>
                    </div>
                </Fold>
            </form>
            <PreviewNote text="The password this preview accepts is" secret=PREVIEW_PASSWORD />
        }
        .into_any()
    };

    let email_step = move || {
        view! {
            <AuthHead title="Use another email">
                "We look up the account, then ask for its password."
            </AuthHead>
            <form novalidate=true on:submit=submit_draft class="flex flex-col gap-4">
                <EmailField
                    label="Email"
                    value=draft
                    error=draft_error
                    auto_focus=true
                    on_value_change=change_draft
                />
                <SubmitButton label="Continue" working_label="Continue" is_working=false />
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Lg
                    on_click=move |_: ev::MouseEvent| open_password()
                >
                    <span class="min-w-0 truncate">"Back to " {move || email.get()}</span>
                </Button>
            </form>
        }
        .into_any()
    };

    let done_step = move || {
        view! {
            <DoneStep
                title="You are signed in"
                action="Sign out"
                on_action=move |_: ()| open_password()
            >
                <span class="[overflow-wrap:anywhere]">{move || email.get()}</span>
                " is active on this device."
            </DoneStep>
        }
        .into_any()
    };

    let shown_step = move || match step.get() {
        Step::Password => password_step(),
        Step::Email => email_step(),
        Step::Done => done_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
