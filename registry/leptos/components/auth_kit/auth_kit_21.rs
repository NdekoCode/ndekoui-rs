use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ChevronRightIcon, Icon, IconProps, KeyIcon, LockIcon, MailIcon, UserShieldIcon,
};

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::auth_card::{
    AuthCard, AuthHead, StepSwap, SubmitButton, clock_of, use_countdown,
};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const LOCK_SECONDS: u32 = 45;

const WORK_MS: u64 = 900;

const TRIES: usize = 3;

const PREVIEW_PASSWORD: &str = "Harbour-lane-42";

const WAY_OUT: &str = "hover:bg-foreground/5 flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-start transition-colors duration-150";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WayOut {
    Link,
    Reset,
    Admin,
}

const WAYS_OUT: [WayOut; 3] = [WayOut::Link, WayOut::Reset, WayOut::Admin];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Locked,
    Password,
    Sent(WayOut),
    Done,
}

impl WayOut {
    fn icon(self) -> Icon {
        match self {
            WayOut::Link => MailIcon,
            WayOut::Reset => KeyIcon,
            WayOut::Admin => UserShieldIcon,
        }
    }

    fn title(self) -> &'static str {
        match self {
            WayOut::Link => "Email me an unlock link",
            WayOut::Reset => "Choose a new password",
            WayOut::Admin => "Ask an administrator",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            WayOut::Link => "Opens the account right away",
            WayOut::Reset => "If you forgot the old one",
            WayOut::Admin => "They can unlock it from their side",
        }
    }

    fn sent_line(self) -> &'static str {
        match self {
            WayOut::Link => "Open the email we just sent. The lock ends as soon as you do.",
            WayOut::Reset => "Follow the email we just sent to choose a new password.",
            WayOut::Admin => "Your administrators have your request. You hear back by email.",
        }
    }
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Locked => "locked",
        Step::Password => "password",
        Step::Sent(_) => "sent",
        Step::Done => "done",
    }
}

fn tries_line_of(tries: usize) -> String {
    if tries == 1 {
        return "Wrong password. One try left before the next lock".to_string();
    }
    format!("Wrong password. {tries} tries left")
}

#[component]
fn WayOutRow(way: WayOut, on_pick: Callback<WayOut>) -> impl IntoView {
    let glyph_class = "text-muted-foreground size-4 shrink-0";
    let glyph = way.icon()(IconProps::builder().class(glyph_class).build());
    view! {
        <li>
            <button
                type="button"
                class=cn(&[WAY_OUT, FOCUS_RING])
                on:click=move |_| on_pick.run(way)
            >
                {glyph}
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="text-[13px] font-medium">{way.title()}</span>
                    <span class="text-muted-foreground text-xs">{way.detail()}</span>
                </span>
                <ChevronRightIcon class="text-muted-foreground size-4 shrink-0" />
            </button>
        </li>
    }
}

#[component]
pub fn AuthKit21() -> impl IntoView {
    let step = RwSignal::new(Step::Locked);
    let seconds = use_countdown();
    let has_started = RwSignal::new(false);
    let tries = RwSignal::new(TRIES);
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let is_checking = RwSignal::new(false);

    let lock = move || {
        seconds.set(LOCK_SECONDS);
        tries.set(TRIES);
        password.set(String::new());
        error.set(None);
        step.set(Step::Locked);
    };
    Effect::new(move |_| {
        lock();
        has_started.set(true);
    });
    Effect::new(move |_| {
        let is_locked = step.get() == Step::Locked;
        let is_over = seconds.get() == 0;
        let has_run_out = is_over && has_started.get_untracked();
        if is_locked && has_run_out {
            step.set(Step::Password);
        }
    });
    let check = move || {
        is_checking.set(false);
        let is_right = password.with_untracked(|text| text == PREVIEW_PASSWORD);
        if is_right {
            step.set(Step::Done);
            return;
        }
        let left = tries.get_untracked() - 1;
        if left == 0 {
            lock();
            return;
        }
        tries.set(left);
        error.set(Some(tries_line_of(left)));
    };
    use_after(move || is_checking.get(), WORK_MS, check);

    let change_password = move |text: String| {
        password.set(text);
        error.set(None);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let has_password = password.with_untracked(|text| !text.is_empty());
        if !has_password {
            error.set(Some("Enter your password".to_string()));
            return;
        }
        is_checking.set(true);
    };
    let pick = Callback::new(move |way: WayOut| step.set(Step::Sent(way)));
    let go_back = move |_: ()| step.set(Step::Locked);

    let locked_step = move || {
        let ways = WAYS_OUT
            .into_iter()
            .map(|way| view! { <WayOutRow way=way on_pick=pick /> });
        view! {
            <AuthHead
                mark=|| {
                    view! {
                        <StatusOrb tone=StatusOrbTone::Warning glyph=|| view! { <LockIcon /> } />
                    }
                }
                title="Too many tries"
            >
                "We locked the account for a moment. Your work is safe and nobody got in."
            </AuthHead>
            <div class="bg-foreground/[0.03] flex flex-col items-center rounded-lg px-4 py-4">
                <span class="text-muted-foreground text-xs">"You can try again in"</span>
                <span role="timer" class="text-3xl font-semibold tracking-tight tabular-nums">
                    {move || clock_of(seconds.get())}
                </span>
            </div>
            <div class="flex flex-col gap-1">
                <h3 class="text-muted-foreground text-xs font-medium">"Or do not wait"</h3>
                <ul class="-mx-3 flex flex-col">{ways.collect_view()}</ul>
            </div>
        }
        .into_any()
    };
    let password_step = move || {
        view! {
            <AuthHead title="You can try again">"Three tries before the next lock."</AuthHead>
            <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                <PasswordField
                    label="Password"
                    value=password
                    error=error
                    autocomplete="current-password"
                    read_only=is_checking
                    on_value_change=change_password
                />
                <SubmitButton label="Sign in" working_label="Checking" is_working=is_checking />
            </form>
            <PreviewNote text="The password this preview accepts is" secret=PREVIEW_PASSWORD />
        }
        .into_any()
    };
    let sent_step = move |way: WayOut| {
        view! {
            <div role="status">
                <AuthHead
                    mark=|| view! { <StatusOrb tone=StatusOrbTone::Info /> }
                    title="Request sent"
                >
                    {way.sent_line()}
                </AuthHead>
            </div>
            <StepAction on_action=go_back>"Back to the countdown"</StepAction>
        }
        .into_any()
    };
    let done_step = move || {
        view! {
            <DoneStep
                title="Unlocked, welcome back"
                action="Lock it again"
                on_action=move |_: ()| lock()
            >
                "We emailed you about the failed tries, in case they were not yours."
            </DoneStep>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::Locked => locked_step(),
        Step::Password => password_step(),
        Step::Sent(way) => sent_step(way),
        Step::Done => done_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
