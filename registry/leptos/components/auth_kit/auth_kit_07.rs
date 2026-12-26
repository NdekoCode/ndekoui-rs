use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BoxIcon, XIcon};

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::skeleton::Skeleton;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

const WORK_MS: u64 = 1200;

const LEAVE_MS: u64 = 1800;

const EMAIL: &str = "imani.keza@fernhollow.example";

const STAGE: &str = "bg-background hairline-ring ring-border relative flex h-[28rem] w-full min-w-0 max-w-4xl flex-col overflow-hidden rounded-xl";

const PROMPT: &str = "bg-popover hairline-ring ring-border absolute inset-x-3 bottom-3 rounded-xl p-4 shadow-[0_12px_32px_-8px_rgb(0_0_0/0.2)] transition-[opacity,translate] duration-200 ease-(--ease-out-strong) motion-reduce:transition-opacity sm:inset-x-auto sm:top-16 sm:right-4 sm:bottom-auto sm:w-80";

const PROMPT_SHUT: &str =
    "pointer-events-none translate-y-2 opacity-0 motion-reduce:translate-y-0 sm:-translate-y-2";

#[derive(Clone, Copy, PartialEq, Eq)]
enum PromptState {
    Offered,
    Working,
    SignedIn,
    Closed,
}

fn is_open(state: PromptState, is_settled: bool) -> bool {
    match state {
        PromptState::Offered | PromptState::Working => true,
        PromptState::SignedIn => !is_settled,
        PromptState::Closed => false,
    }
}

fn prompt_class_of(is_shown: bool) -> String {
    if is_shown {
        return PROMPT.to_string();
    }
    cn(&[PROMPT, PROMPT_SHUT])
}

fn key_of(state: PromptState) -> &'static str {
    match state {
        PromptState::SignedIn => "signed-in",
        _ => "offer",
    }
}

#[component]
fn PageLines() -> impl IntoView {
    view! {
        <div aria-hidden="true" class="flex flex-1 flex-col gap-3 p-4 sm:p-6">
            <Skeleton class="h-6 w-2/5 animate-none" />
            <Skeleton class="h-3 w-3/5 animate-none" />
            <Skeleton class="h-3 w-1/2 animate-none" />
            <Skeleton class="mt-3 h-40 w-full animate-none rounded-lg" />
        </div>
    }
}

#[component]
pub fn AuthKit07() -> impl IntoView {
    let state = RwSignal::new(PromptState::Offered);
    let is_settled = RwSignal::new(false);
    let is_signed_in = Memo::new(move |_| state.get() == PromptState::SignedIn);
    let is_working = Memo::new(move |_| state.get() == PromptState::Working);
    let is_shown = Memo::new(move |_| is_open(state.get(), is_settled.get()));

    use_after(
        move || state.get() == PromptState::Working,
        WORK_MS,
        move || state.set(PromptState::SignedIn),
    );
    use_after(
        move || state.get() == PromptState::SignedIn,
        LEAVE_MS,
        move || is_settled.set(true),
    );

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        state.set(PromptState::Working);
    };
    let offer = move |_: ev::MouseEvent| {
        is_settled.set(false);
        state.set(PromptState::Offered);
    };
    let close = move |_: ev::MouseEvent| {
        let is_welcoming = state.get_untracked() == PromptState::SignedIn;
        if is_welcoming {
            is_settled.set(true);
            return;
        }
        state.set(PromptState::Closed);
    };

    let signed_in_step = move || {
        view! {
            <div role="status" class="flex items-center gap-3 py-1">
                <StatusOrb tone=StatusOrbTone::Success size=StatusOrbSize::Sm />
                <p class="text-[13px] font-medium">"Welcome back, Imani"</p>
            </div>
        }
        .into_any()
    };
    let offer_step = move || {
        view! {
            <form on:submit=submit class="flex flex-col gap-3">
                <AccountChip name="Imani Keza" email=EMAIL />
                <SubmitButton
                    label="Continue as Imani"
                    working_label="Signing in"
                    is_working=is_working
                />
                <p class="text-muted-foreground text-xs text-pretty">
                    "Halden receives your name, email and picture."
                </p>
            </form>
        }
        .into_any()
    };
    let shown_step = move || match is_signed_in.get() {
        true => signed_in_step(),
        false => offer_step(),
    };
    let step_key = Signal::derive(move || key_of(state.get()));
    let header_action = move || {
        if is_signed_in.get() {
            return view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    class="gap-2 px-2"
                    on_click=offer
                >
                    <Avatar seed=EMAIL class="size-6" />
                    "Sign out"
                </Button>
            }
            .into_any();
        }
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                disabled=is_shown
                on_click=offer
            >
                "Sign in"
            </Button>
        }
        .into_any()
    };

    view! {
        <div class=STAGE>
            <header class="border-border flex h-14 shrink-0 items-center justify-between gap-3 border-b px-4">
                <span class="flex items-center gap-2 text-sm font-semibold">
                    <BoxIcon class="size-4" />
                    "Halden"
                </span>
                {header_action}
            </header>
            <PageLines />
            <section
                aria-label="Quick sign in"
                inert=move || !is_shown.get()
                class=move || prompt_class_of(is_shown.get())
            >
                <div class="mb-3 flex items-center justify-between gap-3">
                    <h2 class="text-[13px] font-medium">"Use your saved account"</h2>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Close quick sign in"
                        on_click=close
                    >
                        <XIcon />
                    </Button>
                </div>
                <AnimatedSize content_class="relative">
                    <StepSwap step_key=step_key>{shown_step}</StepSwap>
                </AnimatedSize>
            </section>
        </div>
    }
}
