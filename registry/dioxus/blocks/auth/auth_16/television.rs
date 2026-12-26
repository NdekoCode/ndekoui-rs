use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlayIcon, RefreshCwIcon};

use crate::components::ui::auth_card::{StepSwap, clock_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::qr_code::QrCode;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::wash::{Wash, WashShape};

use super::data::{FILMS, LINK_PAGE, PERSON, PRODUCT_NAME, Screen, code_at};

const SET: &str = "bg-foreground/[0.08] hairline-ring ring-foreground/15 rounded-2xl p-2";

const PANEL: &str = "bg-background relative isolate flex min-h-[25rem] flex-col justify-center overflow-hidden rounded-lg p-6 sm:p-10";

#[component]
fn WaitingScreen(code: &'static str, seconds: u32, on_new_code: EventHandler<()>) -> Element {
    let clock = clock_of(seconds);
    rsx! {
        div { class: "flex flex-col items-center gap-8 sm:flex-row sm:justify-between",
            div { class: "flex min-w-0 flex-col gap-5 text-center sm:text-left",
                p { class: "text-xl font-semibold text-balance", "Sign in with your phone" }
                p { class: "text-muted-foreground text-sm text-pretty",
                    "Scan the square, or open "
                    span { class: "text-foreground font-medium", "{LINK_PAGE}" }
                    " and type"
                }
                p { class: "text-3xl font-semibold tabular-nums sm:text-4xl", "{code}" }
                div { class: "flex flex-wrap items-center justify-center gap-3 sm:justify-start",
                    p { class: "text-muted-foreground text-xs tabular-nums", "Changes in {clock}" }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_new_code.call(()),
                        RefreshCwIcon {}
                        "New code"
                    }
                }
            }
            QrCode { value: "https://{LINK_PAGE}?code={code}", label: "Sign-in code {code}" }
        }
    }
}

#[component]
fn StoppedScreen(is_denied: bool, on_new_code: EventHandler<()>) -> Element {
    let tone = match is_denied {
        true => StatusOrbTone::Error,
        false => StatusOrbTone::Warning,
    };
    let title = match is_denied {
        true => "This television was refused",
        false => "The code has expired",
    };
    let line = match is_denied {
        true => "Someone said no on the phone. Nobody was signed in.",
        false => "Codes last a short while so nobody else can use yours.",
    };
    rsx! {
        div { class: "flex flex-col items-center gap-4 text-center",
            StatusOrb { tone }
            p { class: "text-xl font-semibold text-balance", "{title}" }
            p { class: "text-muted-foreground text-sm text-pretty", "{line}" }
            Button { size: ButtonSize::Lg, onclick: move |_| on_new_code.call(()), "Show a new code" }
        }
    }
}

#[component]
fn HomeScreen(on_sign_out: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex flex-wrap items-center gap-3",
                Avatar { seed: PERSON, class: "size-10" }
                p { class: "min-w-0 flex-1 truncate text-lg font-semibold", "Good evening, {PERSON}" }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_sign_out.call(()),
                    "Sign out"
                }
            }
            div { class: "grid grid-cols-2 gap-3 sm:grid-cols-4",
                for (name , color) in FILMS {
                    div { key: "{name}", class: "flex min-w-0 flex-col gap-2",
                        span {
                            "aria-hidden": "true",
                            class: "flex aspect-[3/4] items-center justify-center rounded-lg text-white",
                            style: "background:{color}",
                            PlayIcon { class: "size-6 opacity-80" }
                        }
                        p { class: "truncate text-xs font-medium", "{name}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Television(
    screen: Screen,
    turn: usize,
    seconds: u32,
    on_new_code: EventHandler<()>,
) -> Element {
    let shown_screen = match screen {
        Screen::Waiting => rsx! {
            WaitingScreen { code: code_at(turn), seconds, on_new_code }
        },
        Screen::Expired => rsx! {
            StoppedScreen { is_denied: false, on_new_code }
        },
        Screen::Denied => rsx! {
            StoppedScreen { is_denied: true, on_new_code }
        },
        Screen::SignedIn => rsx! {
            HomeScreen { on_sign_out: on_new_code }
        },
    };
    rsx! {
        section { aria_label: "{PRODUCT_NAME} on the television", class: "w-full",
            div { class: SET,
                div { class: PANEL,
                    Wash { shape: WashShape::Cover }
                    StepSwap { step_key: screen.key(), {shown_screen} }
                }
            }
            div { "aria-hidden": "true", class: "mx-auto flex w-1/3 justify-between",
                span { class: "bg-foreground/20 h-4 w-1.5 rounded-b-full" }
                span { class: "bg-foreground/20 h-4 w-1.5 rounded-b-full" }
            }
        }
    }
}
