use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::PasswordCheckIcon;
use ndekoui_leptos::use_id;

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::password_rules::{RuleList, are_met, rules_of};
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::label::Label;
use crate::components::ui::selected_mark::SelectedMark;
use crate::components::ui::switch::Switch;

const WORK_MS: u64 = 1100;

const NAME: &str = "Theo Marchand";

const EMAIL: &str = "theo.marchand@halden.example";

const MISMATCH: &str = "The two passwords are different";

fn key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "form"
}

fn password_problem_of(password: &str) -> Option<String> {
    let rules = rules_of(password, EMAIL);
    let is_accepted = are_met(&rules);
    if is_accepted {
        return None;
    }
    Some("Meet every rule below first".to_string())
}

fn repeat_problem_of(password: &str, repeat: &str) -> Option<String> {
    if repeat.is_empty() {
        return Some("Type the password a second time".to_string());
    }
    if password != repeat {
        return Some(MISMATCH.to_string());
    }
    None
}

fn early_problem_of(password: &str, repeat: &str) -> Option<String> {
    let is_on_track = password.starts_with(repeat);
    if is_on_track {
        return None;
    }
    Some(MISMATCH.to_string())
}

fn is_matching(password: &str, repeat: &str) -> bool {
    let has_repeat = !repeat.is_empty();
    has_repeat && password == repeat
}

fn session_line_of(signs_out: bool) -> &'static str {
    if signs_out {
        return "Every other device has been signed out.";
    }
    "Your other devices stay signed in."
}

#[component]
pub fn AuthKit12() -> impl IntoView {
    let switch_id = StoredValue::new(use_id());
    let is_done = RwSignal::new(false);
    let is_saving = RwSignal::new(false);
    let password = RwSignal::new(String::new());
    let password_error = RwSignal::new(None::<String>);
    let repeat = RwSignal::new(String::new());
    let repeat_error = RwSignal::new(None::<String>);
    let signs_out = RwSignal::new(true);
    let finish = move || {
        is_saving.set(false);
        is_done.set(true);
    };
    use_after(move || is_saving.get(), WORK_MS, finish);

    let change_password = move |text: String| {
        let problem = repeat.with_untracked(|repeat| early_problem_of(&text, repeat));
        password.set(text);
        password_error.set(None);
        repeat_error.set(problem);
    };
    let change_repeat = move |text: String| {
        let problem = password.with_untracked(|password| early_problem_of(password, &text));
        repeat.set(text);
        repeat_error.set(problem);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_saving.get_untracked() {
            return;
        }
        let typed = password.get_untracked();
        let typed_again = repeat.get_untracked();
        let password_problem = password_problem_of(&typed);
        let repeat_problem = repeat_problem_of(&typed, &typed_again);
        let has_password = password_problem.is_none();
        let has_repeat = repeat_problem.is_none();
        password_error.set(password_problem);
        repeat_error.set(repeat_problem);
        is_saving.set(has_password && has_repeat);
    };
    let start_over = move |_: ()| {
        password.set(String::new());
        repeat.set(String::new());
        is_done.set(false);
    };

    let rules = Signal::derive(move || rules_of(&password.read(), EMAIL));
    let matching = Signal::derive(move || is_matching(&password.read(), &repeat.read()));
    let done_step = move || {
        view! {
            <DoneStep title="Password changed" action="Change it again" on_action=start_over>
                {move || session_line_of(signs_out.get())}
            </DoneStep>
        }
        .into_any()
    };
    let form_step = move || {
        view! {
            <AuthHead
                mark=|| view! { <AuthMark><PasswordCheckIcon /></AuthMark> }
                title="Choose a new password"
            >
                "The old one stops working as soon as you save."
            </AuthHead>
            <AccountChip name=NAME email=EMAIL />
            <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                <PasswordField
                    label="New password"
                    value=password
                    error=password_error
                    autocomplete="new-password"
                    read_only=is_saving
                    on_value_change=change_password
                >
                    <RuleList rules=rules class="pt-3" />
                </PasswordField>
                <PasswordField
                    label="Repeat the password"
                    value=repeat
                    error=repeat_error
                    autocomplete="new-password"
                    read_only=is_saving
                    on_value_change=change_repeat
                >
                    <Fold open=matching>
                        <p
                            role="status"
                            class="text-success-foreground flex items-center gap-1.5 pt-1.5 text-xs"
                        >
                            <SelectedMark />
                            "Both passwords match"
                        </p>
                    </Fold>
                </PasswordField>
                <div class="flex items-center justify-between gap-4">
                    <Label
                        attr:r#for=switch_id.get_value()
                        class="text-[13px] font-normal text-pretty"
                    >
                        "Sign out my other devices"
                    </Label>
                    <Switch
                        id=switch_id.get_value()
                        checked=signs_out
                        on_checked_change=move |next: bool| signs_out.set(next)
                    />
                </div>
                <SubmitButton
                    label="Save new password"
                    working_label="Saving"
                    is_working=is_saving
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
