use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ClockIcon, MailIcon, MailOpenIcon};

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const LINK_SECONDS: u32 = 90;

const EMAIL: &str = "amara.diallo@halden.example";

const MESSAGE: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-start transition-colors duration-150";

#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkState {
    Waiting,
    Opened,
    Expired,
}

fn key_of(state: LinkState) -> &'static str {
    match state {
        LinkState::Waiting => "waiting",
        LinkState::Opened => "opened",
        LinkState::Expired => "expired",
    }
}

#[component]
pub fn AuthKit05() -> impl IntoView {
    let state = RwSignal::new(LinkState::Waiting);
    let has_started = RwSignal::new(false);
    let seconds = use_countdown();

    Effect::new(move |_| {
        seconds.set(LINK_SECONDS);
        has_started.set(true);
    });
    Effect::new(move |_| {
        let is_waiting = state.get() == LinkState::Waiting;
        let is_over = seconds.get() == 0;
        let has_run_out = is_over && has_started.get_untracked();
        if is_waiting && has_run_out {
            state.set(LinkState::Expired);
        }
    });

    let send_link = move |_: ()| {
        seconds.set(LINK_SECONDS);
        state.set(LinkState::Waiting);
    };
    let expire = move |_: ()| state.set(LinkState::Expired);

    let waiting_step = move || {
        view! {
            <AuthHead
                mark=|| {
                    view! {
                        <StatusOrb tone=StatusOrbTone::Info glyph=|| view! { <MailIcon /> } />
                    }
                }
                title="Open the link we sent"
            >
                "It went to "
                <span class="text-foreground [overflow-wrap:anywhere]">{EMAIL}</span>
                ". Keep this page open, it signs you in by itself."
            </AuthHead>
            <div class="flex flex-col gap-2">
                <button
                    type="button"
                    class=cn(&[MESSAGE, FOCUS_RING])
                    on:click=move |_| state.set(LinkState::Opened)
                >
                    <span aria-hidden="true" class="bg-primary size-2 shrink-0 rounded-full"></span>
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="truncate text-[13px] font-medium">"Sign in to Halden"</span>
                        <span class="text-muted-foreground truncate text-xs">
                            "Preview inbox, open this message"
                        </span>
                    </span>
                    <MailOpenIcon class="text-muted-foreground size-4 shrink-0" />
                </button>
                <p class="text-muted-foreground flex items-center justify-center gap-1.5 pt-1 text-xs">
                    <ClockIcon class="size-3.5" />
                    <span>
                        "The link works for "
                        <span class="text-foreground tabular-nums">
                            {move || clock_of(seconds.get())}
                        </span>
                    </span>
                </p>
            </div>
            <StepAction is_quiet=true on_action=expire>
                "See the expired link"
            </StepAction>
        }
        .into_any()
    };
    let opened_step = move || {
        view! {
            <DoneStep
                title="Link opened, you are in"
                action="Send another link"
                on_action=send_link
            >
                "This page noticed it. The link cannot be used twice."
            </DoneStep>
        }
        .into_any()
    };
    let expired_step = move || {
        view! {
            <div role="status">
                <AuthHead
                    mark=|| view! { <StatusOrb tone=StatusOrbTone::Warning /> }
                    title="That link has expired"
                >
                    "Links stop working after a short while, so an old email cannot open your account."
                </AuthHead>
            </div>
            <Button
                r#type="button"
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| send_link(())
            >
                "Send a new link"
            </Button>
        }
        .into_any()
    };
    let shown_step = move || match state.get() {
        LinkState::Waiting => waiting_step(),
        LinkState::Opened => opened_step(),
        LinkState::Expired => expired_step(),
    };
    let step_key = Signal::derive(move || key_of(state.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
