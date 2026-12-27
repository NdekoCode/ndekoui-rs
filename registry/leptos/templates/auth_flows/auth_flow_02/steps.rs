use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftIcon, FingerprintIcon, KeyIcon, MailIcon, SmartphoneIcon};

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::auth_card::{AuthDivider, AuthMark, SubmitButton, clock_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::code_field::CodeField;
use super::data::{PREVIEW_CODE, PREVIEW_PASSWORD, Step};
use super::parts::{PreviewNote, StepTitle, TextField};
use super::password_field::{PasswordField, RuleList};
use super::session::Session;

const FORM: &str = "flex flex-col gap-4";

const HEAD: &str = "items-center text-center";

fn resend_label_of(seconds: u32) -> String {
    if seconds == 0 {
        return "Send it again".to_string();
    }
    let clock = clock_of(seconds);
    format!("Send it again in {clock}")
}

fn submit_of(session: Session) -> impl Fn(ev::SubmitEvent) + Copy + Send + Sync + 'static {
    move |event: ev::SubmitEvent| {
        event.prevent_default();
        session.submit();
    }
}

fn email_view(session: Session) -> impl IntoView {
    let email = move || session.email.with(|email| email.trim().to_string());
    view! { <span class="text-foreground font-medium break-all">{email}</span> }
}

#[component]
fn SwitchLine(
    line: &'static str,
    action: &'static str,
    #[prop(into)] on_action: Callback<()>,
) -> impl IntoView {
    view! {
        <p class="text-muted-foreground flex flex-wrap items-center justify-center gap-x-1.5 text-[13px]">
            {line}
            <Button
                r#type="button"
                variant=ButtonVariant::Link
                class="h-auto px-0"
                on_click=move |_: ev::MouseEvent| on_action.run(())
            >
                {action}
            </Button>
        </p>
    }
}

#[component]
fn BackToSignIn(session: Session) -> impl IntoView {
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::Lg
            class="w-full"
            on_click=move |_: ev::MouseEvent| session.go_to(Step::SignIn)
        >
            <ArrowLeftIcon />
            "Back to sign in"
        </Button>
    }
}

#[component]
fn ResendButton(session: Session) -> impl IntoView {
    let is_waiting = Signal::derive(move || session.seconds.get() > 0);
    view! {
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Lg
            class="w-full tabular-nums"
            disabled=is_waiting
            focusable_when_disabled=true
            on_click=move |_: ev::MouseEvent| session.resend()
        >
            {move || resend_label_of(session.seconds.get())}
        </Button>
    }
}

#[component]
pub fn SignInStep(session: Session) -> impl IntoView {
    let is_working = session.is_working;
    let takes_focus = session.has_moved.get_untracked();
    let notice = move || {
        let notice = session.notice.get()?;
        let shown = view! {
            <p
                role="status"
                class="bg-success/10 text-success-foreground rounded-lg px-3 py-2 text-[13px]"
            >
                {notice}
            </p>
        };
        Some(shown)
    };
    view! {
        <StepTitle title="Sign in" takes_focus=takes_focus class=HEAD>
            "Use the email and password you chose."
        </StepTitle>
        {notice}
        <form novalidate=true on:submit=submit_of(session) class=FORM>
            <TextField
                label="Email"
                kind="email"
                autocomplete="username"
                placeholder="name@company.com"
                value=session.email
                error=session.email_error
                read_only=is_working
            />
            <PasswordField
                value=session.password
                error=session.password_error
                read_only=is_working
                aside=move || {
                    view! {
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Link
                            class="h-auto px-0 text-xs"
                            on_click=move |_: ev::MouseEvent| session.go_to(Step::Forgot)
                        >
                            "Forgot password?"
                        </Button>
                    }
                }
            />
            <SubmitButton label="Sign in" working_label="Signing in" is_working=is_working />
        </form>
        <PreviewNote
            text="This preview accepts any email with the password"
            secret=PREVIEW_PASSWORD
        />
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Lg
            class="w-full"
            on_click=move |_: ev::MouseEvent| session.go_to(Step::Start)
        >
            <ArrowLeftIcon />
            "Other ways to sign in"
        </Button>
    }
}

#[component]
pub fn SignUpStep(session: Session) -> impl IntoView {
    let is_working = session.is_working;
    view! {
        <StepTitle title="Create your account" takes_focus=true class=HEAD>
            "Three fields, then a code to check your email."
        </StepTitle>
        <form novalidate=true on:submit=submit_of(session) class=FORM>
            <TextField
                label="Your name"
                autocomplete="name"
                placeholder="Oriane Veldt"
                value=session.name
                error=session.name_error
                read_only=is_working
            />
            <TextField
                label="Email"
                kind="email"
                autocomplete="email"
                placeholder="name@company.com"
                value=session.email
                error=session.email_error
                read_only=is_working
            />
            <PasswordField
                autocomplete="new-password"
                value=session.password
                error=session.password_error
                read_only=is_working
            />
            <RuleList password=session.password />
            <SubmitButton
                label="Create account"
                working_label="Creating account"
                is_working=is_working
            />
        </form>
        <SwitchLine
            line="Already have an account?"
            action="Sign in"
            on_action=move |_: ()| session.go_to(Step::Start)
        />
    }
}

#[component]
fn CodeForm(session: Session, working_label: &'static str) -> impl IntoView {
    let is_working = session.is_working;
    view! {
        <form novalidate=true on:submit=submit_of(session) class=FORM>
            <CodeField
                value=session.code
                error=session.code_error
                read_only=is_working
                on_complete=move |_: ()| session.submit()
            />
            <PreviewNote text="The code in this preview is" secret=PREVIEW_CODE />
            <SubmitButton label="Confirm" working_label=working_label is_working=is_working />
        </form>
    }
}

#[component]
pub fn VerifyStep(session: Session) -> impl IntoView {
    view! {
        <span aria-hidden="true" class="text-primary-ink mx-auto">
            <MailIcon class="size-7" />
        </span>
        <StepTitle title="Confirm your email" class=HEAD>
            "We sent six digits to "
            {email_view(session)}
        </StepTitle>
        <CodeForm session=session working_label="Confirming" />
        <div class="flex flex-col gap-1">
            <ResendButton session=session />
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| session.go_to(Step::SignUp)
            >
                <ArrowLeftIcon />
                "Change the email"
            </Button>
        </div>
    }
}

#[component]
pub fn TwoFactorStep(session: Session) -> impl IntoView {
    view! {
        <span aria-hidden="true" class="text-primary-ink mx-auto">
            <SmartphoneIcon class="size-7" />
        </span>
        <StepTitle title="One more check" class=HEAD>
            "Open your authenticator app and type the code it shows for Pebblewick."
        </StepTitle>
        <CodeForm session=session working_label="Checking" />
        <BackToSignIn session=session />
    }
}

#[component]
pub fn ForgotStep(session: Session) -> impl IntoView {
    let is_working = session.is_working;
    view! {
        <StepTitle title="Reset your password" takes_focus=true class=HEAD>
            "We email you a link that works once."
        </StepTitle>
        <form novalidate=true on:submit=submit_of(session) class=FORM>
            <TextField
                label="Email"
                kind="email"
                autocomplete="username"
                placeholder="name@company.com"
                value=session.email
                error=session.email_error
                read_only=is_working
            />
            <SubmitButton
                label="Send the link"
                working_label="Sending the link"
                is_working=is_working
            />
        </form>
        <BackToSignIn session=session />
    }
}

#[component]
pub fn ResetSentStep(session: Session) -> impl IntoView {
    view! {
        <span class="mx-auto">
            <StatusOrb tone=StatusOrbTone::Info />
        </span>
        <StepTitle title="Check your email" takes_focus=true class=HEAD>
            "If "
            {email_view(session)}
            " has an account, the link is on its way."
        </StepTitle>
        <PreviewNote text="This preview sends nothing. Use the first button to follow the link." />
        <div class="flex flex-col gap-2">
            <Button
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| session.go_to(Step::NewPassword)
            >
                "Open the link"
            </Button>
            <ResendButton session=session />
            <BackToSignIn session=session />
        </div>
    }
}

#[component]
pub fn NewPasswordStep(session: Session) -> impl IntoView {
    let is_working = session.is_working;
    view! {
        <StepTitle title="Choose a new password" takes_focus=true class=HEAD>
            "Your other devices are signed out once it is saved."
        </StepTitle>
        <form novalidate=true on:submit=submit_of(session) class=FORM>
            <PasswordField
                label="New password"
                autocomplete="new-password"
                value=session.password
                error=session.password_error
                read_only=is_working
            />
            <RuleList password=session.password />
            <SubmitButton
                label="Save password"
                working_label="Saving password"
                is_working=is_working
            />
        </form>
        <BackToSignIn session=session />
    }
}

#[component]
fn PromptError(session: Session) -> impl IntoView {
    move || {
        let problem = session.prompt_error.get()?;
        let shown = view! {
            <p
                role="alert"
                class="bg-destructive/10 text-destructive-ink rounded-lg px-3 py-2 text-[13px]"
            >
                {problem}
            </p>
        };
        Some(shown)
    }
}

#[component]
pub fn StartStep(session: Session) -> impl IntoView {
    let takes_focus = session.has_moved.get_untracked();
    view! {
        <span aria-hidden="true" class="mx-auto">
            <AuthMark>
                <FingerprintIcon />
            </AuthMark>
        </span>
        <StepTitle title="Welcome back" takes_focus=takes_focus class=HEAD>
            "Your fingerprint, face or screen lock is enough."
        </StepTitle>
        <PromptError session=session />
        <Button
            size=ButtonSize::Lg
            class="w-full"
            on_click=move |_: ev::MouseEvent| session.open_prompt()
        >
            <KeyIcon />
            "Sign in with a passkey"
        </Button>
        <AuthDivider label="other ways" />
        <div class="grid grid-cols-2 gap-2">
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                on_click=move |_: ev::MouseEvent| session.go_to(Step::Home)
            >
                <BrandLogo brand=BrandSlug::Google />
                "Google"
            </Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                on_click=move |_: ev::MouseEvent| session.go_to(Step::SignIn)
            >
                "Password"
            </Button>
        </div>
        <SwitchLine
            line="New here?"
            action="Create an account"
            on_action=move |_: ()| session.go_to(Step::SignUp)
        />
    }
}

#[component]
pub fn AddPasskeyStep(session: Session) -> impl IntoView {
    view! {
        <span aria-hidden="true" class="mx-auto">
            <AuthMark>
                <KeyIcon />
            </AuthMark>
        </span>
        <StepTitle title="Skip the password next time" takes_focus=true class=HEAD>
            "Save a passkey on this device and unlock Pebblewick the way you unlock your screen."
        </StepTitle>
        <PromptError session=session />
        <div class="flex flex-col gap-2">
            <Button
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| session.open_prompt()
            >
                "Save a passkey"
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| session.go_to(Step::Home)
            >
                "Not now"
            </Button>
        </div>
    }
}
