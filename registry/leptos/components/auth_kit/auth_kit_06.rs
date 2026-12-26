use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{FingerprintIcon, Icon, IconProps, LockIcon, MonitorSmartphoneIcon};

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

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
fn FactRow(index: usize) -> impl IntoView {
    let fact = &FACTS[index];
    let glyph = (fact.icon)(IconProps::builder().build());
    view! {
        <li class="flex items-start gap-3">
            <span aria-hidden="true" class=FACT_TILE>
                {glyph}
            </span>
            <span class="flex min-w-0 flex-col">
                <span class="text-[13px] font-medium">{fact.title}</span>
                <span class="text-muted-foreground text-xs text-pretty">{fact.detail}</span>
            </span>
        </li>
    }
}

#[component]
pub fn AuthKit06() -> impl IntoView {
    let step = RwSignal::new(Step::Intro);
    use_after(
        move || step.get() == Step::Waiting,
        DEVICE_MS,
        move || step.set(Step::Created),
    );
    let ask_device = move |_: ev::MouseEvent| step.set(Step::Waiting);
    let cancel = move |_: ()| step.set(Step::Failed);
    let go_back = move |_: ()| step.set(Step::Intro);

    let intro_step = move || {
        let facts = (0..FACTS.len()).map(|index| view! { <FactRow index=index /> });
        view! {
            <AuthHead
                mark=|| view! { <AuthMark><FingerprintIcon /></AuthMark> }
                title="Sign in without a password"
            >
                "A passkey replaces it on this device."
            </AuthHead>
            <ul class="flex flex-col gap-4">{facts.collect_view()}</ul>
            <Button r#type="button" size=ButtonSize::Lg class="w-full" on_click=ask_device>
                "Create a passkey"
            </Button>
        }
        .into_any()
    };
    let waiting_step = move || {
        let mark = || {
            view! {
                <span class="relative flex size-14 items-center justify-center">
                    <span aria-hidden="true" class=RING></span>
                    <FingerprintIcon class="text-primary-ink size-8" />
                </span>
            }
        };
        view! {
            <div role="status">
                <AuthHead mark=mark title="Waiting for your device">
                    "Follow the prompt from your browser, then unlock as usual."
                </AuthHead>
            </div>
            <StepAction on_action=cancel>"Cancel"</StepAction>
        }
        .into_any()
    };
    let created_step = move || {
        view! {
            <DoneStep
                title="Passkey created"
                action="Create another passkey"
                on_action=go_back
            >
                "Next time, choose your account and unlock this device."
            </DoneStep>
        }
        .into_any()
    };
    let failed_step = move || {
        view! {
            <div role="alert">
                <AuthHead
                    mark=|| view! { <StatusOrb tone=StatusOrbTone::Error /> }
                    title="No passkey was created"
                >
                    "The prompt was closed before it finished. Nothing changed on your account."
                </AuthHead>
            </div>
            <div class="flex flex-col gap-2">
                <Button r#type="button" size=ButtonSize::Lg class="w-full" on_click=ask_device>
                    "Try again"
                </Button>
                <StepAction is_quiet=true on_action=go_back>
                    "Not now"
                </StepAction>
            </div>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::Intro => intro_step(),
        Step::Waiting => waiting_step(),
        Step::Created => created_step(),
        Step::Failed => failed_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
