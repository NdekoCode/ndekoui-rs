use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleCheckIcon, MailIcon, XIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::{ENTER, email_problem_of};
use crate::components::ui::auth_card::{ErrorPresence, clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::Field;
use crate::components::ui::input::Input;

const RESEND_SECONDS: u32 = 30;

const FIRST_EMAIL: &str = "ines@fernhollow.example";

const BANNER: &str = "hairline-ring w-full min-w-0 max-w-2xl rounded-xl p-3 text-[13px] transition-colors duration-200 sm:ps-4";

const LAYOUT: &str = "flex flex-wrap items-center gap-x-4 gap-y-3";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Waiting,
    Editing,
    Verified,
    Closed,
}

fn tone_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Verified => "bg-success/10 ring-success/20",
        Phase::Closed => "bg-foreground/[0.03] ring-border",
        _ => "bg-primary/[0.06] ring-primary/20",
    }
}

fn resend_label_of(seconds: u32) -> String {
    if seconds == 0 {
        return "Send again".to_string();
    }
    format!("Send again in {}", clock_of(seconds))
}

#[component]
pub fn AuthKit44() -> impl IntoView {
    let phase = RwSignal::new(Phase::Waiting);
    let email = RwSignal::new(FIRST_EMAIL.to_string());
    let draft = RwSignal::new(FIRST_EMAIL.to_string());
    let error = RwSignal::new(None::<String>);
    let field = NodeRef::<leptos::html::Input>::new();
    let seconds = use_countdown();
    let is_counting = Signal::derive(move || seconds.get() > 0);
    let has_error = Signal::derive(move || error.with(Option::is_some));
    Effect::new(move |_| {
        let Some(input) = field.get() else {
            return;
        };
        let _ = input.focus();
    });
    let send_again = move |_: ev::MouseEvent| {
        seconds.set(RESEND_SECONDS);
        toast::success("A new link is on its way", ToastOptions::new());
    };
    let edit = move |_: ev::MouseEvent| {
        draft.set(email.get_untracked());
        error.set(None);
        phase.set(Phase::Editing);
    };
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = draft.get_untracked();
        let problem = email_problem_of(&typed);
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            return;
        }
        let next = typed.trim().to_lowercase();
        email.set(next);
        seconds.set(RESEND_SECONDS);
        phase.set(Phase::Waiting);
    };
    let cancel_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            phase.set(Phase::Waiting);
        }
    };
    let change_draft = move |value: String| {
        draft.set(value);
        error.set(None);
    };
    let show = move |next: Phase| move |_: ev::MouseEvent| phase.set(next);
    let content = move || {
        match phase.get() {
        Phase::Waiting => view! {
            <div class=LAYOUT>
                <MailIcon class="text-primary-ink size-4 shrink-0" />
                <p class="min-w-0 flex-1 basis-60 text-pretty">
                    <span class="font-medium">"Verify your email. "</span>
                    <span class="text-muted-foreground">
                        "Open the link we sent to "
                        <span class="text-foreground [overflow-wrap:anywhere]">{move || email.get()}</span>
                    </span>
                </p>
                <div class="flex flex-wrap items-center gap-1">
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=edit>
                        "Change email"
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        class="tabular-nums"
                        disabled=is_counting
                        on_click=send_again
                    >
                        {move || resend_label_of(seconds.get())}
                    </Button>
                    <Button
                        size=ButtonSize::Sm
                        class="rounded-md"
                        on_click=show(Phase::Verified)
                    >
                        "I opened it"
                    </Button>
                </div>
            </div>
        }
        .into_any(),
        Phase::Editing => view! {
            <form
                novalidate=true
                on:submit=save
                class=cn(&["flex flex-wrap items-start gap-2", ENTER])
            >
                <Field invalid=has_error class="min-w-0 flex-1 basis-60 gap-0">
                    <Input
                        node_ref=field
                        attr:r#type="email"
                        attr:aria-label="New email"
                        attr:autocomplete="email"
                        value=draft
                        on_value_change=change_draft
                        on:keydown=cancel_on_escape
                    />
                    <ErrorPresence error=error />
                </Field>
                <Button r#type="submit">"Send the link"</Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    on_click=show(Phase::Waiting)
                >
                    "Cancel"
                </Button>
            </form>
        }
        .into_any(),
        Phase::Verified => view! {
            <div class=cn(&[LAYOUT, ENTER])>
                <CircleCheckIcon class="text-success-foreground size-4 shrink-0" />
                <p class="min-w-0 flex-1 basis-40 text-pretty">
                    <span class="font-medium">"Email verified. "</span>
                    <span class="text-muted-foreground">
                        "You can now invite people and publish."
                    </span>
                </p>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Close"
                    on_click=show(Phase::Closed)
                >
                    <XIcon class="size-4" />
                </Button>
            </div>
        }
        .into_any(),
        Phase::Closed => view! {
            <div class=cn(&[LAYOUT, ENTER])>
                <p class="text-muted-foreground min-w-0 flex-1 text-pretty">
                    "The banner is gone for good once the email is verified."
                </p>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=show(Phase::Waiting)
                >
                    "Show it again"
                </Button>
            </div>
        }
        .into_any(),
    }
    };
    view! {
        <section
            aria-label="Email verification"
            aria-live="polite"
            class=move || cn(&[BANNER, tone_of(phase.get())])
        >
            {content}
        </section>
    }
}
