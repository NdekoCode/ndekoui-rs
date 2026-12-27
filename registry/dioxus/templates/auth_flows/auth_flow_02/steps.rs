use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftIcon, FingerprintIcon, KeyIcon, MailIcon, SmartphoneIcon};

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

#[component]
fn SwitchLine(line: &'static str, action: &'static str, on_action: EventHandler<()>) -> Element {
    rsx! {
        p { class: "text-muted-foreground flex flex-wrap items-center justify-center gap-x-1.5 text-[13px]",
            "{line}"
            Button {
                r#type: "button",
                variant: ButtonVariant::Link,
                class: "h-auto px-0",
                onclick: move |_| on_action.call(()),
                "{action}"
            }
        }
    }
}

#[component]
fn BackToSignIn(session: Session) -> Element {
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Lg,
            class: "w-full",
            onclick: move |_| session.go_to(Step::SignIn),
            ArrowLeftIcon {}
            "Back to sign in"
        }
    }
}

#[component]
fn ResendButton(session: Session) -> Element {
    let seconds = session.seconds.cloned();
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Lg,
            class: "w-full tabular-nums",
            disabled: seconds > 0,
            focusable_when_disabled: true,
            onclick: move |_| session.resend(),
            {resend_label_of(seconds)}
        }
    }
}

#[component]
pub fn SignInStep(session: Session) -> Element {
    let is_working = session.is_working.cloned();
    let takes_focus = *session.has_moved.peek();
    let notice = session.notice.cloned();
    rsx! {
        StepTitle { title: "Sign in", takes_focus, class: HEAD, "Use the email and password you chose." }
        if let Some(notice) = notice {
            p { role: "status", class: "bg-success/10 text-success-foreground rounded-lg px-3 py-2 text-[13px]", "{notice}" }
        }
        form {
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                session.submit();
            },
            class: FORM,
            TextField {
                label: "Email",
                kind: "email",
                autocomplete: "username",
                placeholder: "name@company.com",
                value: session.email,
                error: session.email_error,
                read_only: is_working,
            }
            PasswordField {
                value: session.password,
                error: session.password_error,
                read_only: is_working,
                aside: rsx! {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Link,
                        class: "h-auto px-0 text-xs",
                        onclick: move |_| session.go_to(Step::Forgot),
                        "Forgot password?"
                    }
                },
            }
            SubmitButton {
                label: "Sign in",
                working_label: "Signing in",
                is_working,
            }
        }
        PreviewNote { text: "This preview accepts any email with the password", secret: PREVIEW_PASSWORD }
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Lg,
            class: "w-full",
            onclick: move |_| session.go_to(Step::Start),
            ArrowLeftIcon {}
            "Other ways to sign in"
        }
    }
}

#[component]
pub fn SignUpStep(session: Session) -> Element {
    let is_working = session.is_working.cloned();
    rsx! {
        StepTitle { title: "Create your account", takes_focus: true, class: HEAD,
            "Three fields, then a code to check your email."
        }
        form {
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                session.submit();
            },
            class: FORM,
            TextField {
                label: "Your name",
                autocomplete: "name",
                placeholder: "Oriane Veldt",
                value: session.name,
                error: session.name_error,
                read_only: is_working,
            }
            TextField {
                label: "Email",
                kind: "email",
                autocomplete: "email",
                placeholder: "name@company.com",
                value: session.email,
                error: session.email_error,
                read_only: is_working,
            }
            PasswordField {
                autocomplete: "new-password",
                value: session.password,
                error: session.password_error,
                read_only: is_working,
            }
            RuleList { password: session.password }
            SubmitButton {
                label: "Create account",
                working_label: "Creating account",
                is_working,
            }
        }
        SwitchLine {
            line: "Already have an account?",
            action: "Sign in",
            on_action: move |_| session.go_to(Step::Start),
        }
    }
}

#[component]
fn CodeForm(session: Session, working_label: &'static str) -> Element {
    let is_working = session.is_working.cloned();
    rsx! {
        form {
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                session.submit();
            },
            class: FORM,
            CodeField {
                value: session.code,
                error: session.code_error,
                read_only: is_working,
                on_complete: move |_| session.submit(),
            }
            PreviewNote { text: "The code in this preview is", secret: PREVIEW_CODE }
            SubmitButton { label: "Confirm", working_label, is_working }
        }
    }
}

#[component]
pub fn VerifyStep(session: Session) -> Element {
    rsx! {
        span { "aria-hidden": "true", class: "text-primary-ink mx-auto",
            MailIcon { class: "size-7" }
        }
        StepTitle { title: "Confirm your email", class: HEAD,
            "We sent six digits to "
            span { class: "text-foreground font-medium break-all", "{session.email.read().trim()}" }
        }
        CodeForm { session, working_label: "Confirming" }
        div { class: "flex flex-col gap-1",
            ResendButton { session }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| session.go_to(Step::SignUp),
                ArrowLeftIcon {}
                "Change the email"
            }
        }
    }
}

#[component]
pub fn TwoFactorStep(session: Session) -> Element {
    rsx! {
        span { "aria-hidden": "true", class: "text-primary-ink mx-auto",
            SmartphoneIcon { class: "size-7" }
        }
        StepTitle { title: "One more check", class: HEAD,
            "Open your authenticator app and type the code it shows for Pebblewick."
        }
        CodeForm { session, working_label: "Checking" }
        BackToSignIn { session }
    }
}

#[component]
pub fn ForgotStep(session: Session) -> Element {
    let is_working = session.is_working.cloned();
    rsx! {
        StepTitle { title: "Reset your password", takes_focus: true, class: HEAD,
            "We email you a link that works once."
        }
        form {
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                session.submit();
            },
            class: FORM,
            TextField {
                label: "Email",
                kind: "email",
                autocomplete: "username",
                placeholder: "name@company.com",
                value: session.email,
                error: session.email_error,
                read_only: is_working,
            }
            SubmitButton {
                label: "Send the link",
                working_label: "Sending the link",
                is_working,
            }
        }
        BackToSignIn { session }
    }
}

#[component]
pub fn ResetSentStep(session: Session) -> Element {
    rsx! {
        span { class: "mx-auto",
            StatusOrb { tone: StatusOrbTone::Info }
        }
        StepTitle { title: "Check your email", takes_focus: true, class: HEAD,
            "If "
            span { class: "text-foreground font-medium break-all", "{session.email.read().trim()}" }
            " has an account, the link is on its way."
        }
        PreviewNote { text: "This preview sends nothing. Use the first button to follow the link." }
        div { class: "flex flex-col gap-2",
            Button {
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| session.go_to(Step::NewPassword),
                "Open the link"
            }
            ResendButton { session }
            BackToSignIn { session }
        }
    }
}

#[component]
pub fn NewPasswordStep(session: Session) -> Element {
    let is_working = session.is_working.cloned();
    rsx! {
        StepTitle { title: "Choose a new password", takes_focus: true, class: HEAD,
            "Your other devices are signed out once it is saved."
        }
        form {
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                session.submit();
            },
            class: FORM,
            PasswordField {
                label: "New password",
                autocomplete: "new-password",
                value: session.password,
                error: session.password_error,
                read_only: is_working,
            }
            RuleList { password: session.password }
            SubmitButton {
                label: "Save password",
                working_label: "Saving password",
                is_working,
            }
        }
        BackToSignIn { session }
    }
}

#[component]
fn PromptError(session: Session) -> Element {
    let problem = session.prompt_error.cloned();
    rsx! {
        if let Some(problem) = problem {
            p { role: "alert", class: "bg-destructive/10 text-destructive-ink rounded-lg px-3 py-2 text-[13px]", "{problem}" }
        }
    }
}

#[component]
pub fn StartStep(session: Session) -> Element {
    let takes_focus = *session.has_moved.peek();
    rsx! {
        span { "aria-hidden": "true", class: "mx-auto",
            AuthMark { FingerprintIcon {} }
        }
        StepTitle { title: "Welcome back", takes_focus, class: HEAD,
            "Your fingerprint, face or screen lock is enough."
        }
        PromptError { session }
        Button {
            size: ButtonSize::Lg,
            class: "w-full",
            onclick: move |_| session.open_prompt(),
            KeyIcon {}
            "Sign in with a passkey"
        }
        AuthDivider { label: "other ways" }
        div { class: "grid grid-cols-2 gap-2",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                onclick: move |_| session.go_to(Step::Home),
                BrandLogo { brand: BrandSlug::Google }
                "Google"
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                onclick: move |_| session.go_to(Step::SignIn),
                "Password"
            }
        }
        SwitchLine {
            line: "New here?",
            action: "Create an account",
            on_action: move |_| session.go_to(Step::SignUp),
        }
    }
}

#[component]
pub fn AddPasskeyStep(session: Session) -> Element {
    rsx! {
        span { "aria-hidden": "true", class: "mx-auto",
            AuthMark { KeyIcon {} }
        }
        StepTitle { title: "Skip the password next time", takes_focus: true, class: HEAD,
            "Save a passkey on this device and unlock Pebblewick the way you unlock your screen."
        }
        PromptError { session }
        div { class: "flex flex-col gap-2",
            Button {
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| session.open_prompt(),
                "Save a passkey"
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| session.go_to(Step::Home),
                "Not now"
            }
        }
    }
}
