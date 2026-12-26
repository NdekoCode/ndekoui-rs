pub mod data;
pub mod parts;
pub mod password_field;
pub mod preview;
pub mod rules;
pub mod session;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftIcon, BriefcaseIcon};

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{AuthDivider, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{PREVIEW_PASSWORD, PRODUCT_NAME};
use self::parts::{BrandLine, PreviewNote, StepTitle, TextField};
use self::password_field::PasswordField;
use self::preview::ProductPreview;
use self::session::{Session, Step, use_auth_session};

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Form => "form",
        Step::ResetSent => "reset-sent",
        Step::SignedIn => "signed-in",
    }
}

fn way_of(provider: Option<&'static str>) -> &'static str {
    provider.unwrap_or("your password")
}

#[component]
fn FormStep(session: Session) -> impl IntoView {
    let is_checking = session.is_checking;
    let is_remembered = session.is_remembered;
    let takes_focus = session.has_moved.get_untracked();
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        session.submit();
    };
    let send_reset = move |_: ev::MouseEvent| session.send_reset();
    view! {
        <StepTitle title="Welcome back" takes_focus=takes_focus>
            "Sign in to see where your crews are today."
        </StepTitle>
        <div class="grid grid-cols-2 gap-2">
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                disabled=is_checking
                on_click=move |_: ev::MouseEvent| session.open_provider("Google")
            >
                <BrandLogo brand=BrandSlug::Google />
                "Google"
            </Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                disabled=is_checking
                on_click=move |_: ev::MouseEvent| session.open_provider("GitHub")
            >
                <BrandLogo brand=BrandSlug::GitHub />
                "GitHub"
            </Button>
        </div>
        <AuthDivider label="or with your password" />
        <form novalidate=true on:submit=submit class="flex flex-col gap-4">
            <TextField
                label="Email"
                kind="email"
                autocomplete="username"
                placeholder="name@company.com"
                value=session.email
                error=session.email_error
                read_only=is_checking
            />
            <PasswordField
                value=session.password
                error=session.password_error
                read_only=is_checking
                aside=move || {
                    view! {
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Link
                            class="h-auto px-0 text-xs"
                            on_click=send_reset
                        >
                            "Forgot password?"
                        </Button>
                    }
                }
            />
            <label class="flex w-fit cursor-pointer items-center gap-2 text-[13px]">
                <Checkbox
                    checked=is_remembered
                    on_checked_change=move |next: bool| is_remembered.set(next)
                />
                "Keep me signed in on this device"
            </label>
            <SubmitButton label="Sign in" working_label="Signing in" is_working=is_checking />
        </form>
        <PreviewNote
            text="This preview accepts any email with the password"
            secret=PREVIEW_PASSWORD
        />
    }
}

#[component]
fn ResetSentStep(session: Session) -> impl IntoView {
    let email = move || session.email.with(|email| email.trim().to_string());
    view! {
        <StatusOrb tone=StatusOrbTone::Info />
        <StepTitle title="Check your email" takes_focus=true>
            "If "
            <span class="text-foreground font-medium break-all">{email}</span>
            " has an account, a link to choose a new password is on its way. It works for 30 minutes."
        </StepTitle>
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Lg
            class="w-full"
            on_click=move |_: ev::MouseEvent| session.go_to(Step::Form)
        >
            <ArrowLeftIcon />
            "Back to sign in"
        </Button>
    }
}

fn stay_line_of(is_remembered: bool) -> &'static str {
    if is_remembered {
        return "This device stays signed in for 30 days.";
    }
    "You will be signed out when you close the browser."
}

#[component]
fn SignedInStep(session: Session) -> impl IntoView {
    let line = move || {
        let way = way_of(session.provider.get());
        let stay_line = stay_line_of(session.is_remembered.get());
        format!("Signed in with {way}. {stay_line}")
    };
    view! {
        <StatusOrb tone=StatusOrbTone::Success />
        <StepTitle title="You are signed in" takes_focus=true>
            {line}
        </StepTitle>
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Lg
            class="w-full"
            on_click=move |_: ev::MouseEvent| session.sign_out()
        >
            "Sign out"
        </Button>
    }
}

#[component]
pub fn Auth05() -> impl IntoView {
    let session = use_auth_session();
    let step_key = Signal::derive(move || key_of(session.step.get()));
    let shown_step = move || match session.step.get() {
        Step::Form => view! { <FormStep session=session /> }.into_any(),
        Step::ResetSent => view! { <ResetSentStep session=session /> }.into_any(),
        Step::SignedIn => view! { <SignedInStep session=session /> }.into_any(),
    };
    view! {
        <div
            data-auth-page="true"
            class="bg-background text-foreground grid min-h-dvh w-full p-2 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)]"
        >
            <main class="flex flex-col gap-10 px-4 py-4 sm:px-8 sm:py-6">
                <BrandLine name=PRODUCT_NAME>
                    <BriefcaseIcon class="size-4" />
                </BrandLine>
                <div class="flex flex-1 flex-col sm:items-center sm:justify-center">
                    <div class="w-full max-w-sm">
                        <AnimatedSize content_class="relative">
                            <StepSwap step_key=step_key>{shown_step}</StepSwap>
                        </AnimatedSize>
                    </div>
                </div>
                <p class="text-muted-foreground text-xs">
                    "New here? The person who runs your account can invite you."
                </p>
            </main>
            <ProductPreview />
        </div>
    }
}
