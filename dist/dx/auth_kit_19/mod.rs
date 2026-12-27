use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, TicketIcon};

use crate::components::auth_kit_19::parts::email::email_problem_of;
use crate::components::auth_kit_19::parts::email_field::EmailField;
use crate::components::auth_kit_19::parts::step_action::StepAction;
use crate::components::auth_kit_19::parts::timing::use_after;
use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::chat_motion::Swap;

const WORK_MS: u64 = 1000;

const FIRST_PLACE: usize = 212;

const PLACES_PER_INVITE: usize = 20;

const MAX_INVITES: usize = 3;

fn key_of(is_joined: bool) -> &'static str {
    if is_joined {
        return "joined";
    }
    "form"
}

fn place_of(invites: usize) -> usize {
    let gained = invites * PLACES_PER_INVITE;
    FIRST_PLACE - gained
}

fn invite_problem_of(invite: &str, email: &str, invited: &[String]) -> Option<String> {
    if invite.trim().is_empty() {
        return Some("Enter their email".to_string());
    }
    let problem = email_problem_of(invite);
    if problem.is_some() {
        return problem;
    }
    let typed = invite.trim();
    if typed == email {
        return Some("That is your own email".to_string());
    }
    let is_known = invited.iter().any(|known| known == typed);
    if is_known {
        return Some("You already invited this person".to_string());
    }
    None
}

fn left_line_of(invites: usize) -> String {
    let left = MAX_INVITES.saturating_sub(invites);
    match left {
        0 => "You used your three invitations.".to_string(),
        1 => "One invitation left.".to_string(),
        _ => format!("{left} invitations left."),
    }
}

#[component]
pub fn AuthKit19() -> Element {
    let mut is_joined = use_signal(|| false);
    let mut is_joining = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);
    let mut invited = use_signal(Vec::<String>::new);
    let mut invite = use_signal(String::new);
    let mut invite_error = use_signal(|| None::<String>);
    let finish = move || {
        is_joining.set(false);
        is_joined.set(true);
    };
    use_after(move || *is_joining.read(), WORK_MS, finish);

    let change_email = move |text: String| {
        email.set(text);
        email_error.set(None);
    };
    let join = move |event: FormEvent| {
        event.prevent_default();
        if *is_joining.peek() {
            return;
        }
        let problem = email_problem_of(&email.peek());
        let is_ready = problem.is_none();
        email_error.set(problem);
        is_joining.set(is_ready);
    };
    let change_invite = move |text: String| {
        invite.set(text);
        invite_error.set(None);
    };
    let send_invite = move |event: FormEvent| {
        event.prevent_default();
        let own_email = email.peek().trim().to_string();
        let problem = invite_problem_of(&invite.peek(), &own_email, &invited.peek());
        let is_ready = problem.is_none();
        invite_error.set(problem);
        if !is_ready {
            return;
        }
        let friend = invite.peek().trim().to_string();
        invited.write().push(friend);
        invite.set(String::new());
    };
    let leave = move |_: ()| {
        email.set(String::new());
        invited.set(Vec::new());
        invite.set(String::new());
        invite_error.set(None);
        is_joined.set(false);
    };

    let invite_count = invited.read().len();
    let place = place_of(invite_count);
    let can_invite = invite_count < MAX_INVITES;
    let shown_step = match is_joined() {
        true => rsx! {
            div { class: "flex flex-col items-center gap-1 text-center",
                h2 { class: "text-muted-foreground text-[13px]", "Your place in line" }
                p {
                    role: "status",
                    class: "text-5xl font-semibold tracking-tight tabular-nums",
                    Swap { swap_key: place.to_string(), "{place}" }
                }
                p { class: "text-muted-foreground mt-1 text-[13px] text-pretty",
                    "Illustrative number. We write to "
                    span { class: "text-foreground [overflow-wrap:anywhere]", "{email}" }
                    " when it is your turn."
                }
            }
            div { class: "border-border flex flex-col gap-4 border-t pt-5",
                div { class: "flex flex-col gap-0.5",
                    h3 { class: "text-[13px] font-medium", "Bring a colleague, move up {PLACES_PER_INVITE} places" }
                    p { class: "text-muted-foreground text-xs", "{left_line_of(invite_count)}" }
                }
                if invite_count > 0 {
                    ul { class: "flex flex-col gap-1.5 text-[13px]",
                        for friend in invited() {
                            li {
                                key: "{friend}",
                                class: "flex items-center gap-2 transition-opacity duration-200 starting:opacity-0",
                                CheckIcon { class: "text-success-foreground size-4 shrink-0" }
                                span { class: "min-w-0 truncate", "{friend}" }
                            }
                        }
                    }
                }
                if can_invite {
                    form {
                        novalidate: true,
                        onsubmit: send_invite,
                        class: "flex flex-col gap-3",
                        EmailField {
                            label: "Their email",
                            value: invite(),
                            error: invite_error(),
                            on_value_change: change_invite,
                        }
                        SubmitButton {
                            label: "Send invitation",
                            working_label: "Sending",
                            is_working: false,
                        }
                    }
                }
            }
            StepAction { is_quiet: true, on_action: leave, "Leave the list" }
        },
        false => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        TicketIcon {}
                    }
                },
                title: "Halden opens a few teams at a time",
                "Leave your email and keep your place in line."
            }
            form {
                novalidate: true,
                onsubmit: join,
                class: "flex flex-col gap-4",
                EmailField {
                    label: "Email",
                    value: email(),
                    error: email_error(),
                    read_only: is_joining(),
                    on_value_change: change_email,
                }
                SubmitButton {
                    label: "Join the waitlist",
                    working_label: "Saving your place",
                    is_working: is_joining(),
                }
            }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(is_joined()), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
