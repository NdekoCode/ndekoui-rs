use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FingerprintIcon, Icon, IconProps, LockIcon, MonitorSmartphoneIcon};

use crate::components::auth_kit_06::parts::done_step::DoneStep;
use crate::components::auth_kit_06::parts::step_action::StepAction;
use crate::components::auth_kit_06::parts::timing::use_after;
use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap};
use crate::components::button::{Button, ButtonSize};
use crate::components::status_orb::{StatusOrb, StatusOrbTone};

const DEVICE_MS: u64 = 3200;

const FACT_TILE: &str = "bg-foreground/[0.05] text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-md [&>svg]:size-4";

const RING: &str =
    "border-primary/40 absolute inset-0 animate-ping rounded-full border motion-reduce:hidden";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Intro,
    Waiting,
    Created,
    Failed,
}

struct Fact {
    icon: Icon,
    title: &'static str,
    detail: &'static str,
}

const FACTS: [Fact; 3] = [
    Fact {
        icon: FingerprintIcon,
        title: "Unlock like your phone",
        detail: "Your face, your fingerprint or the screen lock.",
    },
    Fact {
        icon: LockIcon,
        title: "Nothing to type or leak",
        detail: "The key stays on your device. We keep only its public half.",
    },
    Fact {
        icon: MonitorSmartphoneIcon,
        title: "Follows your devices",
        detail: "Your password manager can carry it to the next one.",
    },
];

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Intro => "intro",
        Step::Waiting => "waiting",
        Step::Created => "created",
        Step::Failed => "failed",
    }
}

#[component]
fn FactRow(index: usize) -> Element {
    let fact = &FACTS[index];
    let glyph = (fact.icon)(IconProps::default());
    rsx! {
        li { class: "flex items-start gap-3",
            span { "aria-hidden": "true", class: FACT_TILE, {glyph} }
            span { class: "flex min-w-0 flex-col",
                span { class: "text-[13px] font-medium", "{fact.title}" }
                span { class: "text-muted-foreground text-xs text-pretty", "{fact.detail}" }
            }
        }
    }
}

#[component]
pub fn AuthKit06() -> Element {
    let mut step = use_signal(|| Step::Intro);
    use_after(
        move || step() == Step::Waiting,
        DEVICE_MS,
        move || step.set(Step::Created),
    );
    let ask_device = move |_: MouseEvent| step.set(Step::Waiting);
    let cancel = move |_: ()| step.set(Step::Failed);
    let go_back = move |_: ()| step.set(Step::Intro);

    let current = step();
    let shown_step = match current {
        Step::Intro => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        FingerprintIcon {}
                    }
                },
                title: "Sign in without a password",
                "A passkey replaces it on this device."
            }
            ul { class: "flex flex-col gap-4",
                for index in 0..FACTS.len() {
                    FactRow { key: "{index}", index }
                }
            }
            Button {
                r#type: "button",
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: ask_device,
                "Create a passkey"
            }
        },
        Step::Waiting => rsx! {
            div { role: "status",
                AuthHead {
                    mark: rsx! {
                        span { class: "relative flex size-14 items-center justify-center",
                            span { "aria-hidden": "true", class: RING }
                            FingerprintIcon { class: "text-primary-ink size-8" }
                        }
                    },
                    title: "Waiting for your device",
                    "Follow the prompt from your browser, then unlock as usual."
                }
            }
            StepAction { on_action: cancel, "Cancel" }
        },
        Step::Created => rsx! {
            DoneStep {
                title: "Passkey created",
                action: "Create another passkey",
                on_action: go_back,
                "Next time, choose your account and unlock this device."
            }
        },
        Step::Failed => rsx! {
            div { role: "alert",
                AuthHead {
                    mark: rsx! {
                        StatusOrb { tone: StatusOrbTone::Error }
                    },
                    title: "No passkey was created",
                    "The prompt was closed before it finished. Nothing changed on your account."
                }
            }
            div { class: "flex flex-col gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Lg,
                    class: "w-full",
                    onclick: ask_device,
                    "Try again"
                }
                StepAction { is_quiet: true, on_action: go_back, "Not now" }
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
