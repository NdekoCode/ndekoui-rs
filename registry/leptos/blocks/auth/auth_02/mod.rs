pub mod auth_kit;
pub mod data;
pub mod password_parts;

use leptos::ev;
use leptos::html::Input as InputElement;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{MailIcon, UserRoundPlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use self::auth_kit::{AuthFrame, CardHead, ErrorPresence, MarkTile, StepSwap, SubmitButton};
use self::data::{CREATE_DELAY_MS, EMAIL_PLACEHOLDER, LINK_LIFETIME_HOURS};
use self::password_parts::{
    PasswordField, PasswordRules, are_rules_met, personal_words_of, rules_of,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Form,
    Confirm,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Form => "form",
        Step::Confirm => "confirm",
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
        return Some("Enter your work email".to_string());
    }
    let is_valid = is_email_like(trimmed);
    if !is_valid {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

fn name_problem_of(name: &str) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("Enter your name as teammates will see it".to_string());
    }
    None
}

fn password_problem_of(is_password_ready: bool) -> Option<String> {
    if is_password_ready {
        return None;
    }
    Some("Meet every rule below to continue".to_string())
}

fn focus_input(input_ref: NodeRef<InputElement>) {
    let Some(input) = input_ref.get_untracked() else {
        return;
    };
    let _ = input.focus();
}

/// Create an account: a name, a work email and a password whose rules tick
/// as it is typed, then a step that asks to confirm the email.
#[component]
pub fn Auth02() -> impl IntoView {
    let step = RwSignal::new(Step::Form);
    let has_moved = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let name_error = RwSignal::new(None::<String>);
    let email_error = RwSignal::new(None::<String>);
    let password_error = RwSignal::new(None::<String>);
    let is_creating = RwSignal::new(false);
    let name_ref = NodeRef::<InputElement>::new();
    let email_ref = NodeRef::<InputElement>::new();
    let password_ref = NodeRef::<InputElement>::new();
    let step_key = Signal::derive(move || key_of(step.get()));
    let rules = Signal::derive(move || {
        let typed_name = name.get();
        let typed_email = email.get();
        let personal_words = personal_words_of(&typed_name, &typed_email);
        password.with(|typed| rules_of(typed, &personal_words))
    });
    let is_password_ready = Signal::derive(move || rules.with(|rules| are_rules_met(rules)));
    let trimmed_email = move || email.with(|text| text.trim().to_string());
    let name_value = Signal::derive(move || name.get());
    let email_value = Signal::derive(move || email.get());
    let password_value = Signal::derive(move || password.get());
    let has_name_error = Signal::derive(move || name_error.with(Option::is_some));
    let has_email_error = Signal::derive(move || email_error.with(Option::is_some));

    // The account is created a moment after Create account.
    Effect::new(move |_| {
        if !is_creating.get() {
            return;
        }
        let create = move || {
            is_creating.set(false);
            password.set(String::new());
            step.set(Step::Confirm);
            has_moved.set(true);
        };
        let timer = start_timeout(create, CREATE_DELAY_MS);
        on_cleanup(move || timer.clear());
    });

    let change_name = Callback::new(move |value: String| {
        name.set(value);
        name_error.set(None);
    });
    let change_email = Callback::new(move |value: String| {
        email.set(value);
        email_error.set(None);
    });
    let change_password = Callback::new(move |value: String| {
        password.set(value);
        password_error.set(None);
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_creating.get_untracked() {
            return;
        }
        let name_problem = name.with_untracked(|text| name_problem_of(text));
        let email_problem = email.with_untracked(|text| email_problem_of(text));
        let password_problem = password_problem_of(is_password_ready.get_untracked());
        let has_name_problem = name_problem.is_some();
        let has_email_problem = email_problem.is_some();
        let has_password_problem = password_problem.is_some();
        name_error.set(name_problem);
        email_error.set(email_problem);
        password_error.set(password_problem);
        // The first field with a problem, in the form's order, takes the focus.
        if has_name_problem {
            focus_input(name_ref);
            return;
        }
        if has_email_problem {
            focus_input(email_ref);
            return;
        }
        if has_password_problem {
            focus_input(password_ref);
            return;
        }
        is_creating.set(true);
    };
    let switch_email = Callback::new(move |_: ev::MouseEvent| {
        step.set(Step::Form);
        has_moved.set(true);
    });

    let form_step = move || {
        // A person who comes back to this step lands in the name field.
        Effect::new(move |_| {
            let Some(input) = name_ref.get() else {
                return;
            };
            if !has_moved.get_untracked() {
                return;
            }
            let _ = input.focus();
        });
        view! {
            <CardHead
                mark=|| view! { <MarkTile><UserRoundPlusIcon class="size-5" /></MarkTile> }
                title="Create your Tidewell account"
            >
                "Start a workspace for your team. You can invite people once it is ready."
            </CardHead>
            <form novalidate=true on:submit=submit class="flex flex-col gap-5">
                <Field invalid=has_name_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Full name"</FieldLabel>
                    <Input
                        node_ref=name_ref
                        attr:autocomplete="name"
                        attr:placeholder="Amara Okafor"
                        attr:readonly=move || is_creating.get()
                        value=name_value
                        on_value_change=change_name
                    />
                    <ErrorPresence error=name_error />
                </Field>
                <Field invalid=has_email_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Work email"</FieldLabel>
                    <Input
                        node_ref=email_ref
                        attr:r#type="email"
                        attr:inputmode="email"
                        attr:autocomplete="email"
                        attr:placeholder=EMAIL_PLACEHOLDER
                        attr:readonly=move || is_creating.get()
                        value=email_value
                        on_value_change=change_email
                    />
                    <ErrorPresence error=email_error />
                </Field>
                <PasswordField
                    label="Password"
                    value=password_value
                    auto_complete="new-password"
                    error=password_error
                    input_ref=password_ref
                    read_only=is_creating
                    on_value_change=change_password
                >
                    <PasswordRules rules=rules />
                </PasswordField>
                <SubmitButton
                    label="Create account"
                    working_label="Creating account"
                    is_working=is_creating
                />
            </form>
        }
        .into_any()
    };

    let confirm_step = move || {
        let lifetime_line = format!(
            ". Open it within {LINK_LIFETIME_HOURS} hours to finish creating your account."
        );
        view! {
            <CardHead
                mark=|| view! { <MarkTile><MailIcon class="size-5" /></MarkTile> }
                title="Confirm your email"
                auto_focus_title=true
            >
                "We sent a link to "
                <span class="text-foreground font-medium break-all">{trimmed_email}</span>
                {lifetime_line}
            </CardHead>
            <p class="bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs">
                "This preview sends no email and keeps no password"
            </p>
            <div class="flex justify-end">
                <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=switch_email>
                    "Use another email"
                </Button>
            </div>
        }
        .into_any()
    };

    let shown_step = move || match step.get() {
        Step::Form => form_step(),
        Step::Confirm => confirm_step(),
    };

    view! {
        <AuthFrame footer="By creating an account you accept the terms of service and the privacy notice">
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthFrame>
    }
}
