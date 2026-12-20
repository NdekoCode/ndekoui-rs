pub mod auth_kit;
pub mod data;
pub mod password_parts;

use leptos::ev;
use leptos::html::Input as InputElement;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{LockIcon, MailIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::auth_kit::{
    AuthFrame, CardHead, ErrorPresence, MarkTile, StepSwap, SubmitButton, SwapLabel, clock_of,
    use_countdown,
};
use self::data::{
    CHANGE_DELAY_MS, EMAIL_PLACEHOLDER, LINK_LIFETIME_MINUTES, RESEND_SECONDS, RESENT_NOTICE_MS,
    SEND_DELAY_MS,
};
use self::password_parts::{
    PasswordField, PasswordRule, PasswordRules, are_rules_met, personal_words_of, rules_of,
};

const ROW: &str = "flex flex-col-reverse gap-3 sm:flex-row sm:items-center sm:justify-between";

const WEAK_PASSWORD: &str = "Meet every rule below to continue";

const MISMATCH: &str = "Type the same password in both fields";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Request,
    Sent,
    Choose,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Request => "request",
        Step::Sent => "sent",
        Step::Choose => "choose",
        Step::Done => "done",
    }
}

/// A dot that is neither the first nor the last character of the domain.
fn has_inner_dot(domain: &str) -> bool {
    let characters: Vec<char> = domain.chars().collect();
    let count = characters.len();
    if count < 3 {
        return false;
    }
    let inner = &characters[1..count - 1];
    inner.contains(&'.')
}

/// Text, an `@`, and a domain with a dot inside, with no space anywhere.
fn is_email_like(text: &str) -> bool {
    let has_space = text.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let has_no_local = local.is_empty();
    let has_second_at = domain.contains('@');
    if has_no_local || has_second_at {
        return false;
    }
    has_inner_dot(domain)
}

fn email_problem_of(email: &str) -> Option<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Some("Enter the email you sign in with".to_string());
    }
    let is_valid = is_email_like(trimmed);
    if !is_valid {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

fn resend_label_of(seconds: u32, is_resent: bool) -> String {
    if is_resent {
        return "Link sent again".to_string();
    }
    if seconds > 0 {
        let clock = clock_of(seconds);
        return format!("Send it again in {clock}");
    }
    "Send it again".to_string()
}

fn match_rule_of(password: &str, confirmation: &str) -> PasswordRule {
    let has_confirmation = !confirmation.is_empty();
    let is_same = password == confirmation;
    let is_match = has_confirmation && is_same;
    PasswordRule {
        id: "match",
        label: "Both fields match".to_string(),
        is_met: is_match,
    }
}

fn focus_input(input_ref: NodeRef<InputElement>) {
    let Some(input) = input_ref.get_untracked() else {
        return;
    };
    let _ = input.focus();
}

/// Reset a password: an email, a link sent to it with a countdown before it
/// can be sent again, then a new password typed twice whose rules tick as it
/// is typed.
#[component]
pub fn Auth03() -> impl IntoView {
    let step = RwSignal::new(Step::Request);
    let has_moved = RwSignal::new(false);
    let email = RwSignal::new(String::new());
    let email_error = RwSignal::new(None::<String>);
    let is_sending = RwSignal::new(false);
    let is_resent = RwSignal::new(false);
    let password = RwSignal::new(String::new());
    let confirmation = RwSignal::new(String::new());
    let password_error = RwSignal::new(None::<String>);
    let confirmation_error = RwSignal::new(None::<String>);
    let is_changing = RwSignal::new(false);
    let countdown = use_countdown();
    let email_ref = NodeRef::<InputElement>::new();
    let password_ref = NodeRef::<InputElement>::new();
    let confirmation_ref = NodeRef::<InputElement>::new();
    let step_key = Signal::derive(move || key_of(step.get()));
    let trimmed_email = move || email.with(|text| text.trim().to_string());
    let email_value = Signal::derive(move || email.get());
    let password_value = Signal::derive(move || password.get());
    let confirmation_value = Signal::derive(move || confirmation.get());
    let has_email_error = Signal::derive(move || email_error.with(Option::is_some));
    let is_resend_waiting = Signal::derive(move || countdown.get() > 0);
    let resend_label = Signal::derive(move || {
        let seconds = countdown.get();
        let was_resent = is_resent.get();
        resend_label_of(seconds, was_resent)
    });
    let password_rules = Signal::derive(move || {
        let typed_email = email.get();
        let personal_words = personal_words_of("", &typed_email);
        password.with(|typed| rules_of(typed, &personal_words))
    });
    let match_rule = Signal::derive(move || {
        let typed = password.get();
        let confirmed = confirmation.get();
        match_rule_of(&typed, &confirmed)
    });
    let rules = Signal::derive(move || {
        let mut all_rules = password_rules.get();
        let last_rule = match_rule.get();
        all_rules.push(last_rule);
        all_rules
    });
    let is_password_ready =
        Signal::derive(move || password_rules.with(|rules| are_rules_met(rules)));

    // The link is sent a moment after Send reset link.
    Effect::new(move |_| {
        if !is_sending.get() {
            return;
        }
        let send = move || {
            is_sending.set(false);
            step.set(Step::Sent);
            has_moved.set(true);
            countdown.set(RESEND_SECONDS);
        };
        let timer = start_timeout(send, SEND_DELAY_MS);
        on_cleanup(move || timer.clear());
    });

    // The password changes a moment after Change password.
    Effect::new(move |_| {
        if !is_changing.get() {
            return;
        }
        let change = move || {
            is_changing.set(false);
            password.set(String::new());
            confirmation.set(String::new());
            step.set(Step::Done);
        };
        let timer = start_timeout(change, CHANGE_DELAY_MS);
        on_cleanup(move || timer.clear());
    });

    // Link sent again reads for a moment, then the countdown shows.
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
    let request_link = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_sending.get_untracked() {
            return;
        }
        let problem = email.with_untracked(|text| email_problem_of(text));
        let has_problem = problem.is_some();
        email_error.set(problem);
        if has_problem {
            focus_input(email_ref);
            return;
        }
        is_sending.set(true);
    };
    let resend_link = Callback::new(move |_: ev::MouseEvent| {
        is_resent.set(true);
        countdown.set(RESEND_SECONDS);
    });
    let switch_email = Callback::new(move |_: ev::MouseEvent| {
        step.set(Step::Request);
        has_moved.set(true);
    });
    let open_link = Callback::new(move |_: ev::MouseEvent| {
        password_error.set(None);
        confirmation_error.set(None);
        step.set(Step::Choose);
        has_moved.set(true);
    });
    let change_password = Callback::new(move |value: String| {
        password.set(value);
        password_error.set(None);
    });
    let change_confirmation = Callback::new(move |value: String| {
        confirmation.set(value);
        confirmation_error.set(None);
    });
    let change_password_now = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_changing.get_untracked() {
            return;
        }
        if !is_password_ready.get_untracked() {
            let problem = WEAK_PASSWORD.to_string();
            password_error.set(Some(problem));
            focus_input(password_ref);
            return;
        }
        let is_match = match_rule.with_untracked(|rule| rule.is_met);
        if !is_match {
            let problem = MISMATCH.to_string();
            confirmation_error.set(Some(problem));
            focus_input(confirmation_ref);
            return;
        }
        is_changing.set(true);
    };
    let start_over = Callback::new(move |_: ev::MouseEvent| {
        email.set(String::new());
        step.set(Step::Request);
        has_moved.set(true);
    });

    let request_step = move || {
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
        let lifetime_line = format!("The link works for {LINK_LIFETIME_MINUTES} minutes");
        view! {
            <CardHead
                mark=|| view! { <MarkTile><LockIcon class="size-5" /></MarkTile> }
                title="Reset your password"
            >
                "Enter the email you sign in with and we send a link to choose a new password."
            </CardHead>
            <form novalidate=true on:submit=request_link class="flex flex-col gap-5">
                <Field invalid=has_email_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Email"</FieldLabel>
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
                    <SubmitButton
                        label="Send reset link"
                        working_label="Sending link"
                        is_working=is_sending
                    />
                </div>
            </form>
        }
        .into_any()
    };

    let sent_step = move || {
        let lifetime_line =
            format!(", a reset link is on its way. It works for {LINK_LIFETIME_MINUTES} minutes.");
        view! {
            <CardHead
                mark=|| view! { <MarkTile><MailIcon class="size-5" /></MarkTile> }
                title="Check your email"
                auto_focus_title=true
            >
                "If an account uses "
                <span class="text-foreground font-medium break-all">{trimmed_email}</span>
                {lifetime_line}
            </CardHead>
            <p class="bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs">
                "This preview sends no email. Open the link from here instead."
            </p>
            <div class="flex flex-col gap-3">
                <div class=ROW>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=is_resend_waiting
                        on_click=resend_link
                        class="text-muted-foreground self-center sm:self-auto"
                    >
                        <SwapLabel text=resend_label />
                    </Button>
                    <Button size=ButtonSize::Lg on_click=open_link class="w-full sm:w-auto">
                        "Open the reset link"
                    </Button>
                </div>
                <Button
                    variant=ButtonVariant::Link
                    on_click=switch_email
                    class="h-auto self-center px-0 text-xs sm:self-start"
                >
                    "Use another email"
                </Button>
            </div>
        }
        .into_any()
    };

    let choose_step = move || {
        view! {
            <CardHead
                mark=|| view! { <MarkTile><LockIcon class="size-5" /></MarkTile> }
                title="Choose a new password"
            >
                "For "
                <span class="text-foreground font-medium break-all">{trimmed_email}</span>
                ". Other devices sign out once it changes."
            </CardHead>
            <form novalidate=true on:submit=change_password_now class="flex flex-col gap-5">
                <PasswordField
                    label="New password"
                    value=password_value
                    auto_complete="new-password"
                    error=password_error
                    input_ref=password_ref
                    auto_focus=true
                    read_only=is_changing
                    on_value_change=change_password
                >
                    <PasswordRules rules=rules />
                </PasswordField>
                <PasswordField
                    label="Type it again"
                    value=confirmation_value
                    auto_complete="new-password"
                    error=confirmation_error
                    input_ref=confirmation_ref
                    read_only=is_changing
                    on_value_change=change_confirmation
                />
                <SubmitButton
                    label="Change password"
                    working_label="Changing password"
                    is_working=is_changing
                />
            </form>
        }
        .into_any()
    };

    let done_step = move || {
        view! {
            <CardHead
                mark=|| view! { <StatusOrb tone=StatusOrbTone::Success /> }
                title="Password changed"
                auto_focus_title=true
            >
                "Your other devices are signed out. Sign in again with the new password."
            </CardHead>
            <div class="flex justify-end">
                <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=start_over>
                    "Start over"
                </Button>
            </div>
        }
        .into_any()
    };

    let shown_step = move || match step.get() {
        Step::Request => request_step(),
        Step::Sent => sent_step(),
        Step::Choose => choose_step(),
        Step::Done => done_step(),
    };

    view! {
        <AuthFrame footer="For your safety, this page never says whether an account uses an address">
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthFrame>
    }
}
