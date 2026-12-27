use dioxus::prelude::*;
use ndekoui_dioxus::icons::{EllipsisIcon, LinkIcon, SearchIcon, SendIcon, UserMinusIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_29::parts::account_kit::{AccountPanel, OrgRole, RoleSelect};
use crate::components::words::count_of;
use crate::components::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::input::Input;
use crate::components::segments::{Segment, Segments};
use crate::components::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

const ALL: &str = "all";

const ACTIVE: &str = "active";

const PENDING: &str = "pending";

const PERSON_CELL: &str = "w-full max-w-0 py-2.5 ps-4 sm:ps-5";

const SEEN_CELL: &str = "text-muted-foreground hidden text-xs whitespace-nowrap sm:table-cell";

#[derive(Clone, PartialEq)]
struct Member {
    name: &'static str,
    email: &'static str,
    role: OrgRole,
    seen: &'static str,
    is_pending: bool,
}

fn members() -> Vec<Member> {
    vec![
        Member {
            name: "Ines Valcourt",
            email: "ines@fernhollow.example",
            role: OrgRole::Owner,
            seen: "Now",
            is_pending: false,
        },
        Member {
            name: "Oskar Lindqvist-Moreau",
            email: "oskar.lindqvist-moreau@fernhollow.example",
            role: OrgRole::Admin,
            seen: "2 hours ago",
            is_pending: false,
        },
        Member {
            name: "Priya Sandhill",
            email: "priya@fernhollow.example",
            role: OrgRole::Member,
            seen: "Yesterday",
            is_pending: false,
        },
        Member {
            name: "Tomas Reyle",
            email: "tomas@fernhollow.example",
            role: OrgRole::Viewer,
            seen: "12 December",
            is_pending: false,
        },
        Member {
            name: "Amara Dunfield",
            email: "amara@fernhollow.example",
            role: OrgRole::Member,
            seen: "Invited 3 days ago",
            is_pending: true,
        },
        Member {
            name: "Juno Hask",
            email: "juno.hask@quillmoor.example",
            role: OrgRole::Viewer,
            seen: "Invited today",
            is_pending: true,
        },
    ]
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new(ALL, "Everyone"),
        Segment::new(ACTIVE, "Active"),
        Segment::new(PENDING, "Pending"),
    ]
}

fn is_in_group(member: &Member, group: &str) -> bool {
    match group {
        ACTIVE => !member.is_pending,
        PENDING => member.is_pending,
        _ => true,
    }
}

fn is_named(member: &Member, search: &str) -> bool {
    let query = search.trim().to_lowercase();
    let name = member.name.to_lowercase();
    name.contains(&query) || member.email.contains(&query)
}

fn shown_of(members: &[Member], search: &str, group: &str) -> Vec<Member> {
    let mut shown = members.to_vec();
    shown.retain(|member| is_in_group(member, group));
    shown.retain(|member| is_named(member, search));
    shown
}

fn summary_of(members: &[Member]) -> String {
    let pending = members.iter().filter(|member| member.is_pending).count();
    let active = members.len() - pending;
    let people = count_of(active, "member", None);
    let invitations = count_of(pending, "pending invitation", None);
    format!("{people}, {invitations}")
}

fn removal_title_of(member: &Member) -> String {
    if member.is_pending {
        return format!("Withdraw the invitation of {}", member.name);
    }
    format!("Remove {}", member.name)
}

fn removal_line_of(member: &Member) -> &'static str {
    if member.is_pending {
        return "The link in their email stops working. You can invite them again later.";
    }
    "They lose access right away. Their projects stay with the organisation."
}

fn removal_action_of(member: &Member) -> &'static str {
    if member.is_pending {
        return "Withdraw invitation";
    }
    "Remove member"
}

fn removed_line_of(member: &Member) -> String {
    if member.is_pending {
        return format!("Invitation of {} withdrawn", member.name);
    }
    format!("{} removed", member.name)
}

#[component]
fn MemberRow(
    member: Member,
    on_role: EventHandler<OrgRole>,
    on_remove: EventHandler<Member>,
) -> Element {
    let is_owner = member.role == OrgRole::Owner;
    let is_pending = member.is_pending;
    let name = member.name;
    let action = removal_action_of(&member);
    rsx! {
        TableRow {
            TableCell { class: PERSON_CELL,
                div { class: "flex min-w-0 items-center gap-3",
                    Avatar { seed: name, class: "size-8 shrink-0" }
                    div { class: "flex min-w-0 flex-col gap-0.5",
                        span { class: "flex min-w-0 items-center gap-1.5",
                            span { class: "truncate text-[13px] font-medium", "{name}" }
                            if is_pending {
                                Badge { variant: BadgeVariant::Warning, "Pending" }
                            }
                        }
                        span { class: "text-muted-foreground truncate text-xs", "{member.email}" }
                    }
                }
            }
            TableCell { class: SEEN_CELL, "{member.seen}" }
            TableCell { class: "text-end",
                if is_owner {
                    span { class: "text-muted-foreground px-2 text-[13px]", "Owner" }
                } else {
                    RoleSelect {
                        value: member.role,
                        label: "Role of {name}",
                        on_value_change: move |role: OrgRole| on_role.call(role),
                    }
                }
            }
            TableCell { class: "pe-3 text-end sm:pe-4",
                DropdownMenu { disabled: is_owner,
                    DropdownMenuTrigger {
                        class: button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
                        disabled: is_owner,
                        aria_label: "Actions for {name}",
                        EllipsisIcon { class: "size-4" }
                    }
                    DropdownMenuContent { align: Align::End, class: "w-48",
                        if is_pending {
                            DropdownMenuItem {
                                onclick: move |_| {
                                    let line = format!("Invitation sent again to {name}");
                                    toast::success(line, ToastOptions::new());
                                },
                                SendIcon {}
                                "Send again"
                            }
                        }
                        DropdownMenuItem {
                            onclick: move |_| {
                                toast::message("The profile link would be copied", ToastOptions::new());
                            },
                            LinkIcon {}
                            "Copy profile link"
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuItem {
                            variant: DropdownMenuItemVariant::Destructive,
                            onclick: move |_| on_remove.call(member.clone()),
                            UserMinusIcon {}
                            "{action}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AuthKit29() -> Element {
    let mut people = use_signal(members);
    let mut search = use_signal(String::new);
    let mut group = use_signal(|| ALL.to_string());
    let mut target = use_signal(|| None::<Member>);
    let mut is_asking = use_signal(|| false);
    let shown = shown_of(&people.read(), &search.read(), &group.read());
    let is_empty = shown.is_empty();
    let line = summary_of(&people.read());
    let removal = target();

    let ask = move |member: Member| {
        target.set(Some(member));
        is_asking.set(true);
    };
    let remove = move |_: MouseEvent| {
        let Some(member) = target.peek().clone() else {
            return;
        };
        people.write().retain(|person| person.email != member.email);
        is_asking.set(false);
        toast::success(removed_line_of(&member), ToastOptions::new());
    };
    let mut change_role = move |email: &'static str, role: OrgRole| {
        for person in people.write().iter_mut() {
            if person.email == email {
                person.role = role;
            }
        }
    };
    let clear = move |_: MouseEvent| {
        search.set(String::new());
        group.set(ALL.to_string());
    };

    rsx! {
        AccountPanel { class: "max-w-3xl", title: "Members", line,
            div { class: "flex flex-wrap items-center gap-2 px-4 pb-3 sm:px-5",
                div { class: "relative min-w-0 flex-1 basis-52",
                    SearchIcon { class: "text-muted-foreground pointer-events-none absolute inset-y-0 start-2.5 my-auto size-4" }
                    Input {
                        r#type: "search",
                        aria_label: "Search members",
                        placeholder: "Search by name or email",
                        value: search(),
                        on_value_change: move |value: String| search.set(value),
                        class: "ps-8",
                    }
                }
                Segments {
                    value: group(),
                    segments: segments(),
                    label: "Show",
                    on_value_change: move |value: String| group.set(value),
                }
            }
            if is_empty {
                div { role: "status", class: "bg-foreground/[0.03] mx-4 mb-4 flex flex-col items-center gap-3 rounded-lg px-4 py-10 text-center sm:mx-5",
                    p { class: "text-muted-foreground text-pretty", "Nobody matches this search." }
                    Button { variant: ButtonVariant::Outline, onclick: clear, "Show everyone" }
                }
            } else {
                Table {
                    TableHeader {
                        TableRow {
                            TableHead { class: "ps-4 sm:ps-5", "Person" }
                            TableHead { class: "hidden sm:table-cell", "Last seen" }
                            TableHead { class: "pe-4 text-end", "Role" }
                            TableHead {
                                span { class: "sr-only", "Actions" }
                            }
                        }
                    }
                    TableBody {
                        for member in shown {
                            MemberRow {
                                key: "{member.email}",
                                member: member.clone(),
                                on_role: move |role: OrgRole| change_role(member.email, role),
                                on_remove: ask,
                            }
                        }
                    }
                }
            }
            AlertDialog {
                open: is_asking(),
                on_open_change: move |is_open: bool| is_asking.set(is_open),
                AlertDialogContent {
                    if let Some(member) = removal {
                        AlertDialogHeader {
                            AlertDialogTitle { {removal_title_of(&member)} }
                            AlertDialogDescription { {removal_line_of(&member)} }
                        }
                        AlertDialogFooter {
                            AlertDialogCancel { "Keep" }
                            AlertDialogAction {
                                variant: ButtonVariant::Destructive,
                                onclick: remove,
                                {removal_action_of(&member)}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
