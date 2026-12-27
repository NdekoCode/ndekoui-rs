use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FilesIcon, MailPlusIcon, SendIcon, XIcon};

use crate::components::auth_kit_28::parts::account_kit::{
    AccountPanel, ENTER, OrgRole, PANEL_FOOT, RoleSelect, is_email,
};
use crate::components::use_timeouts::use_timeouts;
use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::textarea::Textarea;

const SEND_MS: u64 = 1300;

const TEAM_EMAILS: [&str; 2] = ["oskar@fernhollow.example", "priya@fernhollow.example"];

const SAMPLE_LIST: &str = "Tomas Reyle <tomas@fernhollow.example>, amara@fernhollow.example; juno.hask@quillmoor.example\npriya@fernhollow.example\nlena@fernhollow\ntomas@fernhollow.example";

const LINE: &str =
    "flex min-h-11 flex-wrap items-center gap-x-2 gap-y-1 px-4 py-1.5 sm:flex-nowrap sm:px-5";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Ready,
    OnTeam,
    Broken,
}

#[derive(Clone, PartialEq, Eq)]
struct Entry {
    email: String,
    role: OrgRole,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Sending,
    Sent(usize),
}

fn verdict_of(email: &str) -> Verdict {
    if !is_email(email) {
        return Verdict::Broken;
    }
    if TEAM_EMAILS.contains(&email) {
        return Verdict::OnTeam;
    }
    Verdict::Ready
}

fn address_in(chunk: &str) -> Vec<String> {
    let after_open = chunk.split_once('<').map(|(_, rest)| rest);
    let bracketed = after_open.and_then(|rest| rest.split_once('>'));
    if let Some((address, _)) = bracketed {
        return vec![address.trim().to_lowercase()];
    }
    chunk.split_whitespace().map(str::to_lowercase).collect()
}

fn addresses_of(text: &str) -> Vec<String> {
    let chunks = text.split([',', ';', '\n']);
    chunks.flat_map(address_in).collect()
}

fn with_added(entries: &[Entry], text: &str, role: OrgRole) -> Vec<Entry> {
    let mut next = entries.to_vec();
    for email in addresses_of(text) {
        let is_listed = next.iter().any(|entry| entry.email == email);
        if !is_listed {
            next.push(Entry { email, role });
        }
    }
    next
}

fn added_line_of(typed: usize, added: usize) -> String {
    if typed == 0 {
        return "Type or paste at least one email".to_string();
    }
    let repeated = typed.saturating_sub(added);
    let added_text = count_of(added, "address added", Some("addresses added"));
    if repeated == 0 {
        return added_text;
    }
    let repeated_text = count_of(repeated, "repeat skipped", Some("repeats skipped"));
    format!("{added_text}, {repeated_text}")
}

fn ready_count_of(entries: &[Entry]) -> usize {
    let ready = entries
        .iter()
        .filter(|entry| verdict_of(&entry.email) == Verdict::Ready);
    ready.count()
}

fn kept_count_of(entries: &[Entry]) -> usize {
    entries.len() - ready_count_of(entries)
}

fn send_labels_of(ready: usize) -> MorphLabels {
    let invitations = count_of(ready, "invitation", None);
    let idle = format!("Send {invitations}");
    MorphLabels::new(idle, "Sending", "Sent")
}

fn morph_of(phase: Phase) -> MorphState {
    if phase == Phase::Sending {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn left_out_line_of(entries: &[Entry]) -> String {
    let kept = kept_count_of(entries);
    if kept == 0 {
        return "Everyone on the list gets an email".to_string();
    }
    count_of(kept, "address is left out", Some("addresses are left out"))
}

#[component]
fn EntryLine(entry: Entry, on_role: EventHandler<OrgRole>, on_remove: EventHandler<()>) -> Element {
    let verdict = verdict_of(&entry.email);
    let email = &entry.email;
    rsx! {
        li { class: cn(&[LINE, ENTER]),
            span { class: "min-w-0 flex-1 basis-40 truncate", title: "{email}", "{email}" }
            match verdict {
                Verdict::Ready => rsx! {
                    RoleSelect {
                        value: entry.role,
                        label: "Role of {email}",
                        on_value_change: move |role: OrgRole| on_role.call(role),
                    }
                },
                Verdict::OnTeam => rsx! {
                    Badge { variant: BadgeVariant::Secondary, "Already a member" }
                },
                Verdict::Broken => rsx! {
                    Badge { variant: BadgeVariant::Destructive, "Not an email" }
                },
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "text-muted-foreground",
                aria_label: "Remove {email}",
                onclick: move |_| on_remove.call(()),
                XIcon { class: "size-3.5" }
            }
        }
    }
}

#[component]
pub fn AuthKit28() -> Element {
    let mut draft = use_signal(String::new);
    let mut role = use_signal(|| OrgRole::Member);
    let mut entries = use_signal(Vec::<Entry>::new);
    let mut notice = use_signal(String::new);
    let mut phase = use_signal(|| Phase::Editing);
    let timeouts = use_timeouts();
    let list = entries();
    let ready = ready_count_of(&list);
    let has_entries = !list.is_empty();
    let is_blocked = ready == 0;
    let left_out_line = left_out_line_of(&list);

    let mut add = move || {
        let text = draft.peek().clone();
        let before = entries.peek().len();
        let next = with_added(&entries.peek(), &text, *role.peek());
        let added = next.len() - before;
        let typed = addresses_of(&text).len();
        notice.set(added_line_of(typed, added));
        entries.set(next);
        draft.set(String::new());
    };
    let add_on_key = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        let modifiers = event.modifiers();
        let has_modifier = modifiers.meta() || modifiers.ctrl();
        if is_enter && has_modifier {
            event.prevent_default();
            add();
        }
    };
    let send = move |_: MouseEvent| {
        phase.set(Phase::Sending);
        let finish = move || {
            let sent = ready_count_of(&entries.peek());
            phase.set(Phase::Sent(sent));
        };
        timeouts.schedule(finish, SEND_MS);
    };
    let restart = move |_: MouseEvent| {
        entries
            .write()
            .retain(|entry| verdict_of(&entry.email) == Verdict::Broken);
        notice.set(String::new());
        phase.set(Phase::Editing);
    };

    if let Phase::Sent(sent) = phase() {
        let invitations = count_of(sent, "invitation is", Some("invitations are"));
        return rsx! {
            AccountPanel {
                class: "max-w-xl",
                title: "Invite people",
                line: "They join Fernhollow as soon as they accept",
                div { class: cn(&["flex flex-col items-center gap-4 px-5 pt-6 pb-8 text-center", ENTER]),
                    DrawnCheck { tone: DrawnCheckTone::Success }
                    p { role: "status", class: "text-pretty",
                        "{invitations} on the way. Each link works for 7 days."
                    }
                    Button { variant: ButtonVariant::Outline, onclick: restart, "Invite more people" }
                }
            }
        };
    }

    rsx! {
        AccountPanel {
            class: "max-w-xl",
            title: "Invite people",
            line: "They join Fernhollow as soon as they accept",
            action: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| draft.set(SAMPLE_LIST.to_string()),
                    FilesIcon { class: "size-3.5" }
                    "Fill in a sample list"
                }
            },
            div { class: "flex flex-col gap-2 px-4 pb-4 sm:px-5",
                Textarea {
                    aria_label: "Emails to invite",
                    placeholder: "Paste a list. Commas, semicolons, new lines and Name <email> all work",
                    class: "min-h-24",
                    value: draft(),
                    on_value_change: move |value: String| draft.set(value),
                    onkeydown: add_on_key,
                }
                div { class: "flex flex-wrap items-center gap-2",
                    span { class: "text-muted-foreground flex items-center text-xs",
                        "Invite as"
                        RoleSelect {
                            value: role(),
                            label: "Role of the people you add",
                            on_value_change: move |picked: OrgRole| role.set(picked),
                        }
                    }
                    p { "aria-live": "polite", class: "text-muted-foreground min-w-0 flex-1 text-xs",
                        "{notice}"
                    }
                    Button { variant: ButtonVariant::Secondary, onclick: move |_| add(),
                        MailPlusIcon {}
                        "Add to list"
                    }
                }
            }
            if has_entries {
                ul { class: "hairline-t border-border flex flex-col py-1.5",
                    for entry in list {
                        EntryLine {
                            key: "{entry.email}",
                            entry: entry.clone(),
                            on_role: {
                                let email = entry.email.clone();
                                move |picked: OrgRole| {
                                    for listed in entries.write().iter_mut() {
                                        if listed.email == email {
                                            listed.role = picked;
                                        }
                                    }
                                }
                            },
                            on_remove: {
                                let email = entry.email.clone();
                                move |_: ()| entries.write().retain(|listed| listed.email != email)
                            },
                        }
                    }
                }
                div { class: PANEL_FOOT,
                    span { "{left_out_line}" }
                    MorphButton {
                        state: morph_of(phase()),
                        labels: send_labels_of(ready),
                        idle_icon: rsx! {
                            SendIcon {}
                        },
                        disabled: is_blocked,
                        onclick: send,
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
