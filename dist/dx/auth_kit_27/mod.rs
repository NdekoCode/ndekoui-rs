use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CalendarIcon, EyeIcon, MailIcon, TriangleAlertIcon, UserShieldIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_27::parts::account_kit::ENTER;
use crate::components::use_timeouts::use_timeouts;
use crate::components::words::count_of;
use crate::components::auth_card::{AuthCard, StepSwap};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::company_mark::CompanyMark;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};

const JOIN_MS: u64 = 1100;

const INVITED_EMAIL: &str = "ines@quillmoor.example";

const OTHER_EMAIL: &str = "ines.valcourt@postbox.example";

const TEAM: [&str; 4] = [
    "Oskar Vell",
    "Priya Sandhill",
    "Tomas Reyle",
    "Amara Dunfield",
];

const FACE: &str = "ring-card size-8 ring-2 transition-[opacity,scale] duration-200 ease-(--ease-out-strong) motion-reduce:transition-opacity";

const FACT: &str = "flex items-start gap-3 px-3 py-2.5";

const FACT_ICON: &str = "text-muted-foreground mt-px size-4 shrink-0";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    WrongAccount,
    Ready,
    Joining,
    Joined,
    Declined,
}

fn step_key_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Joined => "joined",
        Stage::Declined => "declined",
        _ => "invitation",
    }
}

fn morph_of(stage: Stage) -> MorphState {
    if stage == Stage::Joining {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn join_labels() -> MorphLabels {
    MorphLabels::new("Join Quillmoor", "Joining", "Joined")
}

fn own_face_of(stage: Stage) -> &'static str {
    if stage == Stage::Joined {
        return "scale-100 opacity-100";
    }
    "-me-6 scale-90 opacity-0"
}

fn team_size_of(stage: Stage) -> usize {
    if stage == Stage::Joined {
        return TEAM.len() + 1;
    }
    TEAM.len()
}

#[component]
fn TeamFaces(stage: Stage) -> Element {
    let own_class = cn(&[FACE, own_face_of(stage)]);
    let size = count_of(team_size_of(stage), "person", Some("people"));
    rsx! {
        div { class: "flex flex-col items-center gap-3",
            CompanyMark { seed: "Quillmoor", class: "size-14 rounded-xl" }
            div { class: "flex items-center gap-2.5",
                div { "aria-hidden": "true", class: "flex -space-x-2",
                    for name in TEAM {
                        Avatar { key: "{name}", seed: name, class: FACE }
                    }
                    Avatar { seed: "Ines Valcourt", class: own_class }
                }
                span { class: "text-muted-foreground text-xs tabular-nums", "{size}" }
            }
        }
    }
}

#[component]
fn Facts() -> Element {
    rsx! {
        dl { class: "bg-foreground/[0.03] flex flex-col rounded-lg py-1 text-[13px]",
            div { class: FACT,
                UserShieldIcon { class: FACT_ICON }
                dt { class: "text-muted-foreground w-20 shrink-0", "Your role" }
                dd { "Member" }
            }
            div { class: FACT,
                EyeIcon { class: FACT_ICON }
                dt { class: "text-muted-foreground w-20 shrink-0", "You will see" }
                dd { class: "text-pretty", "Projects, comments and the names of the team" }
            }
            div { class: FACT,
                CalendarIcon { class: FACT_ICON }
                dt { class: "text-muted-foreground w-20 shrink-0", "Open until" }
                dd { "Friday 16 January" }
            }
        }
    }
}

#[component]
pub fn AuthKit27() -> Element {
    let mut stage = use_signal(|| Stage::WrongAccount);
    let timeouts = use_timeouts();
    let current = stage();
    let is_wrong = current == Stage::WrongAccount;
    let is_joining = current == Stage::Joining;
    let join = move |_: MouseEvent| {
        stage.set(Stage::Joining);
        timeouts.schedule(move || stage.set(Stage::Joined), JOIN_MS);
    };
    let step = match current {
        Stage::Joined => rsx! {
            div { role: "status", class: "flex flex-col gap-1.5 text-center",
                h2 { class: "text-lg font-semibold text-balance", "You are in" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "Oskar has been told. Quillmoor is now in your organisation switcher."
                }
            }
            Button {
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| {
                    toast::message("Quillmoor would open here", ToastOptions::new());
                },
                "Open Quillmoor"
            }
        },
        Stage::Declined => rsx! {
            div { role: "status", class: "flex flex-col gap-1.5 text-center",
                h2 { class: "text-lg font-semibold text-balance", "Invitation declined" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "Nobody is notified. The link still works until Friday 16 January."
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| stage.set(Stage::Ready),
                "Look at the invitation again"
            }
        },
        _ => rsx! {
            div { class: "flex flex-col gap-1.5 text-center",
                h2 { class: "text-lg font-semibold text-balance", "Join Quillmoor" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "Oskar Vell invited "
                    span { class: "text-foreground font-medium [overflow-wrap:anywhere]", "{INVITED_EMAIL}" }
                }
            }
            Facts {}
            if is_wrong {
                div { role: "alert", class: "bg-warning/10 flex flex-col gap-3 rounded-lg p-3 text-[13px]",
                    p { class: "text-warning-foreground flex items-start gap-2 text-pretty",
                        TriangleAlertIcon { class: "mt-px size-4 shrink-0" }
                        span {
                            "You are signed in as "
                            span { class: "font-medium [overflow-wrap:anywhere]", "{OTHER_EMAIL}" }
                            ". This invitation is for your other address."
                        }
                    }
                    Button { onclick: move |_| stage.set(Stage::Ready),
                        MailIcon {}
                        "Switch to the invited account"
                    }
                }
            } else {
                div { class: cn(&["flex flex-col gap-2", ENTER]),
                    MorphButton {
                        state: morph_of(current),
                        labels: join_labels(),
                        size: ButtonSize::Lg,
                        class: "w-full",
                        onclick: join,
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Lg,
                        disabled: is_joining,
                        onclick: move |_| stage.set(Stage::Declined),
                        "Decline"
                    }
                }
            }
        },
    };
    rsx! {
        AuthCard {
            footer: rsx! { "You can leave an organisation whenever you want, from its settings." },
            TeamFaces { stage: current }
            StepSwap { step_key: step_key_of(current), {step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
