use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::MailIcon;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::resend_action::ResendAction;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};

const PREVIEW_CODE: &str = "482913";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Code,
    Email,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Code => "code",
        Step::Email => "email",
        Step::Done => "done",
    }
}

#[component]
pub fn AuthKit04() -> impl IntoView {
    let step = RwSignal::new(Step::Code);
    let has_moved = RwSignal::new(false);
    let email = RwSignal::new("ravi.osei@halden.example".to_string());
    let draft = RwSignal::new(String::new());
    let draft_error = RwSignal::new(None::<String>);
    let check = use_code_check(PREVIEW_CODE, move || step.set(Step::Done));

    let open_code = move |_: ()| {
        check.reset();
        has_moved.set(true);
        step.set(Step::Code);
    };
    let submit_code = move |event: ev::SubmitEvent| {
        event.prevent_default();
        check.submit();
    };
    let resend = move |_: ()| {
        check.reset();
        toast::success("A new code would be on its way", ToastOptions::new());
    };
    let open_email = move |_: ()| {
        draft.set(email.get_untracked());
        draft_error.set(None);
        step.set(Step::Email);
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
        check.reset();
        has_moved.set(true);
        step.set(Step::Code);
    };

    let code_step = move || {
        view! {
            <AuthHead
                mark=|| view! { <AuthMark><MailIcon /></AuthMark> }
                title="Check your email"
            >
                "We sent a six digit code to "
                <span class="text-foreground [overflow-wrap:anywhere]">{move || email.get()}</span>
            </AuthHead>
            <form novalidate=true on:submit=submit_code class="flex flex-col gap-4">
                <CodeCheckField check=check label="Code" auto_focus=has_moved.get_untracked() />
                <SubmitButton
                    label="Confirm code"
                    working_label="Checking"
                    is_working=Signal::derive(move || check.is_checking())
                />
            </form>
            <div class="flex flex-col gap-2">
                <ResendAction label="Send a new code" on_resend=resend />
                <StepAction is_quiet=true on_action=open_email>
                    "Use another email"
                </StepAction>
            </div>
            <PreviewNote
                text="This preview sends no email. The code it accepts is"
                secret=PREVIEW_CODE
            />
        }
        .into_any()
    };
    let email_step = move || {
        view! {
            <AuthHead title="Where should the code go">
                "The code we already sent stops working."
            </AuthHead>
            <form novalidate=true on:submit=submit_draft class="flex flex-col gap-4">
                <EmailField
                    label="Email"
                    value=draft
                    error=draft_error
                    auto_focus=true
                    on_value_change=change_draft
                />
                <SubmitButton label="Send code" working_label="Sending code" is_working=false />
                <StepAction is_quiet=true on_action=open_code>
                    "Back to the code"
                </StepAction>
            </form>
        }
        .into_any()
    };
    let done_step = move || {
        view! {
            <DoneStep title="Email confirmed" action="Start again" on_action=open_code>
                <span class="[overflow-wrap:anywhere]">{move || email.get()}</span>
                " now belongs to your account."
            </DoneStep>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::Code => code_step(),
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
