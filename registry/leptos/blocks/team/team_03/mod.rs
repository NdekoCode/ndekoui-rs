pub mod data;
pub mod email_chips_field;
pub mod invitation_list;
pub mod invite_sheet;

use leptos::prelude::*;
use ndekoui_leptos::icons::{MailIcon, UserRoundPlusIcon};
use ndekoui_leptos::motion::{
    PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_id;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{
    CURRENT_USER_NAME, Invitation, MEMBERS, Member, Role, TEAM_NAME, first_invitations,
    role_label_of,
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

fn slot_key_of(has_invitations: bool) -> &'static str {
    if has_invitations {
        return LIST_KEY;
    }
    EMPTY_KEY
}

/// The list as it is, or as it last held someone while it fades out.
fn kept_of(previous: Option<&Vec<Invitation>>, current: Vec<Invitation>) -> Vec<Invitation> {
    if !current.is_empty() {
        return current;
    }
    let Some(previous) = previous else {
        return current;
    };
    previous.clone()
}

fn member_row_of(member: &Member) -> impl IntoView {
    let role_label = role_label_of(member.role);
    view! {
        <li class="flex min-h-14 items-center gap-3 px-3 py-2.5">
            <Avatar seed=member.name />
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <p class="truncate text-[13px] font-medium">{member.name}</p>
                <p class="text-muted-foreground truncate text-xs">{member.email}</p>
            </div>
            <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                {role_label}
            </Badge>
        </li>
    }
}

/// The pending list or its empty state, crossfading as the last invitation
/// goes or the first one comes.
#[component]
fn PendingSlot(
    shown: &'static str,
    presence: PresenceRow,
    invitations: RwSignal<Vec<Invitation>>,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
    on_invite: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, SWITCH);
    if shown == EMPTY_KEY {
        let invite = move |_| on_invite.run(());
        return view! {
            <div class=EMPTY style=move || presence.style() node_ref=presence.node()>
                <div class="flex flex-col gap-1">
                    <p class="text-sm font-medium">"No pending invitation"</p>
                    <p class="text-muted-foreground text-[13px]">
                        "Everyone you invited has joined or the invitation was revoked"
                    </p>
                </div>
                <Button variant=ButtonVariant::Outline on_click=invite>
                    "Invite people"
                </Button>
            </div>
        }
        .into_any();
    }
    let kept = Memo::new(move |previous: Option<&Vec<Invitation>>| {
        let current = invitations.get();
        kept_of(previous, current)
    });
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <InvitationList invitations=kept on_resend=on_resend on_revoke=on_revoke />
        </div>
    }
    .into_any()
}

/// The invitations still waiting, with their count.
#[component]
fn PendingSection(
    invitations: RwSignal<Vec<Invitation>>,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
    on_invite: Callback<()>,
) -> impl IntoView {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    let count = move || invitations.with(Vec::len);
    let slot_key = Signal::derive(move || {
        let has_invitations = invitations.with(|list| !list.is_empty());
        slot_key_of(has_invitations)
    });
    let slots = use_swap(slot_key, |key: &&'static str| *key);
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-3">
            <div class="flex items-baseline gap-2">
                <h2 id=heading_id class="text-sm font-medium">
                    "Pending invitations"
                </h2>
                <span class="text-muted-foreground text-xs tabular-nums">{count}</span>
            </div>
            <AnimatedSize>
                <div class="relative">
                    <For each=move || slots.rows() key=|row| row.key let:row>
                        <PendingSlot
                            shown=row.item
                            presence=row.presence
                            invitations=invitations
                            on_resend=on_resend
                            on_revoke=on_revoke
                            on_invite=on_invite
                        />
                    </For>
                </div>
            </AnimatedSize>
        </section>
    }
}

/// The people already in the team.
#[component]
fn MembersSection() -> impl IntoView {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    let member_count = MEMBERS.len();
    let rows = move || {
        let rows = MEMBERS.iter().map(member_row_of);
        rows.collect_view()
    };
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-3">
            <div class="flex items-baseline gap-2">
                <h2 id=heading_id class="text-sm font-medium">
                    "Members"
                </h2>
                <span class="text-muted-foreground text-xs tabular-nums">{member_count}</span>
            </div>
            <ul class=LIST_SURFACE>{rows}</ul>
        </section>
    }
}

/// A team's people and the invitations still waiting, with a sheet that
/// invites more: each address becomes a chip, sending morphs its button,
/// and the Invited tab lists what was sent.
#[component]
pub fn Team03() -> impl IntoView {
    let invitations = RwSignal::new(first_invitations());
    let is_sheet_open = RwSignal::new(false);
    let sheet_tab = RwSignal::new(InviteTab::Invite);
    let title = format!("{TEAM_NAME} team");
    let counts_text = move || {
        let pending_count = invitations.with(Vec::len);
        let member_text = count_label(MEMBERS.len(), "member", "members");
        let pending_text = count_label(pending_count, "pending invitation", "pending invitations");
        format!("{member_text} · {pending_text}")
    };
    let open_invite = Callback::new(move |()| {
        sheet_tab.set(InviteTab::Invite);
        is_sheet_open.set(true);
    });
    let open_invited = move |_| {
        sheet_tab.set(InviteTab::Invited);
        is_sheet_open.set(true);
    };
    let invite = move |_| open_invite.run(());
    let send = Callback::new(move |(emails, role): (Vec<String>, Role)| {
        invitations.update(|list| *list = with_created(list, &emails, role));
    });
    let resend = Callback::new(move |invitation_id: String| {
        invitations.update(|list| mark_resent(list, &invitation_id));
    });
    let revoke = Callback::new(move |invitation_id: String| {
        invitations.update(|list| list.retain(|invitation| invitation.id != invitation_id));
    });
    let change_open = Callback::new(move |open: bool| is_sheet_open.set(open));
    let change_tab = Callback::new(move |tab: InviteTab| sheet_tab.set(tab));
    view! {
        <div class="bg-background text-foreground flex min-h-dvh w-full flex-col">
            <div class="hairline-b border-border flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6">
                <div class="flex min-w-0 items-baseline gap-2">
                    <h1 class="truncate text-lg font-semibold">{title}</h1>
                    <span class="text-muted-foreground text-xs tabular-nums">{counts_text}</span>
                </div>
                <div class="ml-auto flex items-center gap-2">
                    <Button
                        variant=ButtonVariant::Outline
                        on_click=open_invited
                        class="hidden sm:inline-flex"
                    >
                        <MailIcon />
                        "Invited"
                    </Button>
                    <Button on_click=invite>
                        <UserRoundPlusIcon />
                        "Invite people"
                    </Button>
                </div>
            </div>
            <div class="mx-auto flex w-full max-w-3xl flex-col gap-8 px-4 py-6 md:px-6">
                <PendingSection
                    invitations=invitations
                    on_resend=resend
                    on_revoke=revoke
                    on_invite=open_invite
                />
                <MembersSection />
            </div>
            <InviteSheet
                open=is_sheet_open
                on_open_change=change_open
                tab=sheet_tab
                on_tab_change=change_tab
                team_name=TEAM_NAME
                members=MEMBERS
                invitations=invitations
                on_send=send
                on_resend=resend
                on_revoke=revoke
            />
        </div>
    }
}
