pub mod data;
pub mod inbox;
pub mod parts;
pub mod password_field;
pub mod rules;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftIcon, CheckIcon, UmbrellaIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton, clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{JOURNEY, PRODUCT_NAME, RESEND_SECONDS, Stage, WORK_MS, sent_line_of};
use self::inbox::InboxWindow;
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::password_field::{PasswordField, RuleList};
use self::rules::{email_problem_of, password_problem_of};

const DOT_IDLE: &str = "bg-foreground/[0.04] text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

const DOT_CURRENT: &str = "bg-primary text-primary-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

const DOT_PAST: &str = "bg-success/10 text-success-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

fn is_past(stage: Stage, current: Stage) -> bool {
    let is_finished = current == Stage::Done;
    stage < current || is_finished
}

fn dot_class_of(stage: Stage, current: Stage) -> &'static str {
    if is_past(stage, current) {
        return DOT_PAST;
    }
    if stage == current {
        return DOT_CURRENT;
    }
    DOT_IDLE
}

fn label_class_of(stage: Stage, current: Stage) -> &'static str {
    if stage == current {
        return "text-foreground text-[13px] font-medium transition-colors duration-200 max-sm:sr-only";
    }
    "text-muted-foreground text-[13px] transition-colors duration-200 max-sm:sr-only"
}

fn current_mark_of(stage: Stage, current: Stage) -> Option<&'static str> {
    (stage == current).then_some("step")
}

fn resend_label_of(seconds: u32) -> String {
    if seconds == 0 {
        return "Send a new link".to_string();
    }
    let clock = clock_of(seconds);
    format!("New link in {clock}")
}

fn journey_row(
    index: usize,
    stage: Stage,
    label: &'static str,
    current: RwSignal<Stage>,
) -> impl IntoView {
    let glyph_key = Signal::derive(move || is_past(stage, current.get()).to_string());
    let glyph = move || {
        if is_past(stage, current.get()) {
            return view! { <CheckIcon class="size-3.5" /> }.into_any();
        }
        (index + 1).to_string().into_any()
    };
    view! {
        <li
            aria-current=move || current_mark_of(stage, current.get())
            class="flex items-center gap-2"
        >
            <span aria-hidden="true" class=move || dot_class_of(stage, current.get())>
                <Swap swap_key=glyph_key>{glyph}</Swap>
            </span>
            <span class=move || label_class_of(stage, current.get())>{label}</span>
        </li>
    }
}

#[component]
fn Journey(current: RwSignal<Stage>) -> impl IntoView {
    let rows = JOURNEY
        .into_iter()
        .enumerate()
        .map(|(index, (stage, label))| journey_row(index, stage, label, current));
    view! {
        <ol aria-label="Password reset" class="flex flex-wrap items-center gap-x-5 gap-y-2">
            {rows.collect_view()}
        </ol>
    }
}

#[component]
pub fn Auth10() -> impl IntoView {
    let stage = RwSignal::new(Stage::Forgot);
    let has_moved = RwSignal::new(false);
    let is_working = RwSignal::new(false);
    let sent_count = RwSignal::new(0_u32);
    let seconds = use_countdown();
    let email = RwSignal::new(String::new());
    let email_error = RwSignal::new(None::<String>);
    let password = RwSignal::new(String::new());
    let password_error = RwSignal::new(None::<String>);
    let repeated = RwSignal::new(String::new());
    let repeated_error = RwSignal::new(None::<String>);

    let mark_sent = move || {
        sent_count.update(|count| *count += 1);
        seconds.set(RESEND_SECONDS);
        stage.set(Stage::Sent);
    };

    use_delay(is_working, WORK_MS, move || {
        is_working.set(false);
        has_moved.set(true);
        let was_choosing = stage.get_untracked() == Stage::Choose;
        if was_choosing {
            stage.set(Stage::Done);
            return;
        }
        mark_sent();
    });

    let ask_link = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_working.get_untracked() {
            return;
        }
        let problem = email.with_untracked(|text| email_problem_of(text));
        let has_problem = problem.is_some();
        email_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        is_working.set(true);
    };

    let save_password = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_working.get_untracked() {
            return;
        }
        let password_problem = password.with_untracked(|text| password_problem_of(text));
        let is_same = password.get_untracked() == repeated.get_untracked();
        let repeated_problem = (!is_same).then(|| "The two passwords are different".to_string());
        let has_password_problem = password_problem.is_some();
        password_error.set(password_problem);
        repeated_error.set(repeated_problem);
        if has_password_problem || !is_same {
            focus_problem();
            return;
        }
        is_working.set(true);
    };

    let open_link = move |_: ()| {
        password.set(String::new());
        repeated.set(String::new());
        stage.set(Stage::Choose);
    };

    let start_again = move |_: ev::MouseEvent| {
        has_moved.set(true);
        stage.set(Stage::Forgot);
    };

    let forgot_step = move || {
        let takes_focus = has_moved.get_untracked();
        view! {
            <StepTitle title="Forgot your password?" takes_focus=takes_focus>
                "Tell us the email you sign in with and we send a link."
            </StepTitle>
            <form novalidate=true on:submit=ask_link class="flex flex-col gap-4">
                <TextField
                    label="Email"
                    kind="email"
                    autocomplete="username"
                    placeholder="name@company.com"
                    value=email
                    error=email_error
                    read_only=is_working
                />
                <SubmitButton
                    label="Send the link"
                    working_label="Sending the link"
                    is_working=is_working
                />
            </form>
        }
    };

    let sent_step = move || {
        let shown_email = move || email.with(|email| email.trim().to_string());
        let rest = move || {
            let line = sent_line_of(sent_count.get());
            format!(". {line} Press the button inside the email to go on.")
        };
        let is_waiting = Signal::derive(move || seconds.get() > 0);
        view! {
            <StepTitle title="Check your inbox" takes_focus=true>
                "We wrote to "
                <span class="text-foreground font-medium break-all">{shown_email}</span>
                {rest}
            </StepTitle>
            <div class="flex flex-wrap gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Lg
                    disabled=is_waiting
                    focusable_when_disabled=true
                    on_click=move |_: ev::MouseEvent| mark_sent()
                >
                    <span class="tabular-nums">{move || resend_label_of(seconds.get())}</span>
                </Button>
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Lg on_click=start_again>
                    <ArrowLeftIcon />
                    "Use another email"
                </Button>
            </div>
        }
    };

    let choose_step = move || {
        view! {
            <StepTitle title="Choose a new password" takes_focus=true>
                "Every other device is signed out once you save it."
            </StepTitle>
            <form novalidate=true on:submit=save_password class="flex flex-col gap-4">
                <PasswordField
                    label="New password"
                    autocomplete="new-password"
                    value=password
                    error=password_error
                    read_only=is_working
                />
                <RuleList password=password />
                <PasswordField
                    label="Repeat it"
                    autocomplete="new-password"
                    value=repeated
                    error=repeated_error
                    read_only=is_working
                />
                <SubmitButton
                    label="Save password"
                    working_label="Saving password"
                    is_working=is_working
                />
            </form>
        }
    };

    let done_step = move || {
        view! {
            <StatusOrb tone=StatusOrbTone::Success />
            <StepTitle title="All set" takes_focus=true>
                "Your new password works from now on. The link in the email is closed."
            </StepTitle>
            <Button size=ButtonSize::Lg class="w-full" on_click=start_again>
                "Back to the start"
            </Button>
        }
    };

    let step_key = Signal::derive(move || stage.get().key());
    let shown_step = move || match stage.get() {
        Stage::Forgot => forgot_step().into_any(),
        Stage::Sent => sent_step().into_any(),
        Stage::Choose => choose_step().into_any(),
        Stage::Done => done_step().into_any(),
    };

    view! {
        <div
            data-auth-page="true"
            class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col gap-10 px-4 py-6 sm:px-8"
        >
            <header class="mx-auto flex w-full max-w-5xl flex-wrap items-center justify-between gap-4">
                <BrandLine name=PRODUCT_NAME>
                    <UmbrellaIcon class="size-4" />
                </BrandLine>
                <Journey current=stage />
            </header>
            <main class="mx-auto grid w-full max-w-5xl flex-1 items-start gap-10 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)] lg:items-center lg:gap-16">
                <AnimatedSize content_class="relative">
                    <StepSwap step_key=step_key>{shown_step}</StepSwap>
                </AnimatedSize>
                <InboxWindow stage=stage email=email on_open_link=open_link />
            </main>
        </div>
    }
}
