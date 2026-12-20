use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MailIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::collapse::row_collapse_of;
use self::parts::people::{MEMBERS, Member, Role};
use self::parts::presence_avatar::{PresenceAvatar, PresenceSize};
use self::parts::role_menu::{RoleMenu, RoleTrigger};
use self::parts::sliding_count::SlidingCount;
use self::parts::teams::member_count_label_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Invitation {
    id: &'static str,
    email: &'static str,
    sent_label: &'static str,
}

const INITIAL_INVITATIONS: [Invitation; 1] = [Invitation {
    id: "priya",
    email: "priya@example.com",
    sent_label: "Invited 2 days ago",
}];

fn initial_members() -> Vec<Member> {
    MEMBERS[..5].to_vec()
}

fn invited_label_of(count: usize) -> String {
    if count == 0 {
        return "no pending invite".to_string();
    }
    if count == 1 {
        return "1 invited".to_string();
    }
    format!("{count} invited")
}

fn with_role(members: &mut [Member], member_id: &str, role: Role) {
    for member in members.iter_mut() {
        if member.id == member_id {
            member.role = role;
        }
    }
}

fn manager_count_of(members: &[Member]) -> usize {
    members
        .iter()
        .filter(|member| member.role == Role::Manager)
        .count()
}

/// Whether the member is the only manager of the team.
fn is_last_manager_of(members: &[Member], member: Member) -> bool {
    let is_manager = member.role == Role::Manager;
    let has_one_manager = manager_count_of(members) == 1;
    is_manager && has_one_manager
}

/// You leave a team from its settings, never by removing yourself from the
/// list.
fn removal_of(member: Member, remove: EventHandler<()>) -> Option<EventHandler<()>> {
    if member.is_you {
        return None;
    }
    Some(remove)
}

fn member_key_of(member: &Member) -> &'static str {
    member.id
}

fn invitation_key_of(invitation: &Invitation) -> &'static str {
    invitation.id
}

/// One member of the list, with the role menu.
#[component]
fn MemberRow(
    member: Member,
    is_last_manager: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    members: Signal<Vec<Member>>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let mut members = members;
    let member_id = member.id;
    let change_role = move |role: Role| {
        members.with_mut(|list| with_role(list, member_id, role));
    };
    let remove = EventHandler::new(move |()| {
        members.with_mut(|list| list.retain(|candidate| candidate.id != member_id));
    });
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-center gap-3 py-2",
                PresenceAvatar { member, size: PresenceSize::Sm }
                div { class: "min-w-0 flex-1",
                    p { class: "flex items-center gap-1.5 text-[13px] leading-5 font-medium",
                        span { class: "truncate", "{member.name}" }
                        if member.is_you {
                            Badge { variant: BadgeVariant::Secondary, "You" }
                        }
                    }
                    p { class: "text-muted-foreground truncate text-xs", "{member.email}" }
                }
                RoleMenu {
                    role: member.role,
                    member_name: member.name,
                    is_last_manager,
                    on_change: change_role,
                    on_remove: removal_of(member, remove),
                    trigger: RoleTrigger::Text,
                }
            }
        }
    }
}

/// An invite that has not been taken yet, with a way to revoke it.
#[component]
fn InvitationRow(
    invitation: Invitation,
    presence: PresenceRow,
    motion: PresenceMotion,
    invitations: Signal<Vec<Invitation>>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let mut invitations = invitations;
    let revoke = move |_| {
        invitations.with_mut(|list| list.retain(|candidate| candidate.id != invitation.id));
    };
    let revoke_label = format!("Revoke the invite to {}", invitation.email);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-center gap-3 py-2",
                span { class: "hairline-border text-muted-foreground border-foreground/25 flex size-7 shrink-0 items-center justify-center rounded-full border-dashed",
                    MailIcon { class: "size-3.5" }
                }
                div { class: "min-w-0 flex-1",
                    p { class: "truncate text-[13px] leading-5 font-medium", "{invitation.email}" }
                    p { class: "text-muted-foreground truncate text-xs", "{invitation.sent_label}" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    aria_label: revoke_label,
                    onclick: revoke,
                    class: "text-muted-foreground",
                    XIcon {}
                    "Revoke"
                }
            }
        }
    }
}

/// The members of a team with a role menu on each row, a last manager who
/// cannot step down, and a pending invite to revoke.
#[component]
pub fn Teams04() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let title_id = use_id();
    let members = use_signal(initial_members);
    let invitations = use_signal(|| INITIAL_INVITATIONS.to_vec());
    let motion = row_collapse_of(should_reduce_motion());
    let member_list = members();
    let invitation_list = invitations();
    let member_count = member_list.len();
    let invitation_count = invitation_list.len();
    let member_presence = use_presence_list(&member_list, member_key_of, PresenceMode::Sync);
    let invitation_presence =
        use_presence_list(&invitation_list, invitation_key_of, PresenceMode::Sync);
    let member_rows = member_presence.rows();
    let invitation_rows = invitation_presence.rows();
    rsx! {
        section {
            aria_labelledby: title_id.clone(),
            class: "bg-card hairline-ring ring-border w-full max-w-[30rem] rounded-xl px-4 pt-3.5 pb-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex items-baseline justify-between gap-3 pb-1",
                h3 { id: title_id, class: "text-sm font-medium", "Members of Atlas Redesign" }
                p { class: "text-muted-foreground flex gap-1 text-xs",
                    SlidingCount { value: member_count, format: member_count_label_of }
                    span { aria_hidden: "true", "·" }
                    SlidingCount { value: invitation_count, format: invited_label_of }
                }
            }
            ul { aria_label: "Members",
                for row in member_rows {
                    MemberRow {
                        key: "{row.key}",
                        member: row.item,
                        is_last_manager: is_last_manager_of(&member_list, row.item),
                        presence: row.presence,
                        motion,
                        members,
                    }
                }
                for row in invitation_rows {
                    InvitationRow {
                        key: "{row.key}",
                        invitation: row.item,
                        presence: row.presence,
                        motion,
                        invitations,
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
