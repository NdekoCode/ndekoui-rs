use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronRightIcon, LoaderCircleIcon, LogOutIcon, MailOpenIcon, PlusIcon,
};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_26::parts::account_kit::OrgRole;
use crate::components::use_timeouts::use_timeouts;
use crate::components::words::count_of;
use crate::components::auth_card::{AuthCard, AuthHead};
use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::company_mark::CompanyMark;

const OPEN_MS: u64 = 1000;

const JOIN_MS: u64 = 900;

const CHOICE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg p-2 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] active:scale-[0.99] disabled:pointer-events-none";

const MARK: &str = "size-9 rounded-lg";

const SECTION_LABEL: &str = "text-muted-foreground px-2 pb-1 text-xs font-medium";

#[derive(PartialEq)]
struct Organisation {
    id: &'static str,
    name: &'static str,
    role: OrgRole,
    members: usize,
    is_last: bool,
}

#[derive(PartialEq)]
struct Invitation {
    organisation: Organisation,
    inviter: &'static str,
}

const ORGANISATIONS: [Organisation; 2] = [
    Organisation {
        id: "fernhollow",
        name: "Fernhollow",
        role: OrgRole::Admin,
        members: 14,
        is_last: true,
    },
    Organisation {
        id: "tarn",
        name: "Tarn & Ash Bookbinding Cooperative",
        role: OrgRole::Member,
        members: 6,
        is_last: false,
    },
];

const INVITATIONS: [Invitation; 2] = [
    Invitation {
        organisation: Organisation {
            id: "quillmoor",
            name: "Quillmoor",
            role: OrgRole::Member,
            members: 23,
            is_last: false,
        },
        inviter: "Oskar Vell",
    },
    Invitation {
        organisation: Organisation {
            id: "lanternfield",
            name: "Lanternfield",
            role: OrgRole::Viewer,
            members: 1,
            is_last: false,
        },
        inviter: "Juno Hask",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Waiting,
    Joining,
    Joined,
    Declined,
}

fn facts_of(organisation: &Organisation) -> String {
    let members = count_of(organisation.members, "member", None);
    format!("{} · {members}", organisation.role.label())
}

fn offer_of(invitation: &Invitation) -> String {
    let role = invitation.organisation.role.label();
    format!("{} invites you as {role}", invitation.inviter)
}

fn waiting_count_of(answers: &[Answer]) -> usize {
    let open = answers.iter().filter(|answer| is_open(**answer));
    open.count()
}

fn is_open(answer: Answer) -> bool {
    matches!(answer, Answer::Waiting | Answer::Joining)
}

fn declined_of(answers: &[Answer]) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..answers.len()).collect();
    indexes.retain(|index| answers[*index] == Answer::Declined);
    indexes
}

fn declined_line_of(index: usize) -> String {
    let invitation = &INVITATIONS[index];
    format!("Invitation from {} declined", invitation.organisation.name)
}

fn opened_line_of(name: &str) -> String {
    format!("{name} would open here")
}

#[component]
fn OrganisationChoice(
    organisation: &'static Organisation,
    is_new: bool,
    is_opening: bool,
    is_blocked: bool,
    on_open: EventHandler<&'static Organisation>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            disabled: is_blocked,
            onclick: move |_| on_open.call(organisation),
            class: CHOICE,
            CompanyMark { seed: organisation.name, class: MARK }
            span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                span { class: "flex min-w-0 items-center gap-1.5",
                    span { class: "truncate text-[13px] font-medium", "{organisation.name}" }
                    if organisation.is_last {
                        Badge { variant: BadgeVariant::Secondary, "Last opened" }
                    }
                    if is_new {
                        Badge { variant: BadgeVariant::Success, "Joined" }
                    }
                }
                span { class: "text-muted-foreground truncate text-xs", {facts_of(organisation)} }
            }
            if is_opening {
                LoaderCircleIcon { class: "text-muted-foreground size-4 shrink-0 animate-spin" }
            } else {
                ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0" }
            }
        }
    }
}

#[component]
fn InvitationRow(
    invitation: &'static Invitation,
    answer: Answer,
    on_accept: EventHandler<()>,
    on_decline: EventHandler<()>,
) -> Element {
    let is_joining = answer == Answer::Joining;
    let name = invitation.organisation.name;
    rsx! {
        Fold { open: is_open(answer),
            div { class: "bg-primary/[0.05] mb-2 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg p-2",
                CompanyMark { seed: name, class: MARK }
                div { class: "flex min-w-0 flex-1 basis-40 flex-col gap-0.5",
                    span { class: "truncate text-[13px] font-medium", "{name}" }
                    span { class: "text-muted-foreground text-xs text-pretty",
                        {offer_of(invitation)}
                    }
                }
                div { class: "flex items-center gap-1",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: is_joining,
                        aria_label: "Decline {name}",
                        onclick: move |_| on_decline.call(()),
                        "Decline"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        class: "rounded-md",
                        disabled: is_joining,
                        aria_label: "Join {name}",
                        onclick: move |_| on_accept.call(()),
                        if is_joining {
                            LoaderCircleIcon { class: "size-3.5 animate-spin" }
                        }
                        "Join"
                    }
                }
            }
        }
    }
}

#[component]
pub fn AuthKit26() -> Element {
    let mut answers = use_signal(|| [Answer::Waiting; INVITATIONS.len()]);
    let mut opening = use_signal(|| None::<&'static str>);
    let timeouts = use_timeouts();
    let current = answers();
    let waiting = waiting_count_of(&current);
    let declined = declined_of(&current);
    let is_blocked = opening().is_some();

    let open = move |organisation: &'static Organisation| {
        opening.set(Some(organisation.id));
        let finish = move || {
            opening.set(None);
            toast::message(opened_line_of(organisation.name), ToastOptions::new());
        };
        timeouts.schedule(finish, OPEN_MS);
    };
    let mut accept = move |index: usize| {
        answers.write()[index] = Answer::Joining;
        timeouts.schedule(move || answers.write()[index] = Answer::Joined, JOIN_MS);
    };

    rsx! {
        AuthCard {
            footer: rsx! {
                span { class: "flex items-center justify-between gap-3 text-start",
                    span { class: "flex min-w-0 items-center gap-2",
                        Avatar { seed: "Ines Valcourt", class: "size-5" }
                        span { class: "truncate", "ines@fernhollow.example" }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            toast::message("The sign in screen would open here", ToastOptions::new());
                        },
                        LogOutIcon { class: "size-3.5" }
                        "Sign out"
                    }
                }
            },
            AuthHead { title: "Choose an organisation", "You can switch at any time from the sidebar." }
            div { class: "flex flex-col gap-4",
                Fold { open: waiting > 0,
                    p { "aria-live": "polite", class: SECTION_LABEL,
                        {count_of(waiting, "pending invitation", None)}
                    }
                    for (index, invitation) in INVITATIONS.iter().enumerate() {
                        InvitationRow {
                            key: "{invitation.organisation.id}",
                            invitation,
                            answer: current[index],
                            on_accept: move |_| accept(index),
                            on_decline: move |_| answers.write()[index] = Answer::Declined,
                        }
                    }
                }
                for index in declined {
                    div { key: "{index}", class: "text-muted-foreground flex items-center justify-between gap-2 px-2 text-xs",
                        span { class: "flex min-w-0 items-center gap-2",
                            MailOpenIcon { class: "size-4 shrink-0" }
                            span { role: "status", {declined_line_of(index)} }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| answers.write()[index] = Answer::Waiting,
                            "Undo"
                        }
                    }
                }
                div { class: "flex flex-col",
                    p { class: SECTION_LABEL, "Your organisations" }
                    for organisation in ORGANISATIONS.iter() {
                        OrganisationChoice {
                            key: "{organisation.id}",
                            organisation,
                            is_new: false,
                            is_opening: opening() == Some(organisation.id),
                            is_blocked,
                            on_open: open,
                        }
                    }
                    for (index, invitation) in INVITATIONS.iter().enumerate() {
                        Fold {
                            key: "{invitation.organisation.id}",
                            open: current[index] == Answer::Joined,
                            OrganisationChoice {
                                organisation: &invitation.organisation,
                                is_new: true,
                                is_opening: opening() == Some(invitation.organisation.id),
                                is_blocked,
                                on_open: open,
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        disabled: is_blocked,
                        onclick: move |_| {
                            toast::message("The creation form would open here", ToastOptions::new());
                        },
                        class: CHOICE,
                        span { class: "border-border text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg border border-dashed",
                            PlusIcon { class: "size-4" }
                        }
                        span { class: "text-[13px] font-medium", "Create an organisation" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
