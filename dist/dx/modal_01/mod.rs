use std::borrow::Cow;

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    AlertCircleIcon, CheckIcon, ChevronDownIcon, ClockIcon, InfoIcon, LoaderCircleIcon, SendIcon,
    TrashIcon, UsersRoundIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::time::wait_ms;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chip::Chip;
use crate::components::kbd::Kbd;

use self::parts::action_button::{
    ActionButton, ActionLabels, ActionState, key_of, use_timed_action,
};
use self::parts::address_field::{AddressField, chips_of};
use self::parts::invite_emails::{
    AddressContext, AddressEntry, AddressState, count_of, is_sendable, merge_addresses,
    split_addresses, state_of_address,
};
use self::parts::modal_frame::{
    ModalDescription, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use self::parts::motion::{SwapKind, row_variants_of};
use self::parts::people::{PEOPLE, TEAM_NAME};
use self::parts::person_avatar::PendingAvatar;
use self::parts::role_select::{RoleSelect, TEAM_ROLES};
use self::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InvitationState {
    Pending,
    Expired,
}

impl InvitationState {
    fn value(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Expired => "expired",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Expired => "Expired",
        }
    }

    fn color(self) -> &'static str {
        match self {
            Self::Pending => "var(--warning)",
            Self::Expired => "var(--destructive)",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Invitation {
    id: String,
    email: String,
    role: &'static str,
    state: InvitationState,
    line: String,
}

/// A summary line under the field: how many addresses are in a state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SummaryLine {
    state: AddressState,
    count: usize,
}

const SHOWN_INVITATIONS: usize = 4;

const REVOKE_ARMED_MS: u64 = 4000;

const FRESH_EXPIRY: &str = "Expires in 7 days";

const FIRST_ROLE: &str = "member";

const FIRST_ADDRESSES: [&str; 4] = [
    "ada.lindqvist@lattice.example",
    "kofi.mensah@lattice.example",
    "priya@lattice.example",
    "bruno@lattice",
];

const SUMMARY_ORDER: [AddressState; 3] = [
    AddressState::Invalid,
    AddressState::Member,
    AddressState::Pending,
];

const INVITATION_LIST: &str = "bg-card hairline-ring ring-border overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const MORE_BUTTON: &str = "text-muted-foreground hover:bg-foreground/[0.03] hover:text-foreground focus-visible:bg-foreground/[0.03] flex h-9 w-full cursor-pointer items-center gap-2 px-3 text-left text-xs font-medium transition-colors duration-150 outline-none";

const MORE_CHEVRON: &str = "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";

const REVOKE_ARMED: &str =
    "text-destructive-ink hover:bg-destructive/10 hover:text-destructive-ink";

const RESEND: &str = "text-muted-foreground hover:text-foreground";

const RESEND_DONE: &str = "text-success-foreground hover:text-success-foreground";

const TEAM_GEM: &str =
    "gem-plate flex size-4 items-center justify-center rounded-[4px] [--gem:var(--primary)]";

fn invitation_from(
    id: &str,
    email: &str,
    role: &'static str,
    state: InvitationState,
    line: &str,
) -> Invitation {
    Invitation {
        id: id.to_string(),
        email: email.to_string(),
        role,
        state,
        line: line.to_string(),
    }
}

fn first_invitations() -> Vec<Invitation> {
    vec![
        invitation_from(
            "invite-noor",
            "noor.haddad@lattice.example",
            "member",
            InvitationState::Pending,
            "Invited Nov 3 · Expires in 5 days",
        ),
        invitation_from(
            "invite-kofi",
            "kofi.mensah@lattice.example",
            "manager",
            InvitationState::Pending,
            "Invited this morning · Expires in 7 days",
        ),
        invitation_from(
            "invite-ines",
            "ines.carvalho@northfield.example",
            "member",
            InvitationState::Expired,
            "Expired Nov 2",
        ),
        invitation_from(
            "invite-yuki",
            "yuki.tanaka@lattice.example",
            "member",
            InvitationState::Pending,
            "Invited Oct 31 · Expires tomorrow",
        ),
        invitation_from(
            "invite-omar",
            "omar.farouk@lattice.example",
            "admin",
            InvitationState::Expired,
            "Expired Oct 28",
        ),
    ]
}

fn first_addresses() -> Vec<String> {
    let addresses = FIRST_ADDRESSES.iter().map(|address| address.to_string());
    addresses.collect()
}

fn member_emails() -> Vec<&'static str> {
    let emails = PEOPLE.iter().map(|person| person.email);
    emails.collect()
}

fn role_label_of(role: &'static str) -> &'static str {
    let mut candidates = TEAM_ROLES.iter();
    let option = candidates.find(|candidate| candidate.value == role);
    option.map_or(role, |option| option.label)
}

fn summary_line_of(state: AddressState, count: usize) -> String {
    let is_one = count == 1;
    if state == AddressState::Invalid {
        if is_one {
            return "1 address is not valid. Fix or remove it".to_string();
        }
        return format!("{count} addresses are not valid. Fix or remove them");
    }
    if state == AddressState::Member {
        if is_one {
            return "1 person is already in the team and is skipped".to_string();
        }
        return format!("{count} people are already in the team and are skipped");
    }
    if is_one {
        return "1 person was already invited and gets the e-mail again".to_string();
    }
    format!("{count} people were already invited and get the e-mail again")
}

fn summary_class_of(state: AddressState) -> &'static str {
    if state == AddressState::Invalid {
        return "text-destructive-ink";
    }
    ""
}

fn invite_label_of(count: usize) -> String {
    if count > 1 {
        return format!("Invite {count}");
    }
    "Invite".to_string()
}

fn invite_labels_of(count: usize) -> ActionLabels {
    ActionLabels {
        idle: Cow::Owned(invite_label_of(count)),
        working: Cow::Borrowed("Sending"),
        done: Cow::Borrowed("Sent"),
    }
}

fn more_label_of(is_expanded: bool, hidden_count: usize) -> String {
    if is_expanded {
        return "Show less".to_string();
    }
    format!("Show {hidden_count} more")
}

fn invitation_of(email: &str, role: &'static str) -> Invitation {
    Invitation {
        id: format!("invite-{email}"),
        email: email.to_string(),
        role,
        state: InvitationState::Pending,
        line: format!("Invited just now · {FRESH_EXPIRY}"),
    }
}

fn resent_of(invitation: &Invitation) -> Invitation {
    Invitation {
        state: InvitationState::Pending,
        line: format!("Sent again just now · {FRESH_EXPIRY}"),
        ..invitation.clone()
    }
}

fn entry_of(email: &str, context: &AddressContext) -> AddressEntry {
    AddressEntry {
        email: email.to_string(),
        state: state_of_address(email, context),
    }
}

/// What sending will do with each address, knowing the team and the
/// invitations sent.
fn entries_of(addresses: &[String], invitations: &[Invitation]) -> Vec<AddressEntry> {
    let members = member_emails();
    let pending: Vec<&str> = invitations
        .iter()
        .map(|invitation| invitation.email.as_str())
        .collect();
    let context = AddressContext {
        member_emails: &members,
        pending_emails: &pending,
    };
    let entries = addresses.iter().map(|email| entry_of(email, &context));
    entries.collect()
}

fn sendable_of(entries: &[AddressEntry]) -> Vec<AddressEntry> {
    let sendable = entries.iter().filter(|entry| is_sendable(entry.state));
    sendable.cloned().collect()
}

fn summary_lines_of(entries: &[AddressEntry]) -> Vec<SummaryLine> {
    let all = SUMMARY_ORDER.iter().map(|state| SummaryLine {
        state: *state,
        count: count_of(entries, *state),
    });
    let shown = all.filter(|line| line.count > 0);
    shown.collect()
}

fn emails_in_state(sendable: &[AddressEntry], state: AddressState) -> Vec<String> {
    let in_state = sendable.iter().filter(|entry| entry.state == state);
    let emails = in_state.map(|entry| entry.email.clone());
    emails.collect()
}

fn refreshed_of(invitation: &Invitation, resent_emails: &[String]) -> Invitation {
    let is_resent = resent_emails.contains(&invitation.email);
    if !is_resent {
        return invitation.clone();
    }
    resent_of(invitation)
}

/// The invitations once `sendable` is sent: new ones first, the pending
/// ones sent again.
fn invitations_after_send(
    previous: &[Invitation],
    sendable: &[AddressEntry],
    role: &'static str,
) -> Vec<Invitation> {
    let new_emails = emails_in_state(sendable, AddressState::New);
    let resent_emails = emails_in_state(sendable, AddressState::Pending);
    let created = new_emails.iter().map(|email| invitation_of(email, role));
    let refreshed = previous
        .iter()
        .map(|invitation| refreshed_of(invitation, &resent_emails));
    let all = created.chain(refreshed);
    all.collect()
}

fn addresses_after_send(previous: &[String], sendable: &[AddressEntry]) -> Vec<String> {
    let sent = sendable.iter().map(|entry| entry.email.as_str());
    let sent_emails: Vec<&str> = sent.collect();
    let left = previous
        .iter()
        .filter(|email| !sent_emails.contains(&email.as_str()));
    left.cloned().collect()
}

fn resent_in(previous: &[Invitation], invitation_id: &str) -> Vec<Invitation> {
    let updated = previous.iter().map(|invitation| {
        if invitation.id != invitation_id {
            return invitation.clone();
        }
        resent_of(invitation)
    });
    updated.collect()
}

fn shown_invitations_of(invitations: &[Invitation], is_expanded: bool) -> Vec<Invitation> {
    if is_expanded {
        return invitations.to_vec();
    }
    let first = invitations.iter().take(SHOWN_INVITATIONS);
    first.cloned().collect()
}

fn hidden_count_of(invitations: &[Invitation]) -> usize {
    invitations.len().saturating_sub(SHOWN_INVITATIONS)
}

fn row_line_of(invitation: &Invitation) -> String {
    let role_label = role_label_of(invitation.role);
    format!("{role_label} · {}", invitation.line)
}

fn resend_class_of(is_done: bool) -> String {
    if is_done {
        return cn(&[RESEND, RESEND_DONE]);
    }
    cn(&[RESEND])
}

fn chevron_class_of(is_expanded: bool) -> String {
    if is_expanded {
        return cn(&[MORE_CHEVRON, "rotate-180"]);
    }
    cn(&[MORE_CHEVRON])
}

fn team_line() -> String {
    format!("{TEAM_NAME} team")
}

fn count_value_of(count: usize) -> f64 {
    count as f64
}

/// Disarms the revoke button after a while.
async fn disarm_later(mut is_armed: Signal<bool>) {
    wait_ms(REVOKE_ARMED_MS).await;
    is_armed.set(false);
}

#[component]
fn TeamContext() -> Element {
    rsx! {
        span { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
            span { class: TEAM_GEM,
                UsersRoundIcon { class: "size-2.5", stroke_width: 2.5 }
            }
            "{team_line()}"
        }
    }
}

fn state_glyph_of(state: InvitationState) -> Element {
    match state {
        InvitationState::Pending => rsx! {
            ClockIcon { stroke_width: 2.25 }
        },
        InvitationState::Expired => rsx! {
            AlertCircleIcon { stroke_width: 2.25 }
        },
    }
}

#[component]
fn StateChip(state: InvitationState) -> Element {
    rsx! {
        Swap { swap_key: state.value().to_string(), kind: SwapKind::Label,
            Chip { color: state.color(), class: "h-5",
                {state_glyph_of(state)}
                "{state.label()}"
            }
        }
    }
}

#[component]
fn RevokeButton(email: String, on_revoke: EventHandler<()>) -> Element {
    let mut is_armed = use_signal(|| false);
    let mut timer = use_signal(|| None::<Task>);
    let revoke_label = format!("Revoke the invitation sent to {email}");
    let mut disarm = move || {
        is_armed.set(false);
        let running = timer.take();
        if let Some(task) = running {
            task.cancel();
        }
    };
    let arm = move |_| {
        is_armed.set(true);
        let task = spawn(disarm_later(is_armed));
        timer.set(Some(task));
    };
    let focus_on_mount = move |event: MountedEvent| {
        spawn(async move {
            let _ = event.data().set_focus(true).await;
        });
    };
    if is_armed() {
        return rsx! {
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onmounted: focus_on_mount,
                onclick: move |_| on_revoke.call(()),
                onblur: move |_| disarm(),
                class: REVOKE_ARMED,
                "Revoke"
            }
        };
    }
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: revoke_label,
            onclick: arm,
            class: "text-muted-foreground hover:text-destructive-ink",
            TrashIcon {}
        }
    }
}

fn resend_glyph_of(state: ActionState) -> Element {
    match state {
        ActionState::Working => rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        },
        ActionState::Done => rsx! {
            CheckIcon {}
        },
        ActionState::Idle => rsx! {
            SendIcon {}
        },
    }
}

#[component]
fn ResendButton(email: String, on_resend: EventHandler<()>) -> Element {
    let action = use_timed_action();
    let state = action.state();
    let is_working = state == ActionState::Working;
    let is_done = state == ActionState::Done;
    let resend_label = format!("Send the invitation to {email} again");
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: resend_label,
            aria_busy: is_working.to_string(),
            onclick: move |_| action.run(move || on_resend.call(())),
            class: resend_class_of(is_done),
            Swap { swap_key: key_of(state).to_string(), {resend_glyph_of(state)} }
        }
    }
}

#[component]
fn InvitationRow(
    invitation: Invitation,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let row_line = row_line_of(&invitation);
    let resend_id = invitation.id.clone();
    let revoke_id = invitation.id.clone();
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex min-h-14 items-center gap-3 py-2 pr-1.5 pl-3",
                PendingAvatar {}
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    p { class: "truncate text-[13px] leading-tight font-medium", "{invitation.email}" }
                    Swap {
                        swap_key: invitation.line.clone(),
                        kind: SwapKind::Label,
                        class: "text-muted-foreground flex min-w-0 text-xs leading-tight",
                        content_class: "max-w-full min-w-0",
                        span { class: "truncate", "{row_line}" }
                    }
                }
                StateChip { state: invitation.state }
                div { class: "flex shrink-0 items-center",
                    ResendButton {
                        email: invitation.email.clone(),
                        on_resend: move |_| on_resend.call(resend_id.clone()),
                    }
                    RevokeButton {
                        email: invitation.email.clone(),
                        on_revoke: move |_| on_revoke.call(revoke_id.clone()),
                    }
                }
            }
        }
    }
}

/// The rows shown; they open and close as invitations come and go. It
/// mounts with the list, so the rows there then do not open.
#[component]
fn InvitationRows(
    shown: Vec<Invitation>,
    motion: PresenceMotion,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    let list = use_presence_list(
        &shown,
        |invitation: &Invitation| invitation.id.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    rsx! {
        ul { class: "flex flex-col py-1",
            for row in rows {
                InvitationRow {
                    key: "{row.key}",
                    invitation: row.item,
                    presence: row.presence,
                    motion,
                    on_resend,
                    on_revoke,
                }
            }
        }
    }
}

#[component]
fn PendingList(
    invitations: Vec<Invitation>,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    let mut is_expanded = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = row_variants_of(should_reduce_motion());
    let heading_id = use_id();
    let hidden_count = hidden_count_of(&invitations);
    let can_expand = hidden_count > 0;
    let has_invitations = !invitations.is_empty();
    let expanded = is_expanded();
    let shown = shown_invitations_of(&invitations, expanded);
    let more_label = more_label_of(expanded, hidden_count);
    let count_value = count_value_of(invitations.len());
    if !has_invitations {
        return rsx! {
            p { class: "text-muted-foreground text-xs", "Nobody is waiting to join the team" }
        };
    }
    rsx! {
        section { aria_labelledby: "{heading_id}", class: "flex flex-col gap-2",
            div { class: "flex items-center gap-2",
                h3 {
                    id: "{heading_id}",
                    class: "text-muted-foreground text-xs font-medium",
                    "Pending invitations"
                }
                Kbd {
                    MotionNumber { value: count_value }
                }
            }
            div { class: INVITATION_LIST,
                InvitationRows {
                    shown,
                    motion: row_variants,
                    on_resend,
                    on_revoke,
                }
                if can_expand {
                    button {
                        r#type: "button",
                        aria_expanded: expanded.to_string(),
                        onclick: move |_| is_expanded.set(!expanded),
                        class: MORE_BUTTON,
                        ChevronDownIcon { class: chevron_class_of(expanded) }
                        Swap {
                            swap_key: more_label.clone(),
                            kind: SwapKind::Label,
                            "{more_label}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn InvitePeople() -> Element {
    let mut addresses = use_signal(first_addresses);
    let mut role = use_signal(|| FIRST_ROLE);
    let mut invitations = use_signal(first_invitations);
    let action = use_timed_action();
    let summary_id = use_id();
    let entries = entries_of(&addresses.read(), &invitations.read());
    let sendable = sendable_of(&entries);
    let sendable_count = sendable.len();
    let has_invalid = count_of(&entries, AddressState::Invalid) > 0;
    let is_send_disabled = sendable_count == 0;
    let summary_lines = summary_lines_of(&entries);
    let has_summary = !summary_lines.is_empty();
    let chips = chips_of(&entries);
    let current_role = role();
    let shown_invitations = invitations();
    // Sends what the field held when the user asked, as the click saw it.
    let start_send = move |sent: Vec<AddressEntry>| {
        if sent.is_empty() {
            return;
        }
        action.run(move || {
            let next_invitations = invitations_after_send(&invitations.peek(), &sent, current_role);
            invitations.set(next_invitations);
            let next_addresses = addresses_after_send(&addresses.peek(), &sent);
            addresses.set(next_addresses);
        });
    };
    let sent_on_submit = sendable.clone();
    let send = move |event: FormEvent| {
        event.prevent_default();
        start_send(sent_on_submit.clone());
    };
    let sent_on_shortcut = sendable.clone();
    rsx! {
        ModalHeader {
            TeamContext {}
            ModalTitle { "Invite people" }
            ModalDescription { "They get an e-mail with a link to join the team" }
        }
        form {
            onsubmit: send,
            autocomplete: "off",
            class: "flex flex-col gap-2",
            div { class: "flex items-start gap-2",
                AddressField {
                    label: "E-mail addresses",
                    chips,
                    on_add: move |text: String| {
                        let added = split_addresses(&text);
                        let merged = merge_addresses(&addresses.peek(), &added);
                        addresses.set(merged);
                    },
                    on_remove: move |email: String| addresses.write().retain(|item| *item != email),
                    on_submit_shortcut: move |_| start_send(sent_on_shortcut.clone()),
                    described_by: summary_id.clone(),
                    is_invalid: has_invalid,
                    class: "flex-1",
                    trailing: rsx! {
                        RoleSelect {
                            label: "Role of the people invited",
                            value: current_role,
                            options: TEAM_ROLES,
                            on_value_change: move |next: &'static str| role.set(next),
                        }
                    },
                }
                ActionButton {
                    r#type: "submit",
                    size: ButtonSize::Lg,
                    state: action.state(),
                    disabled: is_send_disabled,
                    idle_icon: rsx! {
                        SendIcon {}
                    },
                    labels: invite_labels_of(sendable_count),
                }
            }
            AnimatedSize {
                div { id: "{summary_id}", class: "flex flex-col gap-1",
                    p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        InfoIcon { class: "size-3.5 shrink-0" }
                        "Press Enter or a comma after each address, or paste a list"
                    }
                    if has_summary {
                        ul { class: "text-muted-foreground flex flex-col gap-0.5 pl-5 text-xs",
                            for line in summary_lines {
                                li {
                                    key: "{line.state:?}",
                                    class: summary_class_of(line.state),
                                    "{summary_line_of(line.state, line.count)}"
                                }
                            }
                        }
                    }
                }
            }
        }
        PendingList {
            invitations: shown_invitations,
            on_resend: move |invitation_id: String| {
                let next = resent_in(&invitations.peek(), &invitation_id);
                invitations.set(next);
            },
            on_revoke: move |invitation_id: String| {
                invitations.write().retain(|invitation| invitation.id != invitation_id);
            },
        }
    }
}

fn invite_people(_: ()) -> Element {
    rsx! {
        InvitePeople {}
    }
}

/// Invite many people at once: each address is tinted by what sending does
/// with it, and the invitations sent wait below, to send again or revoke.
#[component]
pub fn Modal01() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open the invite dialog",
            size: ModalSize::Lg,
            content: invite_people,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
