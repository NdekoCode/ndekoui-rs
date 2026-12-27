use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BoxIcon, XIcon};

use crate::components::auth_kit_07::parts::account_chip::AccountChip;
use crate::components::auth_kit_07::parts::timing::use_after;
use crate::components::animated_size::AnimatedSize;
use crate::components::auth_card::{StepSwap, SubmitButton};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::skeleton::Skeleton;
use crate::components::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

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
fn PageLines() -> Element {
    rsx! {
        div { "aria-hidden": "true", class: "flex flex-1 flex-col gap-3 p-4 sm:p-6",
            Skeleton { class: "h-6 w-2/5 animate-none" }
            Skeleton { class: "h-3 w-3/5 animate-none" }
            Skeleton { class: "h-3 w-1/2 animate-none" }
            Skeleton { class: "mt-3 h-40 w-full animate-none rounded-lg" }
        }
    }
}

#[component]
pub fn AuthKit07() -> Element {
    let mut state = use_signal(|| PromptState::Offered);
    let mut is_settled = use_signal(|| false);
    let current = state();
    let is_signed_in = current == PromptState::SignedIn;
    let is_working = current == PromptState::Working;
    let is_shown = is_open(current, is_settled());
    let is_hidden = !is_shown;

    use_after(
        move || state() == PromptState::Working,
        WORK_MS,
        move || state.set(PromptState::SignedIn),
    );
    use_after(
        move || state() == PromptState::SignedIn,
        LEAVE_MS,
        move || is_settled.set(true),
    );

    let submit = move |event: FormEvent| {
        event.prevent_default();
        state.set(PromptState::Working);
    };
    let offer = move |_: MouseEvent| {
        is_settled.set(false);
        state.set(PromptState::Offered);
    };
    let close = move |_: MouseEvent| {
        let is_welcoming = *state.peek() == PromptState::SignedIn;
        if is_welcoming {
            is_settled.set(true);
            return;
        }
        state.set(PromptState::Closed);
    };

    let shown_step = match is_signed_in {
        true => rsx! {
            div { role: "status", class: "flex items-center gap-3 py-1",
                StatusOrb { tone: StatusOrbTone::Success, size: StatusOrbSize::Sm }
                p { class: "text-[13px] font-medium", "Welcome back, Imani" }
            }
        },
        false => rsx! {
            form { onsubmit: submit, class: "flex flex-col gap-3",
                AccountChip { name: "Imani Keza", email: EMAIL }
                SubmitButton {
                    label: "Continue as Imani",
                    working_label: "Signing in",
                    is_working,
                }
                p { class: "text-muted-foreground text-xs text-pretty",
                    "Halden receives your name, email and picture."
                }
            }
        },
    };

    rsx! {
        div { class: STAGE,
            header { class: "border-border flex h-14 shrink-0 items-center justify-between gap-3 border-b px-4",
                span { class: "flex items-center gap-2 text-sm font-semibold",
                    BoxIcon { class: "size-4" }
                    "Halden"
                }
                if is_signed_in {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        class: "gap-2 px-2",
                        onclick: offer,
                        Avatar { seed: EMAIL, class: "size-6" }
                        "Sign out"
                    }
                } else {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        disabled: is_shown,
                        onclick: offer,
                        "Sign in"
                    }
                }
            }
            PageLines {}
            section {
                "aria-label": "Quick sign in",
                "inert": is_hidden.then_some(true),
                class: prompt_class_of(is_shown),
                div { class: "mb-3 flex items-center justify-between gap-3",
                    h2 { class: "text-[13px] font-medium", "Use your saved account" }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Close quick sign in",
                        onclick: close,
                        XIcon {}
                    }
                }
                AnimatedSize { content_class: "relative",
                    StepSwap { step_key: key_of(current), {shown_step} }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
