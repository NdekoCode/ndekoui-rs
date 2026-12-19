pub mod data;
pub mod email_chips_field;
pub mod invitation_list;
pub mod invite_sheet;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MailIcon, UserRoundPlusIcon};
use ndekoui_dioxus::motion::{
    PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_id;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{
    CURRENT_USER_NAME, Invitation, MEMBERS, Role, TEAM_NAME, first_invitations, role_label_of,
};
use self::invitation_list::{InvitationList, LIST_SURFACE};
use self::invite_sheet::{InviteSheet, InviteTab};

const SWITCH_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const SWITCH_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const SWITCH: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWITCH_IN,
    delay: 0.0,
    exit_transition: SWITCH_OUT,
    exit_delay: 0.0,
};

const LIST_KEY: &str = "list";

const EMPTY_KEY: &str = "empty";

const EMPTY: &str = "hairline-border border-foreground/20 flex flex-col items-center gap-3 rounded-xl border-dashed px-4 py-10 text-center";

fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

fn invitation_of(email: &str, role: Role) -> Invitation {
    Invitation {
        id: format!("invite-{email}"),
        email: email.to_string(),
        role,
        invited_by: CURRENT_USER_NAME,
        sent_label: "Sent just now",
    }
}

/// The new invitations first, then the ones already waiting.
fn with_created(previous: &[Invitation], emails: &[String], role: Role) -> Vec<Invitation> {
    let mut next = Vec::new();
    for email in emails {
        next.push(invitation_of(email, role));
    }
    next.extend_from_slice(previous);
    next
}

fn mark_resent(invitations: &mut [Invitation], invitation_id: &str) {
    for invitation in invitations.iter_mut() {
        if invitation.id == invitation_id {
            invitation.sent_label = "Sent again just now";
        }
    }
}

/// The list while it holds someone, the empty state once it holds no one.
/// The list keeps its last rows while it fades out.
fn slot_key_of(invitations: &[Invitation]) -> &'static str {
    if invitations.is_empty() {
        return EMPTY_KEY;
    }
    LIST_KEY
}

/// The pending list or its empty state, crossfading as the last invitation
/// goes or the first one comes.
#[component]
fn PendingSlot(
    slot: &'static str,
    invitations: Vec<Invitation>,
    presence: PresenceRow,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
    on_invite: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, SWITCH);
    if slot == EMPTY_KEY {
        return rsx! {
            div {
                class: EMPTY,
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                div { class: "flex flex-col gap-1",
                    p { class: "text-sm font-medium", "No pending invitation" }
                    p { class: "text-muted-foreground text-[13px]",
                        "Everyone you invited has joined or the invitation was revoked"
                    }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_invite.call(()),
                    "Invite people"
                }
            }
        };
    }
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            InvitationList { invitations, on_resend, on_revoke }
        }
    }
}

/// The invitations still waiting, with their count.
#[component]
fn PendingSection(
    invitations: Vec<Invitation>,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
    on_invite: EventHandler<()>,
) -> Element {
    let heading_id = use_id();
    let count = invitations.len();
    let slots = use_swap(&invitations, |list: &Vec<Invitation>| slot_key_of(list));
    let slot_rows = slots.rows();
    rsx! {
        section { aria_labelledby: "{heading_id}", class: "flex flex-col gap-3",
            div { class: "flex items-baseline gap-2",
                h2 { id: "{heading_id}", class: "text-sm font-medium", "Pending invitations" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{count}" }
            }
            AnimatedSize {
                div { class: "relative",
                    for row in slot_rows {
                        PendingSlot {
                            key: "{row.key}",
                            slot: row.key,
                            invitations: row.item,
                            presence: row.presence,
                            on_resend,
                            on_revoke,
                            on_invite,
                        }
                    }
                }
            }
        }
    }
}

/// The people already in the team.
#[component]
fn MembersSection() -> Element {
    let heading_id = use_id();
    let member_count = MEMBERS.len();
    rsx! {
        section { aria_labelledby: "{heading_id}", class: "flex flex-col gap-3",
            div { class: "flex items-baseline gap-2",
                h2 { id: "{heading_id}", class: "text-sm font-medium", "Members" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{member_count}" }
            }
            ul { class: LIST_SURFACE,
                for member in MEMBERS {
                    li {
                        key: "{member.email}",
                        class: "flex min-h-14 items-center gap-3 px-3 py-2.5",
                        Avatar { seed: member.name }
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            p { class: "truncate text-[13px] font-medium", "{member.name}" }
                            p { class: "text-muted-foreground truncate text-xs", "{member.email}" }
                        }
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "text-muted-foreground",
                            {role_label_of(member.role)}
                        }
                    }
                }
            }
        }
    }
}

/// A team's people and the invitations still waiting, with a sheet that
/// invites more: each address becomes a chip, sending morphs its button,
/// and the Invited tab lists what was sent.
#[component]
pub fn Team03() -> Element {
    let mut invitations = use_signal(first_invitations);
    let mut is_sheet_open = use_signal(|| false);
    let mut sheet_tab = use_signal(|| InviteTab::Invite);
    let listed = invitations();
    let pending_count = listed.len();
    let member_text = count_label(MEMBERS.len(), "member", "members");
    let pending_text = count_label(pending_count, "pending invitation", "pending invitations");
    let mut open_invite = move || {
        sheet_tab.set(InviteTab::Invite);
        is_sheet_open.set(true);
    };
    let open_invited = move |_| {
        sheet_tab.set(InviteTab::Invited);
        is_sheet_open.set(true);
    };
    let send = move |(emails, role): (Vec<String>, Role)| {
        let next = with_created(&invitations.peek(), &emails, role);
        invitations.set(next);
    };
    let resend = move |invitation_id: String| {
        mark_resent(&mut invitations.write(), &invitation_id);
    };
    let revoke = move |invitation_id: String| {
        let mut list = invitations.write();
        list.retain(|invitation| invitation.id != invitation_id);
    };
    rsx! {
        div { class: "bg-background text-foreground flex min-h-dvh w-full flex-col",
            div { class: "hairline-b border-border flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6",
                div { class: "flex min-w-0 items-baseline gap-2",
                    h1 { class: "truncate text-lg font-semibold", "{TEAM_NAME} team" }
                    span { class: "text-muted-foreground text-xs tabular-nums",
                        "{member_text} · {pending_text}"
                    }
                }
                div { class: "ml-auto flex items-center gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: open_invited,
                        class: "hidden sm:inline-flex",
                        MailIcon {}
                        "Invited"
                    }
                    Button { onclick: move |_| open_invite(),
                        UserRoundPlusIcon {}
                        "Invite people"
                    }
                }
            }
            div { class: "mx-auto flex w-full max-w-3xl flex-col gap-8 px-4 py-6 md:px-6",
                PendingSection {
                    invitations: listed,
                    on_resend: resend,
                    on_revoke: revoke,
                    on_invite: move |()| open_invite(),
                }
                MembersSection {}
            }
            InviteSheet {
                open: is_sheet_open(),
                on_open_change: move |open: bool| is_sheet_open.set(open),
                tab: sheet_tab(),
                on_tab_change: move |tab: InviteTab| sheet_tab.set(tab),
                team_name: TEAM_NAME,
                members: MEMBERS,
                invitations,
                on_send: send,
                on_resend: resend,
                on_revoke: revoke,
            }
        }
    }
}
