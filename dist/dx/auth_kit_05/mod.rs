use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ClockIcon, MailIcon, MailOpenIcon};

use crate::components::auth_kit_05::parts::done_step::DoneStep;
use crate::components::auth_kit_05::parts::step_action::StepAction;
use crate::components::recipes::FOCUS_RING;
use crate::components::auth_card::{AuthCard, AuthHead, StepSwap, clock_of, use_countdown};
use crate::components::button::{Button, ButtonSize};
use crate::components::status_orb::{StatusOrb, StatusOrbTone};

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
pub fn AuthKit05() -> Element {
    let mut state = use_signal(|| LinkState::Waiting);
    let mut has_started = use_signal(|| false);
    let mut seconds = use_countdown();

    use_effect(move || {
        seconds.set(LINK_SECONDS);
        has_started.set(true);
    });
    use_effect(move || {
        let is_waiting = state() == LinkState::Waiting;
        let is_over = seconds() == 0;
        let has_run_out = is_over && *has_started.peek();
        if is_waiting && has_run_out {
            state.set(LinkState::Expired);
        }
    });

    let send_link = move |_: ()| {
        seconds.set(LINK_SECONDS);
        state.set(LinkState::Waiting);
    };
    let open_link = move |_: MouseEvent| state.set(LinkState::Opened);
    let expire = move |_: ()| state.set(LinkState::Expired);

    let current = state();
    let clock = clock_of(seconds());
    let shown_step = match current {
        LinkState::Waiting => rsx! {
            AuthHead {
                mark: rsx! {
                    StatusOrb {
                        tone: StatusOrbTone::Info,
                        glyph: rsx! {
                            MailIcon {}
                        },
                    }
                },
                title: "Open the link we sent",
                "It went to "
                span { class: "text-foreground [overflow-wrap:anywhere]", "{EMAIL}" }
                ". Keep this page open, it signs you in by itself."
            }
            div { class: "flex flex-col gap-2",
                button {
                    r#type: "button",
                    class: cn(&[MESSAGE, FOCUS_RING]),
                    onclick: open_link,
                    span { "aria-hidden": "true", class: "bg-primary size-2 shrink-0 rounded-full" }
                    span { class: "flex min-w-0 flex-1 flex-col",
                        span { class: "truncate text-[13px] font-medium", "Sign in to Halden" }
                        span { class: "text-muted-foreground truncate text-xs",
                            "Preview inbox, open this message"
                        }
                    }
                    MailOpenIcon { class: "text-muted-foreground size-4 shrink-0" }
                }
                p { class: "text-muted-foreground flex items-center justify-center gap-1.5 pt-1 text-xs",
                    ClockIcon { class: "size-3.5" }
                    span {
                        "The link works for "
                        span { class: "text-foreground tabular-nums", "{clock}" }
                    }
                }
            }
            StepAction { is_quiet: true, on_action: expire, "See the expired link" }
        },
        LinkState::Opened => rsx! {
            DoneStep {
                title: "Link opened, you are in",
                action: "Send another link",
                on_action: send_link,
                "This page noticed it. The link cannot be used twice."
            }
        },
        LinkState::Expired => rsx! {
            div { role: "status",
                AuthHead {
                    mark: rsx! {
                        StatusOrb { tone: StatusOrbTone::Warning }
                    },
                    title: "That link has expired",
                    "Links stop working after a short while, so an old email cannot open your account."
                }
            }
            Button {
                r#type: "button",
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| {
                    seconds.set(LINK_SECONDS);
                    state.set(LinkState::Waiting);
                },
                "Send a new link"
            }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(current), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
