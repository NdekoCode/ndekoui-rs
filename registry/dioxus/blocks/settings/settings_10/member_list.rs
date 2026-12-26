use dioxus::prelude::*;
use ndekoui_dioxus::icons::{SearchIcon, UserMinusIcon};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::invite::role_choices;
use super::model::{EVERYONE, Member, ROLES, Role, Team};

fn filter_choices() -> Vec<Choice> {
    let mut choices = role_choices(&ROLES);
    choices.insert(0, Choice::new(EVERYONE, EVERYONE));
    choices
}

#[component]
fn MemberRow(member: Member, team: Signal<Team>) -> Element {
    let mut team = team;
    let id = member.id;
    let is_last_owner = team.read().is_last_owner(&member);
    rsx! {
        li { class: "flex items-center gap-3 py-2.5",
            Avatar { seed: member.name, class: "size-9" }
            div { class: "min-w-0 flex-1",
                p { class: "flex items-center gap-1.5 text-[13px] font-medium",
                    span { class: "truncate", "{member.name}" }
                    if member.is_you {
                        Badge { variant: BadgeVariant::Secondary, "You" }
                    }
                }
                p { class: "text-muted-foreground truncate text-xs", "{member.email}" }
            }
            p { class: "text-muted-foreground hidden w-24 shrink-0 text-xs @2xl:block", "{member.seen}" }
            if is_last_owner {
                p { class: "text-muted-foreground shrink-0 px-2 text-right text-xs @2xl:w-34", "Only owner" }
            } else {
                ChoiceMenu {
                    label: "Role of {member.name}",
                    value: member.role.label(),
                    choices: role_choices(&ROLES),
                    on_change: move |label: String| team.write().change_role(id, Role::named(&label)),
                    class: "w-24 shrink-0",
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Remove {member.name}",
                    onclick: move |_| team.write().ask_to_remove(&member),
                    UserMinusIcon {}
                }
            }
        }
    }
}

#[component]
pub fn RemoveDialog(team: Signal<Team>) -> Element {
    let mut team = team;
    let is_open = team.read().leaving.is_some();
    let name = team.read().leaving_name;
    rsx! {
        AlertDialog {
            open: is_open,
            on_open_change: move |next: bool| {
                if !next {
                    team.write().leaving = None;
                }
            },
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Remove {name}" }
                    AlertDialogDescription { "Their work stays here. They need a new invitation to come back." }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Keep them" }
                    AlertDialogAction {
                        variant: ButtonVariant::Destructive,
                        onclick: move |_| team.write().remove(),
                        UserMinusIcon {}
                        "Remove member"
                    }
                }
            }
        }
    }
}

#[component]
pub fn MemberList(team: Signal<Team>) -> Element {
    let mut team = team;
    let shown = team.read().shown();
    let query = team.read().query.clone();
    let filter = team.read().filter.clone();
    rsx! {
        div { class: "flex gap-2",
            div { class: "relative min-w-0 flex-1",
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" }
                Input {
                    r#type: "search",
                    aria_label: "Search a member",
                    placeholder: "Search a member",
                    value: query,
                    on_value_change: move |text: String| team.write().query = text,
                    class: "pl-8",
                }
            }
            ChoiceMenu {
                label: "Shown roles",
                value: filter,
                choices: filter_choices(),
                on_change: move |label: String| team.write().filter = label,
                class: "w-28 @lg:w-32",
            }
        }
        if shown.is_empty() {
            EmptyState {
                title: "No member matches",
                description: "Try another name or show every role.",
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| team.write().clear_filters(),
                    "Show everyone"
                }
            }
        } else {
            ul { class: "flex flex-col",
                for member in shown {
                    MemberRow { key: "{member.id}", member, team }
                }
            }
        }
    }
}
