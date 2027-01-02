use std::borrow::Cow;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{CheckIcon, PlusIcon, SendIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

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
use super::parts::motion::{SwapKind, chip_variants_of, row_variants_of};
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

#[derive(Clone, Debug, PartialEq, Eq)]
struct FieldEntry {
    email: String,
    state: AddressState,
    has_seat: bool,
}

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

fn seat_cell_look() -> Look {
    Look::new()
        .h_2()
        .min_w_0()
        .flex_1()
        .rounded_full()
        .border_1()
        .transition(Moves::COLORS, 300, Curve::OutStrong)
}

fn recent_list_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .py_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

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

fn seat_tint_of(state: SeatState) -> Look {
    match state {
        SeatState::Used => Look::new()
            .bg(theme().primary)
            .border_color(transparent_black()),
        SeatState::Reserved => Look::new()
            .hairline_border()
            .border_dashed()
            .border_color(theme().primary)
            .bg(theme().primary.opacity(0.1)),
        SeatState::Free => Look::new()
            .bg(theme().foreground.opacity(0.08))
            .border_color(transparent_black()),
    }
}

fn seat_look_of(index: usize, used: usize, reserved: usize) -> Look {
    let state = seat_state_of(index, used, reserved);
    cn([seat_cell_look(), seat_tint_of(state)])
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

fn line_look_of(is_short: bool) -> Look {
    if is_short {
        return cn([
            Look::new()
                .flex()
                .min_w_0()
                .text_xs()
                .line_height(rems(1.0)),
            Look::new().text_color(theme().destructive_ink),
        ]);
    }
    cn([
        Look::new()
            .flex()
            .min_w_0()
            .text_xs()
            .line_height(rems(1.0)),
        Look::new().text_color(theme().muted_foreground),
    ])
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

fn avatar_of(person: Option<Person>) -> AnyElement {
    match person {
        Some(person) => PersonAvatar::new(person).into_any_element(),
        None => PendingAvatar::new().into_any_element(),
    }
}

struct RecentRow {
    key: Key,
    invite: RecentInvite,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(RecentRow);

impl RecentRow {
    #[track_caller]
    pub fn new(invite: RecentInvite, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            invite,
            presence,
            motion,
        }
    }
}

impl RenderOnce for RecentRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invite,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let person = person_of(&invite.email);
        let has_check = invite.status == InviteStatus::Joined;
        div()
            .look(presence.look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_12()
                            .items_center()
                            .gap_3()
                            .px_3()
                            .py_2(),
                    )
                    .child(avatar_of(person))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0)),
                            )
                            .child(invite.email.clone()),
                    )
                    .child(
                        Chip::new()
                            .color(css_color(status_color_of(invite.status)))
                            .when(has_check, |parent| {
                                parent.child(CheckIcon::new().stroke_width(2.5))
                            })
                            .child(status_label_of(invite.status)),
                    ),
            )
            .carried(presence)
    }
}

struct SeatCell {
    key: Key,
    cell_look: Look,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SeatCell);

impl SeatCell {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            cell_look: Look::new(),
            presence,
            motion,
        }
    }

    pub fn cell_look(mut self, cell_look: Look) -> Self {
        self.cell_look = cell_look;
        self
    }
}

impl RenderOnce for SeatCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            cell_look,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([presence.look(), cell_look]))
            .carried(presence)
    }
}

#[allow(dead_code)]
struct SeatCells {
    key: Key,
    capacity: usize,
    used: usize,
    reserved: usize,
    label_id: String,
}

component!(SeatCells);

#[allow(dead_code)]
impl SeatCells {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            capacity: 0,
            used: 0,
            reserved: 0,
            label_id: String::new(),
        }
    }

    pub fn capacity(mut self, capacity: usize) -> Self {
        self.capacity = capacity;
        self
    }

    pub fn used(mut self, used: usize) -> Self {
        self.used = used;
        self
    }

    pub fn reserved(mut self, reserved: usize) -> Self {
        self.reserved = reserved;
        self
    }

    pub fn label_id(mut self, label_id: impl Into<String>) -> Self {
        self.label_id = label_id.into();
        self
    }
}

impl RenderOnce for SeatCells {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            capacity,
            used,
            reserved,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let cell_variants = chip_variants_of(reduces_motion);
        let slide = use_layout_slide(window, cx);
        let layout = capacity.to_string();
        slide.follow(&layout, &SEAT_SLIDE, reduces_motion);
        let seats = seats_of(capacity);
        let list = use_presence_list(
            window,
            cx,
            &seats,
            |index: &usize| *index,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(Look::new().flex().gap_1())
            .role(Role::Meter)
            .aria_min_numeric_value(0f64)
            .aria_max_numeric_value((capacity) as f64)
            .aria_numeric_value((used) as f64)
            .children(rows.into_iter().map(|row| {
                SeatCell::new(row.presence, cell_variants)
                    .key(row.key)
                    .cell_look(seat_look_of(row.item, used, reserved))
            }))
    }
}

struct SeatMeter {
    key: Key,
    capacity: usize,
    used: usize,
    reserved: usize,
    line: String,
    is_short: bool,
    on_add_seats: EventHandler<()>,
}

component!(SeatMeter);

impl SeatMeter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            capacity: 0,
            used: 0,
            reserved: 0,
            line: String::new(),
            is_short: false,
            on_add_seats: Callback::new(|_| {}),
        }
    }

    pub fn capacity(mut self, capacity: usize) -> Self {
        self.capacity = capacity;
        self
    }

    pub fn used(mut self, used: usize) -> Self {
        self.used = used;
        self
    }

    pub fn reserved(mut self, reserved: usize) -> Self {
        self.reserved = reserved;
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn is_short(mut self, is_short: bool) -> Self {
        self.is_short = is_short;
        self
    }

    pub fn on_add_seats(mut self, on_add_seats: impl Fn(()) + 'static) -> Self {
        self.on_add_seats = Callback::new(on_add_seats);
        self
    }
}

impl RenderOnce for SeatMeter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            capacity,
            used,
            reserved,
            line,
            is_short,
            on_add_seats,
            ..
        } = self;

        let label_id = use_id(window, cx);
        let add_action = use_timed_action(window, cx);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(MotionNumber::new().value(count_value_of(used)))
                                    .child(" of ")
                                    .child(MotionNumber::new().value(count_value_of(capacity)))
                                    .child(" seats used"),
                            )
                            .child(
                                Swap::new()
                                    .look(line_look_of(is_short))
                                    .swap_key(line.clone())
                                    .kind(SwapKind::Label)
                                    .content_look(
                                        Look::new().max_w_full().min_w_0().whitespace_normal(),
                                    )
                                    .content(move || line.clone()),
                            ),
                    )
                    .child(
                        ActionButton::new(add_action.state(), ADD_SEATS_LABELS)
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| {
                                add_action.run({
                                    let on_add_seats = on_add_seats.clone();
                                    move || on_add_seats.call(())
                                })
                            })
                            .idle_icon(|| PlusIcon::new().into_any_element()),
                    ),
            )
            .child(
                SeatCells::new()
                    .capacity(capacity)
                    .used(used)
                    .reserved(reserved)
                    .label_id(label_id.clone()),
            )
    }
}

struct InviteWithSeats {
    key: Key,
}

roots!(InviteWithSeats);

impl InviteWithSeats {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for InviteWithSeats {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let capacity = use_signal(window, cx, || FIRST_CAPACITY);
        let recent = use_signal(window, cx, first_recent);
        let addresses = use_signal(window, cx, first_addresses);
        let action = use_timed_action(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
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
            window,
            cx,
            &shown_recent,
            |invite: &RecentInvite| invite.email.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let start_send = {
            let action = action.clone();
            let addresses = addresses.clone();
            move |sent: Vec<String>| {
                if sent.is_empty() {
                    return;
                }
                action.run({
                    let addresses = addresses.clone();
                    let recent = recent.clone();
                    move || {
                        let next_recent = recent_after_send(&recent.peek(), &sent);
                        recent.set(next_recent);
                        let next_addresses = addresses_after_send(&addresses.peek(), &sent);
                        addresses.set(next_addresses);
                    }
                });
            }
        };
        let sent_on_submit = seated.clone();
        let send = {
            let start_send = start_send.clone();
            move |_: FormEvent| {
                prevent_default();
                start_send(sent_on_submit.clone());
            }
        };
        Roots::new()
            .child(
                ModalHeader::new()
                    .child(ModalTitle::new().child(title_of()))
                    .child(
                        ModalDescription::new()
                            .child("Everyone who joins or is invited takes one seat of your plan"),
                    ),
            )
            .child(
                SeatMeter::new()
                    .capacity(capacity())
                    .used(used)
                    .reserved(reserved)
                    .line(line)
                    .is_short(is_short)
                    .on_add_seats(move |_| *capacity.write() += SEATS_PER_STEP),
            )
            .child(control::form(
                send,
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        AddressField::new(chips)
                            .label("E-mail addresses")
                            .on_add({
                                let addresses = addresses.clone();
                                move |text: String| {
                                    let added = split_addresses(&text);
                                    let merged = merge_addresses(&addresses.peek(), &added);
                                    addresses.set(merged);
                                }
                            })
                            .on_remove(move |email: String| {
                                addresses.write().retain(|item| *item != email)
                            })
                            .on_submit_shortcut(move |_| start_send(seated.clone()))
                            .is_invalid(is_short),
                    )
                    .child(
                        div().look(Look::new().flex().justify_end()).child(
                            ActionButton::new(action.state(), send_labels_of(reserved))
                                .r#type("submit")
                                .disabled(!can_send)
                                .idle_icon(|| SendIcon::new().into_any_element()),
                        ),
                    ),
            ))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Recent invitations"),
                    )
                    .child(div().look(recent_list_look()).role(Role::List).children(
                        rows.into_iter().map(|row| {
                            RecentRow::new(row.item, row.presence, row_variants)
                                .key(row.key.clone())
                        }),
                    )),
            )
    }
}

fn invite_with_seats(_: ()) -> AnyElement {
    InviteWithSeats::new().into_any_element()
}

pub struct Modal02 {
    key: Key,
}

component!(Modal02);
ndekoui_gpui::default_new!(Modal02);

#[allow(dead_code)]
impl Modal02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(invite_with_seats)
            .trigger_label("Open the seat limit dialog")
            .size(ModalSize::Lg)
    }
}
