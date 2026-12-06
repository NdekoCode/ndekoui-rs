use std::borrow::Cow;
use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{
    AlertCircleIcon, CheckIcon, ChevronDownIcon, ClockIcon, InfoIcon, LoaderCircleIcon, SendIcon,
    TrashIcon, UsersRoundIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::kbd::Kbd;

use super::parts::action_button::{
    ActionButton, ActionLabels, ActionState, key_of, use_timed_action,
};
use super::parts::address_field::{AddressField, chips_of};
use super::parts::invite_emails::{
    AddressContext, AddressEntry, AddressState, count_of, is_sendable, merge_addresses,
    split_addresses, state_of_address,
};
use super::parts::modal_frame::{
    ModalDescription, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use super::parts::motion::{SwapKind, row_variants_of};
use super::parts::people::{PEOPLE, TEAM_NAME};
use super::parts::person_avatar::PendingAvatar;
use super::parts::role_select::{RoleSelect, TEAM_ROLES};
use super::parts::swap::Swap;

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

fn invitation_by_id(invitations: &[Invitation], invitation_id: &str) -> Option<Invitation> {
    let mut candidates = invitations.iter();
    let found = candidates.find(|invitation| invitation.id == invitation_id);
    found.cloned()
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

fn focus_by_id(id: &str) {
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    let Ok(element) = element.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = element.focus();
}

#[component]
fn TeamContext() -> impl IntoView {
    view! {
        <span class="text-muted-foreground flex items-center gap-1.5 text-xs">
            <span class=TEAM_GEM>
                <UsersRoundIcon class="size-2.5" stroke_width=2.5 />
            </span>
            {team_line()}
        </span>
    }
}

fn state_glyph_of(state: InvitationState) -> AnyView {
    match state {
        InvitationState::Pending => view! { <ClockIcon stroke_width=2.25 /> }.into_any(),
        InvitationState::Expired => view! { <AlertCircleIcon stroke_width=2.25 /> }.into_any(),
    }
}

#[component]
fn StateChip(#[prop(into)] state: Signal<InvitationState>) -> impl IntoView {
    let state_key = Signal::derive(move || state.get().value().to_string());
    let color = Signal::derive(move || state.get().color().to_string());
    view! {
        <Swap swap_key=state_key kind=SwapKind::Label>
            <Chip color=color class="h-5">
                {move || state_glyph_of(state.get())}
                {move || state.get().label()}
            </Chip>
        </Swap>
    }
}

#[component]
fn RevokeButton(email: String, on_revoke: Callback<()>) -> impl IntoView {
    let is_armed = RwSignal::new(false);
    let armed_id = StoredValue::new(use_id());
    // Effects run after mount, and never on the server. The armed button
    // takes the focus, and disarms itself after a while.
    Effect::new(move |_| {
        if !is_armed.get() {
            return;
        }
        armed_id.with_value(|id| focus_by_id(id));
        let disarm_later = move || {
            is_armed.try_set(false);
        };
        let delay = Duration::from_millis(REVOKE_ARMED_MS);
        let started = set_timeout_with_handle(disarm_later, delay).ok();
        on_cleanup(move || {
            if let Some(handle) = started {
                handle.clear();
            }
        });
    });
    let arm = Callback::new(move |_: ev::MouseEvent| is_armed.set(true));
    let disarm = move |_: ev::FocusEvent| {
        is_armed.try_set(false);
    };
    let revoke = Callback::new(move |_: ev::MouseEvent| on_revoke.run(()));
    let revoke_label = format!("Revoke the invitation sent to {email}");
    let idle_button = move || {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=revoke_label.clone()
                on_click=arm
                class="text-muted-foreground hover:text-destructive-ink"
            >
                <TrashIcon />
            </Button>
        }
    };
    view! {
        <Show when=move || is_armed.get() fallback=idle_button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:id=armed_id.get_value()
                on_click=revoke
                on:blur=disarm
                class=REVOKE_ARMED
            >
                "Revoke"
            </Button>
        </Show>
    }
}

fn resend_glyph_of(state: ActionState) -> AnyView {
    match state {
        ActionState::Working => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        ActionState::Done => view! { <CheckIcon /> }.into_any(),
        ActionState::Idle => view! { <SendIcon /> }.into_any(),
    }
}

#[component]
fn ResendButton(email: String, on_resend: Callback<()>) -> impl IntoView {
    let action = use_timed_action();
    let state = action.state();
    let state_key = Signal::derive(move || key_of(state.get()).to_string());
    let is_working = move || state.get() == ActionState::Working;
    let busy = move || is_working().to_string();
    let resend_class = Signal::derive(move || {
        let is_done = state.get() == ActionState::Done;
        resend_class_of(is_done)
    });
    let resend = Callback::new(move |_: ev::MouseEvent| action.run(move || on_resend.run(())));
    let resend_label = format!("Send the invitation to {email} again");
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label=resend_label
            attr:aria-busy=busy
            on_click=resend
            class=resend_class
        >
            <Swap swap_key=state_key>{move || resend_glyph_of(state.get())}</Swap>
        </Button>
    }
}

#[component]
fn InvitationRow(
    invitation: Invitation,
    #[prop(into)] invitations: Signal<Vec<Invitation>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = StoredValue::new(invitation.id.clone());
    let first = invitation.clone();
    // A row keeps its first item: read the invitation anew, and keep the
    // last one once the row leaves.
    let current = Memo::new(move |previous: Option<&Invitation>| {
        let found = id.with_value(|id| invitations.with(|all| invitation_by_id(all, id)));
        let kept = previous.cloned().unwrap_or_else(|| first.clone());
        found.unwrap_or(kept)
    });
    let line_key = Signal::derive(move || current.with(|shown| shown.line.clone()));
    let row_line = move || current.with(row_line_of);
    let state = Signal::derive(move || current.with(|shown| shown.state));
    let resend = Callback::new(move |_: ()| on_resend.run(id.get_value()));
    let revoke = Callback::new(move |_: ()| on_revoke.run(id.get_value()));
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <div class="flex min-h-14 items-center gap-3 py-2 pr-1.5 pl-3">
                <PendingAvatar />
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <p class="truncate text-[13px] leading-tight font-medium">
                        {invitation.email.clone()}
                    </p>
                    <Swap
                        swap_key=line_key
                        kind=SwapKind::Label
                        class="text-muted-foreground flex min-w-0 text-xs leading-tight"
                        content_class="max-w-full min-w-0"
                    >
                        <span class="truncate">{row_line}</span>
                    </Swap>
                </div>
                <StateChip state=state />
                <div class="flex shrink-0 items-center">
                    <ResendButton email=invitation.email.clone() on_resend=resend />
                    <RevokeButton email=invitation.email on_revoke=revoke />
                </div>
            </div>
        </li>
    }
}

/// The rows shown; they open and close as invitations come and go. It
/// mounts with the list, so the rows there then do not open.
#[component]
fn InvitationRows(
    #[prop(into)] shown: Signal<Vec<Invitation>>,
    #[prop(into)] invitations: Signal<Vec<Invitation>>,
    motion: Signal<PresenceMotion>,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let rows = use_presence_list(
        shown,
        |invitation: &Invitation| invitation.id.clone(),
        PresenceMode::Sync,
    );
    view! {
        <ul class="flex flex-col py-1">
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <InvitationRow
                    invitation=row.item
                    invitations=invitations
                    presence=row.presence
                    motion=motion
                    on_resend=on_resend
                    on_revoke=on_revoke
                />
            </For>
        </ul>
    }
}

#[component]
fn PendingList(
    #[prop(into)] invitations: Signal<Vec<Invitation>>,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let is_expanded = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    let hidden_count = Signal::derive(move || invitations.with(|all| hidden_count_of(all)));
    let can_expand = move || hidden_count.get() > 0;
    let has_invitations = move || invitations.with(|all| !all.is_empty());
    let shown = Signal::derive(move || {
        let expanded = is_expanded.get();
        invitations.with(|all| shown_invitations_of(all, expanded))
    });
    let more_label = Signal::derive(move || more_label_of(is_expanded.get(), hidden_count.get()));
    let count_value = Signal::derive(move || invitations.with(|all| count_value_of(all.len())));
    let chevron_class = Signal::derive(move || chevron_class_of(is_expanded.get()));
    let expanded = move || is_expanded.get().to_string();
    let toggle_expanded = move |_| is_expanded.update(|previous| *previous = !*previous);
    let empty_line = || {
        view! { <p class="text-muted-foreground text-xs">"Nobody is waiting to join the team"</p> }
    };
    view! {
        <Show when=has_invitations fallback=empty_line>
            <section aria-labelledby=labelled_by.clone() class="flex flex-col gap-2">
                <div class="flex items-center gap-2">
                    <h3 id=heading_id.clone() class="text-muted-foreground text-xs font-medium">
                        "Pending invitations"
                    </h3>
                    <Kbd>
                        <MotionNumber value=count_value />
                    </Kbd>
                </div>
                <div class=INVITATION_LIST>
                    <InvitationRows
                        shown=shown
                        invitations=invitations
                        motion=row_variants
                        on_resend=on_resend
                        on_revoke=on_revoke
                    />
                    <Show when=can_expand>
                        <button
                            type="button"
                            aria-expanded=expanded
                            on:click=toggle_expanded
                            class=MORE_BUTTON
                        >
                            <ChevronDownIcon class=chevron_class />
                            <Swap swap_key=more_label kind=SwapKind::Label>
                                {move || more_label.get()}
                            </Swap>
                        </button>
                    </Show>
                </div>
            </section>
        </Show>
    }
    .into_any()
}

#[component]
fn InvitePeople() -> impl IntoView {
    let addresses = RwSignal::new(first_addresses());
    let role = RwSignal::new(FIRST_ROLE);
    let invitations = RwSignal::new(first_invitations());
    let action = use_timed_action();
    let summary_id = use_id();
    let described_by = summary_id.clone();
    let entries = Memo::new(move |_| {
        let all_invitations = invitations.get();
        addresses.with(|all| entries_of(all, &all_invitations))
    });
    let sendable = Memo::new(move |_| entries.with(|all| sendable_of(all)));
    let sendable_count = Signal::derive(move || sendable.with(Vec::len));
    let has_invalid =
        Signal::derive(move || entries.with(|all| count_of(all, AddressState::Invalid) > 0));
    let is_send_disabled = Signal::derive(move || sendable_count.get() == 0);
    let summary_lines = Memo::new(move |_| entries.with(|all| summary_lines_of(all)));
    let has_summary = move || summary_lines.with(|lines| !lines.is_empty());
    let chips = Signal::derive(move || entries.with(|all| chips_of(all)));
    let labels = Signal::derive(move || invite_labels_of(sendable_count.get()));
    let add_addresses = Callback::new(move |text: String| {
        let added = split_addresses(&text);
        addresses.update(|previous| *previous = merge_addresses(previous, &added));
    });
    let remove_address = Callback::new(move |email: String| {
        addresses.update(|previous| previous.retain(|item| *item != email));
    });
    let resend_invitation = Callback::new(move |invitation_id: String| {
        invitations.update(|previous| *previous = resent_in(previous, &invitation_id));
    });
    let revoke_invitation = Callback::new(move |invitation_id: String| {
        invitations.update(|previous| previous.retain(|invitation| invitation.id != invitation_id));
    });
    // Sends what the field held when the user asked, as the click saw it.
    let start_send = move || {
        if is_send_disabled.get_untracked() {
            return;
        }
        let sent = sendable.get_untracked();
        let sent_role = role.get_untracked();
        action.run(move || {
            invitations
                .update(|previous| *previous = invitations_after_send(previous, &sent, sent_role));
            addresses.update(|previous| *previous = addresses_after_send(previous, &sent));
        });
    };
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        start_send();
    };
    let send_from_shortcut = Callback::new(move |_: ()| start_send());
    let change_role = Callback::new(move |next: &'static str| role.set(next));
    let role_select = move || {
        view! {
            <RoleSelect
                label="Role of the people invited"
                value=role
                options=TEAM_ROLES
                on_value_change=change_role
            />
        }
    };
    // The form draws as one erased view, so the dialog's view type stays
    // within the compiler's depth limit.
    let invite_form = view! {
        <form on:submit=send autocomplete="off" class="flex flex-col gap-2">
            <div class="flex items-start gap-2">
                <AddressField
                    label="E-mail addresses"
                    chips=chips
                    on_add=add_addresses
                    on_remove=remove_address
                    on_submit_shortcut=send_from_shortcut
                    described_by=described_by
                    is_invalid=has_invalid
                    class="flex-1"
                    trailing=role_select
                />
                <ActionButton
                    r#type="submit"
                    size=ButtonSize::Lg
                    state=action.state()
                    disabled=is_send_disabled
                    idle_icon=|| view! { <SendIcon /> }
                    labels=labels
                />
            </div>
            <AnimatedSize>
                <div id=summary_id class="flex flex-col gap-1">
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <InfoIcon class="size-3.5 shrink-0" />
                        "Press Enter or a comma after each address, or paste a list"
                    </p>
                    <Show when=has_summary>
                        <ul class="text-muted-foreground flex flex-col gap-0.5 pl-5 text-xs">
                            <For each=move || summary_lines.get() key=|line| *line let:line>
                                <li class=summary_class_of(line.state)>
                                    {summary_line_of(line.state, line.count)}
                                </li>
                            </For>
                        </ul>
                    </Show>
                </div>
            </AnimatedSize>
        </form>
    }
    .into_any();
    view! {
        <ModalHeader>
            <TeamContext />
            <ModalTitle>"Invite people"</ModalTitle>
            <ModalDescription>"They get an e-mail with a link to join the team"</ModalDescription>
        </ModalHeader>
        {invite_form}
        <PendingList
            invitations=invitations
            on_resend=resend_invitation
            on_revoke=revoke_invitation
        />
    }
}

/// Invite many people at once: each address is tinted by what sending does
/// with it, and the invitations sent wait below, to send again or revoke.
#[component]
pub fn Modal01() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open the invite dialog" size=ModalSize::Lg>
            <InvitePeople />
        </ModalPreview>
    }
}
