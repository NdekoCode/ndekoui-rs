use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{EyeIcon, LogInIcon, PlusIcon};

use crate::components::auth_kit_42::parts::account_kit::{ENTER, PANEL_FOOT, ROW, RowText};
use crate::components::use_timeouts::use_timeouts;
use crate::components::auth_card::{clock_of, use_countdown};
use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};

const START_MS: u64 = 1000;

const SESSION_SECONDS: u32 = 30 * 60;

const EXTENSION_SECONDS: u32 = 10 * 60;

const LONGEST_SECONDS: u32 = 60 * 60;

const NEARLY_OVER: u32 = 2 * 60;

const PERSON: &str = "Priya Sandhill";

const SHELL: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-3xl flex-col overflow-hidden rounded-xl text-[13px]";

const BANNER: &str = "flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-2.5 transition-colors duration-200";

const PROJECTS: [(&str, &str); 3] = [
    ("Spring catalogue", "Edited by Priya yesterday"),
    (
        "Packaging for the tea range",
        "Edited by Priya on 18 December",
    ),
    ("Shop window, January", "Shared with 4 people"),
];

fn banner_tone_of(seconds: u32) -> &'static str {
    if seconds == 0 {
        return "bg-foreground/[0.04]";
    }
    if seconds <= NEARLY_OVER {
        return "bg-destructive/10";
    }
    "bg-warning/15"
}

fn extended(seconds: u32) -> u32 {
    let longer = seconds + EXTENSION_SECONDS;
    longer.min(LONGEST_SECONDS)
}

fn announcement_of(seconds: u32) -> &'static str {
    match seconds {
        0 => "The session has ended",
        NEARLY_OVER => "Two minutes left",
        _ => "",
    }
}

fn morph_of(is_starting: bool) -> MorphState {
    if is_starting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn start_labels() -> MorphLabels {
    MorphLabels::new("View as Priya", "Opening", "Open")
}

#[component]
fn PageAsPerson() -> Element {
    rsx! {
        div { class: cn(&["flex flex-col gap-3 p-4 sm:p-6", ENTER]),
            div { class: "flex items-center gap-2.5",
                Avatar { seed: PERSON, class: "size-7" }
                h2 { class: "text-sm font-medium", "Projects of {PERSON}" }
            }
            ul { class: "bg-card hairline-ring ring-border hairline-divide-y divide-border flex flex-col rounded-xl",
                for (title, line) in PROJECTS {
                    li { key: "{title}", class: ROW,
                        RowText { title, line }
                        Badge { variant: BadgeVariant::Secondary, "Read only" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AuthKit42() -> Element {
    let mut seconds = use_countdown();
    use_hook(move || seconds.set(SESSION_SECONDS));
    let mut is_starting = use_signal(|| false);
    let timeouts = use_timeouts();
    let left = seconds();
    let is_viewing = left > 0;
    let is_longest = left > LONGEST_SECONDS - EXTENSION_SECONDS;
    let start = move |_: MouseEvent| {
        is_starting.set(true);
        let finish = move || {
            is_starting.set(false);
            seconds.set(SESSION_SECONDS);
        };
        timeouts.schedule(finish, START_MS);
    };
    let extend = move |_: MouseEvent| {
        let current = *seconds.peek();
        seconds.set(extended(current));
    };

    rsx! {
        section { "aria-label": "Viewing as another member", class: SHELL,
            LiveRegion { message: announcement_of(left) }
            div { class: cn(&[BANNER, banner_tone_of(left)]),
                if is_viewing {
                    p { class: "flex min-w-0 flex-1 basis-56 items-center gap-2",
                        EyeIcon { class: "size-4 shrink-0" }
                        span { class: "min-w-0 text-pretty",
                            "You see Halden as "
                            span { class: "font-medium", "{PERSON}" }
                        }
                    }
                    div { class: "flex items-center gap-1.5",
                        span { role: "timer", class: "me-1 font-medium tabular-nums", "{clock_of(left)} left" }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            disabled: is_longest,
                            onclick: extend,
                            PlusIcon { class: "size-3.5" }
                            "10 minutes"
                        }
                        Button {
                            size: ButtonSize::Sm,
                            class: "rounded-md",
                            onclick: move |_| seconds.set(0),
                            "Stop"
                        }
                    }
                } else {
                    p { class: "text-muted-foreground text-pretty", "You are back in your own account" }
                }
            }
            if is_viewing {
                PageAsPerson {}
            } else {
                div { class: cn(&["flex flex-col items-start gap-4 p-4 sm:p-6", ENTER]),
                    div { class: "flex items-center gap-3",
                        Avatar { seed: PERSON, class: "size-10" }
                        div { class: "flex min-w-0 flex-col gap-0.5",
                            h2 { class: "text-sm font-medium", "{PERSON}" }
                            p { class: "text-muted-foreground text-xs", "Member, asked for help with a missing project" }
                        }
                    }
                    MorphButton {
                        state: morph_of(is_starting()),
                        labels: start_labels(),
                        idle_icon: rsx! {
                            LogInIcon {}
                        },
                        onclick: start,
                    }
                }
            }
            p { class: PANEL_FOOT,
                "Viewing lasts 30 minutes, changes nothing and is written to the audit log. Priya gets an email."
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
