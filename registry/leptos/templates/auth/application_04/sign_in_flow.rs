use leptos::ev;
use leptos::html::{Form, Input as InputElement};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{MailIcon, ShieldCheckIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::auth_kit::{
    CardHead, ErrorPresence, MarkTile, StepSwap, SubmitButton, SwapLabel, clock_of, use_countdown,
};
use super::data::{
    CHECK_DELAY_MS, CODE_LENGTH, CODE_LIFETIME_MINUTES, EMAIL_PLACEHOLDER, PREVIEW_CODE,
    PREVIEW_CODE_LABEL, PRODUCT_NAME, RESEND_SECONDS, RESENT_NOTICE_MS, SEND_DELAY_MS,
};
use super::email_check::email_problem_of;

const SEPARATOR_AFTER: usize = 2;

const MISMATCH: &str = "That code does not match. Check the latest email or send a new one";

const ROW: &str = "flex flex-col-reverse gap-3 sm:flex-row sm:items-center sm:justify-between";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Email,
    Code,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Email => "email",
        Step::Code => "code",
        Step::Done => "done",
    }
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Digit {position} of {CODE_LENGTH}")
}

fn resend_label_of(seconds: u32, is_resent: bool) -> String {
    if is_resent {
        return "New code sent".to_string();
    }
    if seconds > 0 {
        let clock = clock_of(seconds);
        return format!("Send a new code in {clock}");
    }
    "Send a new code".to_string()
}

fn focus_input(input_ref: NodeRef<InputElement>) {
    let Some(input) = input_ref.get_untracked() else {
        return;
    };
    let _ = input.focus();
}

/// Puts the focus in the first slot of the code.
fn focus_first_slot(form: &HtmlElement) {
    let Ok(Some(slot)) = form.query_selector("input") else {
        return;
    };
    let Ok(slot) = slot.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = slot.focus();
}

fn slots_view() -> impl IntoView {
    let slots = (0..CODE_LENGTH).map(|index| {
        let is_separated = index == SEPARATOR_AFTER;
        view! {
            <OtpFieldInput aria_label=slot_label_of(index) class="sm:size-11" />
            {is_separated.then(|| view! { <OtpFieldSeparator /> })}
        }
    });
    slots.collect_view()
}

/// Sign in without a password: an email, then the 6-digit code sent to it,
/// with a countdown before a new code can be sent. Links lead to the other
/// flows.
#[component]
pub fn SignInFlow(
    starts_focused: bool,
    on_create_account: Callback<()>,
    on_forgot_password: Callback<()>,
) -> impl IntoView {
    let step = RwSignal::new(Step::Email);
    let has_moved = RwSignal::new(starts_focused);
    let email = RwSignal::new(String::new());
    let email_error = RwSignal::new(None::<String>);
    let is_sending = RwSignal::new(false);
    let code = RwSignal::new(String::new());
    let code_error = RwSignal::new(None::<String>);
    let checking_code = RwSignal::new(None::<String>);
    let is_resent = RwSignal::new(false);
    let countdown = use_countdown();
    let email_ref = NodeRef::<InputElement>::new();
    let code_form_ref = NodeRef::<Form>::new();
    let step_key = Signal::derive(move || key_of(step.get()));
    let trimmed_email = move || email.with(|text| text.trim().to_string());
    let email_value = Signal::derive(move || email.get());
    let code_value = Signal::derive(move || code.get());
    let has_email_error = Signal::derive(move || email_error.with(Option::is_some));
    let has_code_error = Signal::derive(move || code_error.with(Option::is_some));
    let is_checking = Signal::derive(move || checking_code.with(Option::is_some));
    let is_resend_waiting = Signal::derive(move || countdown.get() > 0);
    let resend_label = Signal::derive(move || {
        let seconds = countdown.get();
        let was_resent = is_resent.get();
        resend_label_of(seconds, was_resent)
    });

    // The code is sent a moment after Send code.
    Effect::new(move |_| {
        if !is_sending.get() {
            return;
        }
        let send = move || {
            is_sending.set(false);
            code.set(String::new());
            code_error.set(None);
            step.set(Step::Code);
            has_moved.set(true);
            countdown.set(RESEND_SECONDS);
        };
        let timer = start_timeout(send, SEND_DELAY_MS);
        on_cleanup(move || timer.clear());
    });

    // The code is checked a moment after it is complete.
    Effect::new(move |_| {
        let Some(checking) = checking_code.get() else {
            return;
        };
        let check = move || {
            let is_right = checking == PREVIEW_CODE;
            checking_code.set(None);
            if is_right {
                step.set(Step::Done);
                return;
            }
            code_error.set(Some(MISMATCH.to_string()));
        };
        let timer = start_timeout(check, CHECK_DELAY_MS);
        on_cleanup(move || timer.clear());
    });

    // New code sent reads for a moment, then the countdown shows.
    Effect::new(move |_| {
        if !is_resent.get() {
            return;
        }
        let settle = move || is_resent.set(false);
        let timer = start_timeout(settle, RESENT_NOTICE_MS);
        on_cleanup(move || timer.clear());
    });

    let change_email = Callback::new(move |value: String| {
        email.set(value);
        email_error.set(None);
    });
    let submit_email = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_sending.get_untracked() {
            return;
        }
        let problem = email.with_untracked(|text| email_problem_of(text, "Enter your work email"));
        let has_problem = problem.is_some();
        email_error.set(problem);
        if has_problem {
            focus_input(email_ref);
            return;
        }
        is_sending.set(true);
    };
    let change_code = Callback::new(move |value: String| {
        code.set(value);
        code_error.set(None);
    });
    let complete_code = Callback::new(move |value: String| checking_code.set(Some(value)));
    let submit_code = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_checking.get_untracked() {
            return;
        }
        let is_complete = code.with_untracked(|text| text.len() == CODE_LENGTH);
        if !is_complete {
            let problem = format!("Enter the {CODE_LENGTH} digits from the email");
            code_error.set(Some(problem));
            return;
        }
        let typed = code.get_untracked();
        checking_code.set(Some(typed));
    };
    let resend_code = Callback::new(move |_: ev::MouseEvent| {
        code.set(String::new());
        code_error.set(None);
        is_resent.set(true);
        countdown.set(RESEND_SECONDS);
    });
    let switch_email = Callback::new(move |_: ev::MouseEvent| {
        step.set(Step::Email);
        has_moved.set(true);
    });
    let sign_out = Callback::new(move |_: ev::MouseEvent| {
        code.set(String::new());
        step.set(Step::Email);
        has_moved.set(true);
    });
    let create_account = Callback::new(move |_: ev::MouseEvent| on_create_account.run(()));
    let forgot_password = Callback::new(move |_: ev::MouseEvent| on_forgot_password.run(()));

    let email_step = move || {
        // A person who comes back to this step lands in the field.
        Effect::new(move |_| {
            let Some(input) = email_ref.get() else {
                return;
            };
            if !has_moved.get_untracked() {
                return;
            }
            let _ = input.focus();
        });
        let lifetime_line = format!("Codes expire after {CODE_LIFETIME_MINUTES} minutes");
        let title = format!("Sign in to {PRODUCT_NAME}");
        let new_line = format!("New to {PRODUCT_NAME}? ");
        view! {
            <CardHead
                mark=|| view! { <MarkTile><MailIcon class="size-5" /></MarkTile> }
                title=title
            >
                "We email you a 6-digit code to sign in on this device."
            </CardHead>
            <form novalidate=true on:submit=submit_email class="flex flex-col gap-5">
                <Field invalid=has_email_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Work email"</FieldLabel>
                    <Input
                        node_ref=email_ref
                        attr:r#type="email"
                        attr:inputmode="email"
                        attr:autocomplete="email"
                        attr:placeholder=EMAIL_PLACEHOLDER
                        attr:readonly=move || is_sending.get()
                        value=email_value
                        on_value_change=change_email
                    />
                    <ErrorPresence error=email_error />
                </Field>
                <div class=ROW>
                    <p class="text-muted-foreground text-xs">{lifetime_line}</p>
                    <SubmitButton label="Send code" working_label="Sending code" is_working=is_sending />
                </div>
            </form>
            <div class="text-muted-foreground flex flex-wrap items-center justify-between gap-x-4 gap-y-1 text-xs">
                <p>
                    {new_line}
                    <Button
                        variant=ButtonVariant::Link
                        on_click=create_account
                        class="h-auto px-0 text-xs"
                    >
                        "Create an account"
                    </Button>
                </p>
                <Button
                    variant=ButtonVariant::Link
                    on_click=forgot_password
                    class="h-auto px-0 text-xs"
                >
                    "Forgot your password"
                </Button>
            </div>
        }
        .into_any()
    };

    let code_step = move || {
        // The first slot takes the focus when the step opens.
        Effect::new(move |_| {
            let Some(form) = code_form_ref.get() else {
                return;
            };
            focus_first_slot(&form);
        });
        let code_label = format!("{CODE_LENGTH}-digit code");
        view! {
            <CardHead
                mark=|| view! { <MarkTile><ShieldCheckIcon class="size-5" /></MarkTile> }
                title="Check your email"
            >
                "Enter the code sent to "
                <span class="text-foreground font-medium break-all">{trimmed_email}</span>
                ". "
                <Button
                    variant=ButtonVariant::Link
                    on_click=switch_email
                    class="h-auto px-0 text-[13px]"
                >
                    "Use another email"
                </Button>
            </CardHead>
            <form
                node_ref=code_form_ref
                novalidate=true
                on:submit=submit_code
                class="flex flex-col gap-5"
            >
                <Field invalid=has_code_error class="gap-0">
                    <FieldLabel class="mb-1.5">{code_label}</FieldLabel>
                    <OtpField
                        length=CODE_LENGTH
                        value=code_value
                        autocomplete="one-time-code"
                        read_only=is_checking
                        on_value_change=change_code
                        on_value_complete=complete_code
                        class="gap-1.5 sm:gap-2"
                    >
                        {slots_view()}
                    </OtpField>
                    <ErrorPresence error=code_error />
                </Field>
                <p class="bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs">
                    "This preview sends no email. The code it accepts is "
                    <span class="text-foreground font-medium tabular-nums">
                        {PREVIEW_CODE_LABEL}
                    </span>
                </p>
                <div class=ROW>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=is_resend_waiting
                        on_click=resend_code
                        class="text-muted-foreground self-center sm:self-auto"
                    >
                        <SwapLabel text=resend_label />
                    </Button>
                    <SubmitButton label="Sign in" working_label="Checking" is_working=is_checking />
                </div>
            </form>
        }
        .into_any()
    };

    let done_step = move || {
        let signed_in_line = format!("is signed in to {PRODUCT_NAME} on this device.");
        view! {
            <CardHead
                mark=|| view! { <StatusOrb tone=StatusOrbTone::Success /> }
                title="Signed in"
                auto_focus_title=true
            >
                <span class="text-foreground font-medium break-all">{trimmed_email}</span>
                " "
                {signed_in_line}
            </CardHead>
            <div class=ROW>
                <p class="text-muted-foreground text-xs">"Sessions on this device last 30 days"</p>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=sign_out>
                    "Sign out"
                </Button>
            </div>
        }
        .into_any()
    };

    let shown_step = move || match step.get() {
        Step::Email => email_step(),
        Step::Code => code_step(),
        Step::Done => done_step(),
    };

    view! { <StepSwap step_key=step_key>{shown_step}</StepSwap> }
}
