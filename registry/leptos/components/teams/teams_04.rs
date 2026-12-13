use leptos::prelude::*;
use ndekoui_leptos::icons::{MailIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::collapse::row_collapse_of;
use super::parts::people::{MEMBERS, Member, Role};
use super::parts::presence_avatar::{PresenceAvatar, PresenceSize};
use super::parts::role_menu::{RoleMenu, RoleTrigger};
use super::parts::sliding_count::SlidingCount;
use super::parts::teams::member_count_label_of;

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

/// The member with `member_id` as the list has them now, or `fallback`
/// once they have left it.
fn member_now(members: &[Member], member_id: &str, fallback: Member) -> Member {
    let found = members.iter().find(|member| member.id == member_id);
    found.copied().unwrap_or(fallback)
}

/// Whether the member is the only manager of the team.
fn is_last_manager_of(members: &[Member], member: Member) -> bool {
    let is_manager = member.role == Role::Manager;
    let has_one_manager = manager_count_of(members) == 1;
    is_manager && has_one_manager
}

/// You leave a team from its settings, never by removing yourself from the
/// list.
fn removal_of(member: Member, remove: Callback<()>) -> Option<Callback<()>> {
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
    first: Member,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    members: RwSignal<Vec<Member>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let member_id = first.id;
    // The member as they are now, or as they last were once they leave.
    let member = Memo::new(move |previous: Option<&Member>| {
        let fallback = previous.copied().unwrap_or(first);
        members.with(|list| member_now(list, member_id, fallback))
    });
    let role = Signal::derive(move || member.get().role);
    let is_last_manager = Signal::derive(move || {
        let current = member.get();
        members.with(|list| is_last_manager_of(list, current))
    });
    let change_role = Callback::new(move |role: Role| {
        members.update(|list| with_role(list, member_id, role));
    });
    let remove = Callback::new(move |()| {
        members.update(|list| list.retain(|member| member.id != member_id));
    });
    let badge = first.is_you.then(|| {
        view! { <Badge variant=BadgeVariant::Secondary>"You"</Badge> }
    });
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-center gap-3 py-2">
                <PresenceAvatar member=first size=PresenceSize::Sm />
                <div class="min-w-0 flex-1">
                    <p class="flex items-center gap-1.5 text-[13px] leading-5 font-medium">
                        <span class="truncate">{first.name}</span>
                        {badge}
                    </p>
                    <p class="text-muted-foreground truncate text-xs">{first.email}</p>
                </div>
                <RoleMenu
                    role=role
                    member_name=first.name
                    is_last_manager=is_last_manager
                    on_change=change_role
                    on_remove=removal_of(first, remove)
                    trigger=RoleTrigger::Text
                />
            </div>
        </li>
    }
}

/// An invite that has not been taken yet, with a way to revoke it.
#[component]
fn InvitationRow(
    invitation: Invitation,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    invitations: RwSignal<Vec<Invitation>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let revoke = move |_| {
        invitations.update(|list| list.retain(|candidate| candidate.id != invitation.id));
    };
    let revoke_label = format!("Revoke the invite to {}", invitation.email);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-center gap-3 py-2">
                <span class="hairline-border text-muted-foreground border-foreground/25 flex size-7 shrink-0 items-center justify-center rounded-full border-dashed">
                    <MailIcon class="size-3.5" />
                </span>
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] leading-5 font-medium">{invitation.email}</p>
                    <p class="text-muted-foreground truncate text-xs">{invitation.sent_label}</p>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-label=revoke_label
                    on_click=revoke
                    class="text-muted-foreground"
                >
                    <XIcon />
                    "Revoke"
                </Button>
            </div>
        </li>
    }
}

/// The members of a team with a role menu on each row, a last manager who
/// cannot step down, and a pending invite to revoke.
#[component]
pub fn Teams04() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let title_id = use_id();
    let members = RwSignal::new(initial_members());
    let invitations = RwSignal::new(INITIAL_INVITATIONS.to_vec());
    let motion = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let member_count = Signal::derive(move || members.with(Vec::len));
    let invitation_count = Signal::derive(move || invitations.with(Vec::len));
    let member_rows = use_presence_list(members, member_key_of, PresenceMode::Sync);
    let invitation_rows = use_presence_list(invitations, invitation_key_of, PresenceMode::Sync);
    let labelled_by = title_id.clone();
    view! {
        <section
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border w-full max-w-[30rem] rounded-xl px-4 pt-3.5 pb-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex items-baseline justify-between gap-3 pb-1">
                <h3 id=title_id class="text-sm font-medium">
                    "Members of Atlas Redesign"
                </h3>
                <p class="text-muted-foreground flex gap-1 text-xs">
                    <SlidingCount value=member_count format=member_count_label_of />
                    <span aria-hidden="true">"·"</span>
                    <SlidingCount value=invitation_count format=invited_label_of />
                </p>
            </header>
            <ul aria-label="Members">
                <For each=move || member_rows.rows() key=|row| row.key let:row>
                    <MemberRow
                        first=row.item
                        presence=row.presence
                        motion=motion
                        members=members
                    />
                </For>
                <For each=move || invitation_rows.rows() key=|row| row.key let:row>
                    <InvitationRow
                        invitation=row.item
                        presence=row.presence
                        motion=motion
                        invitations=invitations
                    />
                </For>
            </ul>
        </section>
    }
}
