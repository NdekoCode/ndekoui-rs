use dioxus::prelude::*;
use ndekoui_dioxus::icons::{Trash2Icon, UsersIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;

use super::choice_select::ChoiceSelect;
use super::console::Console;
use super::data::{
    ALL_ROLES, Ask, Member, OWNER, ROLE_FILTERS, ROLES, invite_problem_of, shown_members,
};
use super::panel::{Panel, PanelRow, RowPanel, SearchBox};
use super::parts::{TextField, focus_problem, focus_title};
use super::rules::email_problem_of;

#[component]
fn InviteForm(console: Console) -> Element {
    let mut email = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut role = use_signal(|| ROLES[1].to_string());

    let invite = move |event: FormEvent| {
        event.prevent_default();
        let address = email.peek().trim().to_string();
        let shape_problem = email_problem_of(&address);
        let known_problem = invite_problem_of(&console.members.peek(), &address);
        let problem = shape_problem.or(known_problem);
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        console.invite(&address, &role.peek());
        email.set(String::new());
        toast::success("Invitation sent", ToastOptions::new());
    };

    rsx! {
        Panel {
            form { novalidate: true, onsubmit: invite, class: "flex flex-wrap items-start gap-3",
                div { class: "min-w-0 flex-1 basis-56",
                    TextField {
                        label: "Invite by email",
                        kind: "email",
                        placeholder: "name@company.com",
                        value: email,
                        error,
                    }
                }
                div { class: "flex gap-2 max-sm:w-full sm:pt-6.5",
                    ChoiceSelect {
                        label: "Role of the invited person",
                        options: &ROLES,
                        value: role(),
                        on_change: move |next: String| role.set(next),
                        class: "min-w-28",
                    }
                    Button { r#type: "submit", "Send invitation" }
                }
            }
        }
    }
}

#[component]
fn MemberRow(console: Console, member: Member) -> Element {
    let id = member.id;
    let is_owner = member.role == OWNER;
    rsx! {
        PanelRow {
            lead: rsx! {
                Avatar { seed: member.name.clone(), class: "size-9" }
            },
            title: member.name.clone(),
            line: member.email.clone(),
            badge: rsx! {
                if member.is_pending {
                    Badge { variant: BadgeVariant::Info, "Invited" }
                }
            },
            if is_owner {
                Badge { variant: BadgeVariant::Secondary, "Owner" }
            } else {
                div { class: "flex items-center gap-1",
                    ChoiceSelect {
                        label: "Role of {member.name}",
                        options: &ROLES,
                        value: member.role.clone(),
                        on_change: move |next: String| console.change_role(id, &next),
                        class: "min-w-28",
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        aria_label: "Remove {member.name}",
                        onclick: move |_| console.ask_about(Ask::RemoveMember(id)),
                        Trash2Icon {}
                    }
                }
            }
        }
    }
}

#[component]
pub fn MembersPage(console: Console) -> Element {
    let mut text = use_signal(String::new);
    let mut role = use_signal(|| ALL_ROLES.to_string());
    let shown = shown_members(&console.members.read(), &text.read(), &role.read());
    rsx! {
        InviteForm { console }
        div { class: "flex flex-wrap gap-2",
            SearchBox { label: "Search people", value: text }
            div { class: "w-32 shrink-0",
                ChoiceSelect {
                    label: "Filter by role",
                    options: &ROLE_FILTERS,
                    value: role(),
                    on_change: move |next: String| role.set(next),
                }
            }
        }
        if shown.is_empty() {
            EmptyState {
                title: "Nobody matches",
                description: "Try another name or role.",
                icon: rsx! {
                    UsersIcon {}
                },
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        text.set(String::new());
                        role.set(ALL_ROLES.to_string());
                        focus_title();
                    },
                    "Clear the filters"
                }
            }
        } else {
            RowPanel { label: "Members",
                for member in shown {
                    MemberRow { key: "{member.id}", console, member }
                }
            }
        }
    }
}
