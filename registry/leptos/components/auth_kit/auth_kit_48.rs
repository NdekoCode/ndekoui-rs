use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, ClockIcon, LaptopIcon, LoaderCircleIcon, MapPinIcon};

use crate::components::auth_kit::parts::account_kit::email_problem_of;
use crate::components::ui::auth_card::{AuthCard, AuthHead, ErrorPresence, StepSwap};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const TASK_MS: u64 = 900;

const EMAIL: &str = "ines@fernhollow.example";

const FACT: &str = "flex items-start gap-3 px-3 py-2";

const FACT_ICON: &str = "text-muted-foreground mt-px size-4 shrink-0";

const TASKS: [(&str, &str); 3] = [
    ("Signing that device out", "That device is signed out"),
    ("Closing its open sessions", "Its open sessions are closed"),
    ("Pausing your 2 API keys", "Your 2 API keys are paused"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Asking,
    Recognised,
    Securing(usize),
    Sent,
}

fn step_key_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Asking => "asking",
        Phase::Recognised => "recognised",
        Phase::Securing(_) => "securing",
        Phase::Sent => "sent",
    }
}

fn done_count_of(phase: Phase) -> usize {
    match phase {
        Phase::Securing(done) => done,
        _ => TASKS.len(),
    }
}

fn next_phase_of(phase: Phase) -> Option<Phase> {
    let Phase::Securing(done) = phase else {
        return None;
    };
    if done >= TASKS.len() {
        return None;
    }
    Some(Phase::Securing(done + 1))
}

fn task_text_of(index: usize, done: usize) -> &'static str {
    let (doing, finished) = TASKS[index];
    if index < done {
        return finished;
    }
    doing
}

fn task_tone_of(index: usize, done: usize) -> &'static str {
    if index <= done {
        return "text-foreground";
    }
    "text-muted-foreground"
}

fn email_mismatch_of(email: &str) -> Option<String> {
    let problem = email_problem_of(email);
    if problem.is_some() {
        return problem;
    }
    let is_same = email.trim().eq_ignore_ascii_case(EMAIL);
    if !is_same {
        return Some("This is not the email of the account".to_string());
    }
    None
}

#[component]
fn SignInFacts() -> impl IntoView {
    view! {
        <dl class="bg-foreground/[0.03] flex flex-col rounded-lg py-1.5 text-[13px]">
            <div class=FACT>
                <LaptopIcon class=FACT_ICON />
                <dt class="sr-only">"Device"</dt>
                <dd>"Browser on a Windows computer"</dd>
            </div>
            <div class=FACT>
                <MapPinIcon class=FACT_ICON />
                <dt class="sr-only">"Place"</dt>
                <dd class="text-pretty">"Near Rotterdam, Netherlands"</dd>
            </div>
            <div class=FACT>
                <ClockIcon class=FACT_ICON />
                <dt class="sr-only">"Time"</dt>
                <dd class="tabular-nums">"Today at 03:12, your time"</dd>
            </div>
        </dl>
    }
}

fn task_glyph(index: usize, done: usize) -> AnyView {
    if index < done {
        return view! { <CheckIcon class="text-success-foreground size-4" /> }.into_any();
    }
    if index == done {
        return view! { <LoaderCircleIcon class="text-muted-foreground size-4 animate-spin" /> }
            .into_any();
    }
    view! { <span class="bg-foreground/20 size-1.5 rounded-full" /> }.into_any()
}

#[component]
fn TaskList(#[prop(into)] done: Signal<usize>) -> impl IntoView {
    let rows = (0..TASKS.len()).map(move |index| {
        let row_class = move || {
            cn(&[
                "flex items-center gap-2.5 transition-colors duration-200",
                task_tone_of(index, done.get()),
            ])
        };
        view! {
            <li class=row_class>
                <span class="flex size-4 shrink-0 items-center justify-center">
                    {move || task_glyph(index, done.get())}
                </span>
                {move || task_text_of(index, done.get())}
            </li>
        }
    });
    view! {
        <ul
            aria-live="polite"
            class="bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3 text-[13px]"
        >
            {rows.collect_view()}
        </ul>
    }
}

#[component]
pub fn AuthKit48() -> impl IntoView {
    let phase = RwSignal::new(Phase::Asking);
    let email = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let done = Signal::derive(move || done_count_of(phase.get()));
    let is_working = Signal::derive(move || done.get() < TASKS.len());
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let step_key = Signal::derive(move || step_key_of(phase.get()));
    let shown_key = Memo::new(move |_| step_key_of(phase.get()));

    Effect::new(move |_| {
        let next = next_phase_of(phase.get());
        let Some(next) = next else {
            return;
        };
        let timer = start_timeout(move || phase.set(next), TASK_MS);
        on_cleanup(move || timer.clear());
    });

    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let problem = email.with_untracked(|email| email_mismatch_of(email));
        let has_problem = problem.is_some();
        error.set(problem);
        if !has_problem {
            phase.set(Phase::Sent);
        }
    };
    let ask_again = move |_: ev::MouseEvent| {
        email.set(String::new());
        error.set(None);
        phase.set(Phase::Asking);
    };
    let recognise = move |_: ev::MouseEvent| phase.set(Phase::Recognised);
    let secure = move |_: ev::MouseEvent| phase.set(Phase::Securing(0));
    let change_email = move |value: String| {
        email.set(value);
        error.set(None);
    };
    let asking_step = move || {
        view! {
            <AuthHead title="Was this you?">
                "Someone signed in to " {EMAIL} " on a device we had not seen before."
            </AuthHead>
            <SignInFacts />
            <div class="flex flex-col gap-2">
                <Button size=ButtonSize::Lg on_click=recognise>
                    "Yes, it was me"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=secure>
                    "No, secure my account"
                </Button>
            </div>
        }
        .into_any()
    };
    let recognised_step = move || {
        view! {
            <DrawnCheck tone=DrawnCheckTone::Success class="self-center" />
            <div role="status" class="flex flex-col gap-1.5 text-center">
                <h2 class="text-lg font-semibold text-balance">"Good, nothing changes"</h2>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "We remember this device and will not ask about it again."
                </p>
            </div>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=secure>
                "Wait, it was not me"
            </Button>
        }
        .into_any()
    };
    let securing_step = move || {
        view! {
            <AuthHead title="Securing your account">
                "Then choose a new password, the old one no longer works."
            </AuthHead>
            <TaskList done=done />
            <form novalidate=true on:submit=send class="flex flex-col gap-4">
                <Field invalid=has_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Confirm your email"</FieldLabel>
                    <Input
                        attr:r#type="email"
                        attr:autocomplete="email"
                        attr:placeholder=EMAIL
                        value=email
                        on_value_change=change_email
                    />
                    <ErrorPresence error=error />
                </Field>
                <Button r#type="submit" size=ButtonSize::Lg disabled=is_working>
                    "Send me a password link"
                </Button>
            </form>
        }
        .into_any()
    };
    let sent_step = move || {
        view! {
            <DrawnCheck tone=DrawnCheckTone::Success class="self-center" />
            <div role="status" class="flex flex-col gap-1.5 text-center">
                <h2 class="text-lg font-semibold text-balance">"Your account is locked down"</h2>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "Open the link we sent to " {EMAIL}
                    " to choose a new password. It works for 30 minutes."
                </p>
            </div>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=ask_again>
                "Back to the notice"
            </Button>
        }
        .into_any()
    };
    let step = move || match shown_key.get() {
        "asking" => asking_step(),
        "recognised" => recognised_step(),
        "securing" => securing_step(),
        _ => sent_step(),
    };

    view! {
        <AuthCard footer=|| "The place comes from the network address and can be a few cities off.">
            <StepSwap step_key=step_key>{step}</StepSwap>
        </AuthCard>
    }
}
