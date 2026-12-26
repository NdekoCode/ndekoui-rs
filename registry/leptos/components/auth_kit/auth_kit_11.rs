use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{KeyIcon, MailIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::resend_action::ResendAction;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const WORK_MS: u64 = 1000;

const CHECKS: [&str; 3] = [
    "Look in the spam folder",
    "Try the address on your last invoice",
    "Ask your administrator if you use single sign-on",
];

fn key_of(is_sent: bool) -> &'static str {
    if is_sent {
        return "sent";
    }
    "form"
}

#[component]
pub fn AuthKit11() -> impl IntoView {
    let is_sent = RwSignal::new(false);
    let is_sending = RwSignal::new(false);
    let has_moved = RwSignal::new(false);
    let email = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let finish = move || {
        is_sending.set(false);
        is_sent.set(true);
    };
    use_after(move || is_sending.get(), WORK_MS, finish);

    let change_email = move |text: String| {
        email.set(text);
        error.set(None);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_sending.get_untracked() {
            return;
        }
        let problem = email.with_untracked(|email| email_problem_of(email));
        let is_ready = problem.is_none();
        error.set(problem);
        is_sending.set(is_ready);
    };
    let resend = move |_: ()| {
        toast::success("Another email would be on its way", ToastOptions::new());
    };
    let change_address = move |_: ()| {
        has_moved.set(true);
        is_sent.set(false);
    };
    let leave = move |_: ()| {
        toast::message("The sign in screen would open here", ToastOptions::new());
    };

    let sent_step = move || {
        let checks = CHECKS.into_iter().map(|check| view! { <li>{check}</li> });
        view! {
            <div role="status">
                <AuthHead
                    mark=|| {
                        view! {
                            <StatusOrb tone=StatusOrbTone::Info glyph=|| view! { <MailIcon /> } />
                        }
                    }
                    title="Check your inbox"
                >
                    "If an account uses "
                    <span class="text-foreground [overflow-wrap:anywhere]">{move || email.get()}</span>
                    ", a reset link is on its way. We say the same thing for every address, so nobody can test who has an account."
                </AuthHead>
            </div>
            <div class="bg-foreground/[0.03] rounded-lg p-4 text-[13px]">
                <h3 class="font-medium">"Nothing after a few minutes"</h3>
                <ul class="text-muted-foreground mt-2 flex list-disc flex-col gap-1 ps-4">
                    {checks.collect_view()}
                </ul>
            </div>
            <div class="flex flex-col gap-2">
                <ResendAction label="Send it again" on_resend=resend />
                <StepAction is_quiet=true on_action=change_address>
                    "Use another email"
                </StepAction>
            </div>
        }
        .into_any()
    };
    let form_step = move || {
        view! {
            <AuthHead
                mark=|| view! { <AuthMark><KeyIcon /></AuthMark> }
                title="Forgot your password"
            >
                "Tell us your email and we send a link to choose a new one."
            </AuthHead>
            <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                <EmailField
                    label="Email"
                    value=email
                    error=error
                    read_only=is_sending
                    auto_focus=has_moved.get_untracked()
                    on_value_change=change_email
                />
                <SubmitButton
                    label="Send reset link"
                    working_label="Sending link"
                    is_working=is_sending
                />
                <StepAction is_quiet=true on_action=leave>
                    "Back to sign in"
                </StepAction>
            </form>
        }
        .into_any()
    };
    let shown_step = move || match is_sent.get() {
        true => sent_step(),
        false => form_step(),
    };
    let step_key = Signal::derive(move || key_of(is_sent.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
