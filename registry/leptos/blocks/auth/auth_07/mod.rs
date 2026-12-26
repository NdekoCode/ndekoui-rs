pub mod data;
pub mod parts;
pub mod password_field;
pub mod rules;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BookOpenIcon, MailIcon};

use crate::components::ui::auth_card::{
    AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton, SwapLabel,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{
    CHECK_MS, KNOWN_EMAIL, MISMATCH, PREVIEW_PASSWORD, PRODUCT_NAME, Stage, stage_for,
};
use self::parts::{PreviewNote, TextField, focus_problem, focus_title, use_delay};
use self::password_field::{PasswordField, RuleList};
use self::rules::{email_problem_of, password_problem_of, required_problem_of};

#[component]
fn EmailChip(
    email: RwSignal<String>,
    is_locked: RwSignal<bool>,
    #[prop(into)] on_change: Callback<()>,
) -> impl IntoView {
    let shown_email = move || email.with(|email| email.trim().to_string());
    view! {
        <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1 pr-1 pl-3">
            <MailIcon class="text-muted-foreground size-4 shrink-0" />
            <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{shown_email}</span>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                disabled=is_locked
                attr:aria-label="Change email"
                on_click=move |_: ev::MouseEvent| on_change.run(())
            >
                "Change"
            </Button>
        </div>
    }
}

#[component]
pub fn Auth07() -> impl IntoView {
    let stage = RwSignal::new(Stage::Email);
    let has_moved = RwSignal::new(false);
    let is_checking = RwSignal::new(false);
    let email = RwSignal::new(String::new());
    let email_error = RwSignal::new(None::<String>);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(None::<String>);
    let password = RwSignal::new(String::new());
    let password_error = RwSignal::new(None::<String>);

    use_delay(is_checking, CHECK_MS, move || {
        is_checking.set(false);
        has_moved.set(true);
        let current = stage.get_untracked();
        match current {
            Stage::Email => {
                let next = email.with_untracked(|text| stage_for(text));
                stage.set(next);
            }
            Stage::Known => {
                let is_right = password.with_untracked(|text| text == PREVIEW_PASSWORD);
                if is_right {
                    stage.set(Stage::SignedIn);
                    focus_title();
                    return;
                }
                password_error.set(Some(MISMATCH.to_string()));
                focus_problem();
            }
            Stage::New => {
                stage.set(Stage::Created);
                focus_title();
            }
            Stage::SignedIn | Stage::Created => {}
        }
    });

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_checking.get_untracked() {
            return;
        }
        let current = stage.get_untracked();
        let has_problem = match current {
            Stage::Email => {
                let problem = email.with_untracked(|text| email_problem_of(text));
                email_error.set(problem.clone());
                problem.is_some()
            }
            Stage::Known => {
                let problem = password
                    .with_untracked(|text| required_problem_of(text, "Enter your password"));
                password_error.set(problem.clone());
                problem.is_some()
            }
            _ => {
                let name_problem =
                    name.with_untracked(|text| required_problem_of(text, "Enter your name"));
                let password_problem = password.with_untracked(|text| password_problem_of(text));
                let has_name_problem = name_problem.is_some();
                let has_password_problem = password_problem.is_some();
                name_error.set(name_problem);
                password_error.set(password_problem);
                has_name_problem || has_password_problem
            }
        };
        if has_problem {
            focus_problem();
            return;
        }
        is_checking.set(true);
    };

    let back_to_email = move || {
        password.set(String::new());
        password_error.set(None);
        name_error.set(None);
        stage.set(Stage::Email);
    };

    let title = Signal::derive(move || stage.get().title().to_string());
    let step_key = Signal::derive(move || stage.get().key());

    let fields = move || match stage.get() {
        Stage::Email => {
            let takes_focus = has_moved.get_untracked();
            view! {
                <TextField
                    label="Email"
                    kind="email"
                    autocomplete="username"
                    placeholder="name@company.com"
                    value=email
                    error=email_error
                    read_only=is_checking
                    takes_focus=takes_focus
                />
                <SubmitButton
                    label="Continue"
                    working_label="Looking you up"
                    is_working=is_checking
                />
                <PreviewNote text="For an account that exists, use" secret=KNOWN_EMAIL />
            }
            .into_any()
        }
        Stage::Known => view! {
            <EmailChip
                email=email
                is_locked=is_checking
                on_change=move |_: ()| back_to_email()
            />
            <PasswordField
                value=password
                error=password_error
                read_only=is_checking
                takes_focus=true
            />
            <SubmitButton label="Sign in" working_label="Signing in" is_working=is_checking />
            <PreviewNote text="The password in this preview is" secret=PREVIEW_PASSWORD />
        }
        .into_any(),
        Stage::New => view! {
            <EmailChip
                email=email
                is_locked=is_checking
                on_change=move |_: ()| back_to_email()
            />
            <TextField
                label="Your name"
                autocomplete="name"
                placeholder="Oriane Veldt"
                value=name
                error=name_error
                read_only=is_checking
                takes_focus=true
            />
            <PasswordField
                label="Choose a password"
                autocomplete="new-password"
                value=password
                error=password_error
                read_only=is_checking
            />
            <RuleList password=password />
            <SubmitButton
                label="Create account"
                working_label="Creating account"
                is_working=is_checking
            />
        }
        .into_any(),
        Stage::SignedIn | Stage::Created => view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| back_to_email()
            >
                "Sign out"
            </Button>
        }
        .into_any(),
    };

    let mark = move || {
        let is_settled = stage.get().is_settled();
        if is_settled {
            return view! { <StatusOrb tone=StatusOrbTone::Success /> }.into_any();
        }
        view! {
            <AuthMark>
                <BookOpenIcon />
            </AuthMark>
        }
        .into_any()
    };

    let footer_text = Signal::derive(move || stage.get().footer().to_string());

    view! {
        <main
            data-auth-page="true"
            class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col items-center justify-center gap-6 px-4 py-10"
        >
            <LiveRegion message=title />
            <AuthCard footer=move || view! { <SwapLabel text=footer_text /> }>
                <AuthHead mark=move || mark title=title>
                    {move || stage.get().line()}
                </AuthHead>
                <form novalidate=true on:submit=submit>
                    <StepSwap step_key=step_key>
                        <div class="flex flex-col gap-4">{fields}</div>
                    </StepSwap>
                </form>
            </AuthCard>
            <p class="text-muted-foreground text-xs">
                {format!("{PRODUCT_NAME} keeps your notes on servers you choose.")}
            </p>
        </main>
    }
}
