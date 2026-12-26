use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};

use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::tags_input::TagsInput;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-lg flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SEATS: usize = 6;

const SEND_MS: u64 = 900;

const MEMBER: &str = "ada@fernhall.example";

#[derive(Clone, Debug, PartialEq)]
struct Invite {
    email: String,
    role: String,
}

fn roles() -> Vec<Segment> {
    vec![
        Segment::new("Editor", "Editor"),
        Segment::new("Viewer", "Viewer"),
    ]
}

fn is_email(text: &str) -> bool {
    let Some((name, domain)) = text.split_once('@') else {
        return false;
    };
    let has_name = !name.is_empty();
    let has_dot = domain.contains('.');
    let is_closed = !domain.starts_with('.') && !domain.ends_with('.');
    has_name && has_dot && is_closed
}

fn problem_of(email: &str, invites: &[Invite], written: usize) -> Option<String> {
    let is_full = invites.len() + written >= SEATS;
    if is_full {
        return Some("No seat left on this plan.".to_string());
    }
    if !is_email(email) {
        return Some(format!("{email} is not an email address."));
    }
    if email == MEMBER {
        return Some(format!("{email} is already on the team."));
    }
    let is_waiting = invites.iter().any(|invite| invite.email == email);
    is_waiting.then(|| format!("{email} already has an invitation."))
}

fn seats_text_of(free: usize) -> String {
    match free {
        0 => "No seat left on this plan.".to_string(),
        _ => format!("{} left on this plan.", count_of(free, "seat", None)),
    }
}

fn send_label_of(count: usize, is_sending: bool) -> String {
    if is_sending {
        return "Sending".to_string();
    }
    match count {
        0 => "Send invitations".to_string(),
        _ => format!("Send {}", count_of(count, "invitation", None)),
    }
}

fn invites_of(emails: Vec<String>, role: &str) -> Vec<Invite> {
    let invites = emails.into_iter().map(|email| Invite {
        email,
        role: role.to_string(),
    });
    invites.collect()
}

#[component]
pub fn TagsInput01() -> Element {
    let mut emails = use_signal(|| vec!["noah@fernhall.example".to_string()]);
    let mut role = use_signal(|| "Editor".to_string());
    let mut invites = use_signal(Vec::<Invite>::new);
    let mut is_sending = use_signal(|| false);
    use_cleanup_effect(move || {
        if !is_sending() {
            return;
        }
        let timer = start_timeout(
            move || {
                let sent = invites_of(emails.peek().clone(), &role.peek());
                invites.write().extend(sent);
                emails.set(Vec::new());
                is_sending.set(false);
            },
            SEND_MS,
        );
        on_cleanup(move || timer.clear());
    });
    let count = emails.read().len();
    let used = invites.read().len() + count;
    let free = SEATS.saturating_sub(used);
    let has_invites = !invites.read().is_empty();
    rsx! {
        section { aria_label: "Invite people", class: CARD,
            div {
                h3 { class: "text-sm font-medium", "Invite people to Fernhall" }
                p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "{seats_text_of(free)}" }
            }
            TagsInput {
                label: "Email addresses",
                placeholder: "name@company.example",
                hint: "Paste a whole list, commas and spaces are fine.",
                value: emails(),
                disabled: is_sending(),
                validate: move |email: String| problem_of(&email, &invites.read(), emails.read().len()),
                on_value_change: move |next: Vec<String>| emails.set(next),
            }
            div { class: "flex flex-wrap items-center justify-between gap-3",
                Segments {
                    label: "Role of the people invited",
                    value: role(),
                    segments: roles(),
                    on_value_change: move |next: String| role.set(next),
                }
                Button { disabled: count == 0 || is_sending(), onclick: move |_| is_sending.set(true),
                    "{send_label_of(count, is_sending())}"
                }
            }
            AnimatedSize {
                if has_invites {
                    ul { class: "flex flex-col gap-1",
                        for invite in invites.cloned() {
                            li {
                                key: "{invite.email}",
                                class: "flex h-10 items-center gap-2.5 transition-opacity duration-200 starting:opacity-0",
                                Avatar { seed: invite.email.clone(), class: "size-6 shrink-0" }
                                span { class: "min-w-0 flex-1 truncate text-[13px]", "{invite.email}" }
                                Badge { variant: BadgeVariant::Secondary, "{invite.role}" }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    aria_label: "Cancel the invitation of {invite.email}",
                                    onclick: move |_| {
                                        invites.write().retain(|listed| listed.email != invite.email);
                                    },
                                    "Cancel"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
