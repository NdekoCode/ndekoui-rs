use std::borrow::Cow;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, PlusIcon, SendIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;

use super::parts::action_button::{ActionButton, ActionLabels, use_timed_action};
use super::parts::address_field::{AddressField, FieldChip};
use super::parts::invite_emails::{
    AddressContext, AddressGlyph, AddressLook, AddressState, look_of, merge_addresses,
    split_addresses, state_of_address,
};
use super::parts::modal_frame::{
    ModalDescription, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use super::parts::motion::{SwapKind, chip_variants_of, row_variants_of, use_slid_list};
use super::parts::people::{PEOPLE, Person, WORKSPACE_NAME};
use super::parts::person_avatar::{PendingAvatar, PersonAvatar};
use super::parts::swap::Swap;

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

#[component]
fn RecentRow(
    invite: RecentInvite,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let person = person_of(&invite.email);
    let has_check = invite.status == InviteStatus::Joined;
    let avatar = match person {
        Some(person) => view! { <PersonAvatar person=person /> }.into_any(),
        None => view! { <PendingAvatar /> }.into_any(),
    };
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <div class="flex min-h-12 items-center gap-3 px-3 py-2">
                {avatar}
                <p class="min-w-0 flex-1 truncate text-[13px]">{invite.email}</p>
                <Chip color=status_color_of(invite.status).to_string()>
                    {has_check.then(|| view! { <CheckIcon stroke_width=2.5 /> })}
                    {status_label_of(invite.status)}
                </Chip>
            </div>
        </li>
    }
}

#[component]
fn SeatCell(
    index: usize,
    #[prop(into)] used: Signal<usize>,
    #[prop(into)] reserved: Signal<usize>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let cell_class = move || seat_class_of(index, used.get(), reserved.get());
    view! { <span style=move || presence.style() node_ref=presence.node() class=cell_class></span> }
}

/// The seats of the plan, one cell each; the cells added slide the others
/// aside. It mounts with the meter, so the cells there then do not open.
#[component]
fn SeatCells(
    #[prop(into)] capacity: Signal<usize>,
    #[prop(into)] used: Signal<usize>,
    #[prop(into)] reserved: Signal<usize>,
    label_id: String,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let cell_variants = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let seats = Memo::new(move |_| seats_of(capacity.get()));
    let slide = use_layout_slide();
    let drawn = use_slid_list(seats, slide, SEAT_SLIDE, should_reduce_motion);
    let cells = use_presence_list(drawn, |index: &usize| *index, PresenceMode::Sync);
    let value_max = move || capacity.get().to_string();
    let value_now = move || used.get().to_string();
    view! {
        <div
            role="meter"
            aria-labelledby=label_id
            aria-valuemin="0"
            aria-valuemax=value_max
            aria-valuenow=value_now
            node_ref=slide.node()
            class="flex gap-1"
        >
            <For each=move || cells.rows() key=|row| row.key let:row>
                <SeatCell
                    index=row.item
                    used=used
                    reserved=reserved
                    presence=row.presence
                    motion=cell_variants
                />
            </For>
        </div>
    }
}

#[component]
fn SeatMeter(
    #[prop(into)] capacity: Signal<usize>,
    #[prop(into)] used: Signal<usize>,
    #[prop(into)] reserved: Signal<usize>,
    #[prop(into)] line: Signal<String>,
    #[prop(into)] is_short: Signal<bool>,
    on_add_seats: Callback<()>,
) -> impl IntoView {
    let label_id = use_id();
    let add_action = use_timed_action();
    let used_value = Signal::derive(move || count_value_of(used.get()));
    let capacity_value = Signal::derive(move || count_value_of(capacity.get()));
    let line_class = Signal::derive(move || line_class_of(is_short.get()));
    let add_seats =
        Callback::new(move |_: ev::MouseEvent| add_action.run(move || on_add_seats.run(())));
    view! {
        <div class="bg-foreground/[0.03] flex flex-col gap-3 rounded-xl p-4">
            <div class="flex items-start gap-3">
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <p id=label_id.clone() class="text-sm font-medium tabular-nums">
                        <MotionNumber value=used_value />
                        " of "
                        <MotionNumber value=capacity_value />
                        " seats used"
                    </p>
                    <Swap
                        swap_key=line
                        kind=SwapKind::Label
                        class=line_class
                        content_class="max-w-full min-w-0 whitespace-normal"
                    >
                        {move || line.get()}
                    </Swap>
                </div>
                <ActionButton
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    state=add_action.state()
                    on_click=add_seats
                    idle_icon=|| view! { <PlusIcon /> }
                    labels=ADD_SEATS_LABELS
                />
            </div>
            <SeatCells capacity=capacity used=used reserved=reserved label_id=label_id />
        </div>
    }
}

#[component]
fn InviteWithSeats() -> impl IntoView {
    let capacity = RwSignal::new(FIRST_CAPACITY);
    let recent = RwSignal::new(first_recent());
    let addresses = RwSignal::new(first_addresses());
    let action = use_timed_action();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let used = Signal::derive(move || recent.with(|all| used_of(all)));
    let free_seats = Signal::derive(move || free_seats_of(capacity.get(), used.get()));
    let entries = Memo::new(move |_| {
        let seats = free_seats.get();
        let all_recent = recent.get();
        addresses.with(|all| entries_of(all, &all_recent, seats))
    });
    let reserved = Signal::derive(move || entries.with(|all| reserved_of(all)));
    let lacking = Signal::derive(move || entries.with(|all| lacking_of(all)));
    let is_short = Signal::derive(move || lacking.get() > 0);
    let line =
        Signal::derive(move || seat_line_of(reserved.get(), lacking.get(), free_seats.get()));
    let chips = Signal::derive(move || entries.with(|all| chips_of(all)));
    let can_send = Signal::derive(move || reserved.get() > 0);
    let is_send_disabled = Signal::derive(move || !can_send.get());
    let labels = Signal::derive(move || send_labels_of(reserved.get()));
    let rows = use_presence_list(
        recent,
        |invite: &RecentInvite| invite.email.clone(),
        PresenceMode::Sync,
    );
    let add_addresses = Callback::new(move |text: String| {
        let added = split_addresses(&text);
        addresses.update(|previous| *previous = merge_addresses(previous, &added));
    });
    let remove_address = Callback::new(move |email: String| {
        addresses.update(|previous| previous.retain(|item| *item != email));
    });
    let add_seats =
        Callback::new(move |_: ()| capacity.update(|previous| *previous += SEATS_PER_STEP));
    // Sends the seated addresses as the click saw them.
    let start_send = move || {
        if !can_send.get_untracked() {
            return;
        }
        let sent = entries.with_untracked(|all| seated_emails_of(all));
        action.run(move || {
            recent.update(|previous| *previous = recent_after_send(previous, &sent));
            addresses.update(|previous| *previous = addresses_after_send(previous, &sent));
        });
    };
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        start_send();
    };
    let send_from_shortcut = Callback::new(move |_: ()| start_send());
    // Each block draws as one erased view, so the dialog's view type stays
    // within the compiler's depth limit.
    let seat_meter = view! {
        <SeatMeter
            capacity=capacity
            used=used
            reserved=reserved
            line=line
            is_short=is_short
            on_add_seats=add_seats
        />
    }
    .into_any();
    let invite_form = view! {
        <form on:submit=send autocomplete="off" class="flex flex-col gap-2">
            <AddressField
                label="E-mail addresses"
                chips=chips
                on_add=add_addresses
                on_remove=remove_address
                on_submit_shortcut=send_from_shortcut
                is_invalid=is_short
            />
            <div class="flex justify-end">
                <ActionButton
                    r#type="submit"
                    state=action.state()
                    disabled=is_send_disabled
                    idle_icon=|| view! { <SendIcon /> }
                    labels=labels
                />
            </div>
        </form>
    }
    .into_any();
    let recent_section = view! {
        <section class="flex flex-col gap-2">
            <h3 class="text-muted-foreground text-xs font-medium">"Recent invitations"</h3>
            <ul class=RECENT_LIST>
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <RecentRow invite=row.item presence=row.presence motion=row_variants />
                </For>
            </ul>
        </section>
    }
    .into_any();
    view! {
        <ModalHeader>
            <ModalTitle>{title_of()}</ModalTitle>
            <ModalDescription>
                "Everyone who joins or is invited takes one seat of your plan"
            </ModalDescription>
        </ModalHeader>
        {seat_meter}
        {invite_form}
        {recent_section}
    }
}

/// Invite people while the plan has seats: each address takes a seat, the
/// ones past the last seat turn red until seats are added.
#[component]
pub fn Modal02() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open the seat limit dialog" size=ModalSize::Lg>
            <InviteWithSeats />
        </ModalPreview>
    }
}
