use std::borrow::Cow;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, PlusIcon, SendIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::button::{ButtonSize, ButtonVariant};
use crate::components::chip::Chip;

use self::parts::action_button::{ActionButton, ActionLabels, use_timed_action};
use self::parts::address_field::{AddressField, FieldChip};
use self::parts::invite_emails::{
    AddressContext, AddressGlyph, AddressLook, AddressState, look_of, merge_addresses,
    split_addresses, state_of_address,
};
use self::parts::modal_frame::{
    ModalDescription, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use self::parts::motion::{SwapKind, chip_variants_of, row_variants_of};
use self::parts::people::{PEOPLE, Person, WORKSPACE_NAME};
use self::parts::person_avatar::{PendingAvatar, PersonAvatar};
use self::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InviteStatus {
    Sent,
    Joined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SeatState {
    Used,
    Reserved,
    Free,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RecentInvite {
    email: String,
    status: InviteStatus,
}

/// An address in the field, and whether a seat of the plan is kept for it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FieldEntry {
    email: String,
    state: AddressState,
    has_seat: bool,
}

/// People in the workspace who are not in the recent list, each holding a
/// seat.
const OTHER_MEMBERS: usize = 3;

const SEATS_PER_STEP: usize = 5;

const FIRST_CAPACITY: usize = 10;

const FIRST_ADDRESSES: [&str; 4] = [
    "ada.lindqvist@lattice.example",
    "bruno.costa@lattice.example",
    "lea.martin@lattice.example",
    "sami.k@lattice.example",
];

const NO_SEAT_LOOK: AddressLook = AddressLook {
    color: "var(--destructive)",
    icon: Some(AddressGlyph::AlertCircle),
    hint: "No seat left for this address",
};

const ADD_SEATS_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Add 5 seats"),
    working: Cow::Borrowed("Adding"),
    done: Cow::Borrowed("Added"),
};

const SEAT_CELL: &str = "h-2 min-w-0 flex-1 rounded-full border transition-[background-color,border-color] duration-300 ease-(--ease-out-strong)";

const RECENT_LIST: &str = "bg-card hairline-ring ring-border flex flex-col overflow-hidden rounded-xl py-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// motion's transition for a `layout` change when the element names none.
const SEAT_SLIDE: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

fn recent_of(email: &str, status: InviteStatus) -> RecentInvite {
    RecentInvite {
        email: email.to_string(),
        status,
    }
}

fn first_recent() -> Vec<RecentInvite> {
    vec![
        recent_of("priya@lattice.example", InviteStatus::Joined),
        recent_of("noor.haddad@lattice.example", InviteStatus::Sent),
        recent_of("mateo@lattice.example", InviteStatus::Joined),
        recent_of("kofi.mensah@lattice.example", InviteStatus::Sent),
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

fn seat_state_of(index: usize, used: usize, reserved: usize) -> SeatState {
    if index < used {
        return SeatState::Used;
    }
    let reserved_end = used + reserved;
    if index < reserved_end {
        return SeatState::Reserved;
    }
    SeatState::Free
}

fn seat_tint_of(state: SeatState) -> &'static str {
    match state {
        SeatState::Used => "bg-primary border-transparent",
        SeatState::Reserved => "hairline-border border-dashed border-primary bg-primary/10",
        SeatState::Free => "bg-foreground/[0.08] border-transparent",
    }
}

fn seat_class_of(index: usize, used: usize, reserved: usize) -> String {
    let state = seat_state_of(index, used, reserved);
    cn(&[SEAT_CELL, seat_tint_of(state)])
}

fn lacks_seat(entry: &FieldEntry) -> bool {
    let is_new = entry.state == AddressState::New;
    is_new && !entry.has_seat
}

fn look_of_entry(entry: &FieldEntry) -> AddressLook {
    if lacks_seat(entry) {
        return NO_SEAT_LOOK;
    }
    look_of(entry.state)
}

fn chip_of(entry: &FieldEntry) -> FieldChip {
    FieldChip {
        email: entry.email.clone(),
        look: look_of_entry(entry),
    }
}

fn chips_of(entries: &[FieldEntry]) -> Vec<FieldChip> {
    let chips = entries.iter().map(chip_of);
    chips.collect()
}

/// Hands the free seats to the new addresses, in the order they were
/// added.
fn entries_of(addresses: &[String], recent: &[RecentInvite], free_seats: usize) -> Vec<FieldEntry> {
    let members = member_emails();
    let pending: Vec<&str> = recent.iter().map(|invite| invite.email.as_str()).collect();
    let context = AddressContext {
        member_emails: &members,
        pending_emails: &pending,
    };
    let mut entries = Vec::new();
    let mut seats_left = free_seats;
    for email in addresses {
        let state = state_of_address(email, &context);
        let is_new = state == AddressState::New;
        let has_seat = is_new && seats_left > 0;
        if has_seat {
            seats_left -= 1;
        }
        entries.push(FieldEntry {
            email: email.clone(),
            state,
            has_seat,
        });
    }
    entries
}

fn used_of(recent: &[RecentInvite]) -> usize {
    OTHER_MEMBERS + recent.len()
}

fn free_seats_of(capacity: usize, used: usize) -> usize {
    capacity.saturating_sub(used)
}

fn reserved_of(entries: &[FieldEntry]) -> usize {
    entries.iter().filter(|entry| entry.has_seat).count()
}

fn lacking_of(entries: &[FieldEntry]) -> usize {
    entries.iter().filter(|entry| lacks_seat(entry)).count()
}

fn seat_line_of(reserved: usize, lacking: usize, free_seats: usize) -> String {
    if lacking == 1 {
        return "1 address has no seat left. Add seats or remove it".to_string();
    }
    if lacking > 1 {
        return format!("{lacking} addresses have no seat left. Add seats or remove them");
    }
    if reserved == 1 {
        return "The address below takes 1 more seat".to_string();
    }
    if reserved > 1 {
        return format!("The {reserved} addresses below take {reserved} more seats");
    }
    if free_seats == 1 {
        return "1 seat left on your plan".to_string();
    }
    format!("{free_seats} seats left on your plan")
}

fn line_class_of(is_short: bool) -> String {
    if is_short {
        return cn(&["flex min-w-0 text-xs", "text-destructive-ink"]);
    }
    cn(&["flex min-w-0 text-xs", "text-muted-foreground"])
}

fn send_label_of(count: usize) -> String {
    if count > 1 {
        return format!("Send {count} invitations");
    }
    "Send invitation".to_string()
}

fn send_labels_of(count: usize) -> ActionLabels {
    ActionLabels {
        idle: Cow::Owned(send_label_of(count)),
        working: Cow::Borrowed("Sending"),
        done: Cow::Borrowed("Sent"),
    }
}

fn status_label_of(status: InviteStatus) -> &'static str {
    match status {
        InviteStatus::Sent => "Invite sent",
        InviteStatus::Joined => "Joined",
    }
}

fn status_color_of(status: InviteStatus) -> &'static str {
    match status {
        InviteStatus::Sent => "var(--muted-foreground)",
        InviteStatus::Joined => "var(--success)",
    }
}

fn person_of(email: &str) -> Option<Person> {
    let mut candidates = PEOPLE.iter();
    let found = candidates.find(|candidate| candidate.email == email);
    found.copied()
}

fn seats_of(capacity: usize) -> Vec<usize> {
    (0..capacity).collect()
}

fn seated_emails_of(entries: &[FieldEntry]) -> Vec<String> {
    let seated = entries.iter().filter(|entry| entry.has_seat);
    let emails = seated.map(|entry| entry.email.clone());
    emails.collect()
}

/// The recent list once `sent` is sent: the new invitations first.
fn recent_after_send(previous: &[RecentInvite], sent: &[String]) -> Vec<RecentInvite> {
    let created = sent
        .iter()
        .map(|email| recent_of(email, InviteStatus::Sent));
    let all = created.chain(previous.iter().cloned());
    all.collect()
}

fn addresses_after_send(previous: &[String], sent: &[String]) -> Vec<String> {
    let left = previous.iter().filter(|email| !sent.contains(email));
    left.cloned().collect()
}

fn count_value_of(count: usize) -> f64 {
    count as f64
}

fn title_of() -> String {
    format!("Invite people to {WORKSPACE_NAME}")
}

fn avatar_of(person: Option<Person>) -> Element {
    match person {
        Some(person) => rsx! {
            PersonAvatar { person }
        },
        None => rsx! {
            PendingAvatar {}
        },
    }
}

#[component]
fn RecentRow(invite: RecentInvite, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let person = person_of(&invite.email);
    let has_check = invite.status == InviteStatus::Joined;
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex min-h-12 items-center gap-3 px-3 py-2",
                {avatar_of(person)}
                p { class: "min-w-0 flex-1 truncate text-[13px]", "{invite.email}" }
                Chip { color: status_color_of(invite.status),
                    if has_check {
                        CheckIcon { stroke_width: 2.5 }
                    }
                    "{status_label_of(invite.status)}"
                }
            }
        }
    }
}

#[component]
fn SeatCell(cell_class: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            class: cell_class,
        }
    }
}

/// The seats of the plan, one cell each; the cells added slide the others
/// aside. It mounts with the meter, so the cells there then do not open.
#[component]
fn SeatCells(capacity: usize, used: usize, reserved: usize, label_id: String) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let cell_variants = chip_variants_of(reduces_motion);
    let slide = use_layout_slide();
    let layout = capacity.to_string();
    // Before the list adds its cells, so the slide reads where the others
    // stood.
    slide.follow(&layout, &SEAT_SLIDE, reduces_motion);
    let seats = seats_of(capacity);
    let list = use_presence_list(&seats, |index: &usize| *index, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        div {
            role: "meter",
            aria_labelledby: label_id,
            aria_valuemin: "0",
            aria_valuemax: "{capacity}",
            aria_valuenow: "{used}",
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            class: "flex gap-1",
            for row in rows {
                SeatCell {
                    key: "{row.key}",
                    cell_class: seat_class_of(row.item, used, reserved),
                    presence: row.presence,
                    motion: cell_variants,
                }
            }
        }
    }
}

#[component]
fn SeatMeter(
    capacity: usize,
    used: usize,
    reserved: usize,
    line: String,
    is_short: bool,
    on_add_seats: EventHandler<()>,
) -> Element {
    let label_id = use_id();
    let add_action = use_timed_action();
    rsx! {
        div { class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-xl p-4",
            div { class: "flex items-start gap-3",
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    p {
                        id: "{label_id}",
                        class: "text-sm font-medium tabular-nums",
                        MotionNumber { value: count_value_of(used) }
                        " of "
                        MotionNumber { value: count_value_of(capacity) }
                        " seats used"
                    }
                    Swap {
                        swap_key: line.clone(),
                        kind: SwapKind::Label,
                        class: line_class_of(is_short),
                        content_class: "max-w-full min-w-0 whitespace-normal",
                        "{line}"
                    }
                }
                ActionButton {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    state: add_action.state(),
                    onclick: move |_| add_action.run(move || on_add_seats.call(())),
                    idle_icon: rsx! {
                        PlusIcon {}
                    },
                    labels: ADD_SEATS_LABELS,
                }
            }
            SeatCells {
                capacity,
                used,
                reserved,
                label_id: label_id.clone(),
            }
        }
    }
}

#[component]
fn InviteWithSeats() -> Element {
    let mut capacity = use_signal(|| FIRST_CAPACITY);
    let mut recent = use_signal(first_recent);
    let mut addresses = use_signal(first_addresses);
    let action = use_timed_action();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = row_variants_of(should_reduce_motion());
    let used = used_of(&recent.read());
    let free_seats = free_seats_of(capacity(), used);
    let entries = entries_of(&addresses.read(), &recent.read(), free_seats);
    let reserved = reserved_of(&entries);
    let lacking = lacking_of(&entries);
    let is_short = lacking > 0;
    let line = seat_line_of(reserved, lacking, free_seats);
    let chips = chips_of(&entries);
    let can_send = reserved > 0;
    let seated = seated_emails_of(&entries);
    let shown_recent = recent();
    let list = use_presence_list(
        &shown_recent,
        |invite: &RecentInvite| invite.email.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    // Sends the seated addresses as the click saw them.
    let start_send = move |sent: Vec<String>| {
        if sent.is_empty() {
            return;
        }
        action.run(move || {
            let next_recent = recent_after_send(&recent.peek(), &sent);
            recent.set(next_recent);
            let next_addresses = addresses_after_send(&addresses.peek(), &sent);
            addresses.set(next_addresses);
        });
    };
    let sent_on_submit = seated.clone();
    let send = move |event: FormEvent| {
        event.prevent_default();
        start_send(sent_on_submit.clone());
    };
    rsx! {
        ModalHeader {
            ModalTitle { "{title_of()}" }
            ModalDescription { "Everyone who joins or is invited takes one seat of your plan" }
        }
        SeatMeter {
            capacity: capacity(),
            used,
            reserved,
            line,
            is_short,
            on_add_seats: move |_| capacity += SEATS_PER_STEP,
        }
        form {
            onsubmit: send,
            autocomplete: "off",
            class: "flex flex-col gap-2",
            AddressField {
                label: "E-mail addresses",
                chips,
                on_add: move |text: String| {
                    let added = split_addresses(&text);
                    let merged = merge_addresses(&addresses.peek(), &added);
                    addresses.set(merged);
                },
                on_remove: move |email: String| addresses.write().retain(|item| *item != email),
                on_submit_shortcut: move |_| start_send(seated.clone()),
                is_invalid: is_short,
            }
            div { class: "flex justify-end",
                ActionButton {
                    r#type: "submit",
                    state: action.state(),
                    disabled: !can_send,
                    idle_icon: rsx! {
                        SendIcon {}
                    },
                    labels: send_labels_of(reserved),
                }
            }
        }
        section { class: "flex flex-col gap-2",
            h3 { class: "text-muted-foreground text-xs font-medium", "Recent invitations" }
            ul { class: RECENT_LIST,
                for row in rows {
                    RecentRow {
                        key: "{row.key}",
                        invite: row.item,
                        presence: row.presence,
                        motion: row_variants,
                    }
                }
            }
        }
    }
}

fn invite_with_seats(_: ()) -> Element {
    rsx! {
        InviteWithSeats {}
    }
}

/// Invite people while the plan has seats: each address takes a seat, the
/// ones past the last seat turn red until seats are added.
#[component]
pub fn Modal02() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open the seat limit dialog",
            size: ModalSize::Lg,
            content: invite_with_seats,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
