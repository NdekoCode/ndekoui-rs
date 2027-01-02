use std::borrow::Cow;

use gpui::{FocusHandle, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{
    AlertCircleIcon, CheckIcon, ChevronDownIcon, ClockIcon, InfoIcon, LoaderCircleIcon, SendIcon,
    TrashIcon, UsersRoundIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::time::wait_ms;
use ndekoui_gpui::{control, html};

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

fn invitation_list_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn more_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_9()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .px_3()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.03))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn more_chevron_look() -> Look {
    Look::new()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn revoke_armed_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .hover(|look| {
            look.bg(theme().destructive.opacity(0.1))
                .text_color(theme().destructive_ink)
        })
}

fn resend_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

fn resend_done_look() -> Look {
    Look::new()
        .text_color(theme().success_foreground)
        .hover(|look| look.text_color(theme().success_foreground))
}

fn team_gem_look() -> Look {
    Look::new()
        .gem_plate(theme().primary)
        .flex()
        .size_4()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
}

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

fn summary_look_of(state: AddressState) -> Look {
    if state == AddressState::Invalid {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new()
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

fn resend_look_of(is_done: bool) -> Look {
    if is_done {
        return cn([resend_look(), resend_done_look()]);
    }
    resend_look()
}

fn chevron_look_of(is_expanded: bool) -> Look {
    if is_expanded {
        return cn([more_chevron_look(), Look::new().rotate(180.0)]);
    }
    more_chevron_look()
}

fn team_line() -> String {
    format!("{TEAM_NAME} team")
}

fn count_value_of(count: usize) -> f64 {
    count as f64
}

async fn disarm_later(is_armed: Signal<bool>) {
    wait_ms(REVOKE_ARMED_MS).await;
    is_armed.set(false);
}

struct TeamContext {
    key: Key,
}

component!(TeamContext);

impl TeamContext {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TeamContext {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div().look(team_gem_look()).child(
                    UsersRoundIcon::new()
                        .look(Look::new().size_2p5())
                        .stroke_width(2.5),
                ),
            )
            .child(team_line())
    }
}

fn state_glyph_of(state: InvitationState) -> AnyElement {
    match state {
        InvitationState::Pending => ClockIcon::new().stroke_width(2.25).into_any_element(),
        InvitationState::Expired => AlertCircleIcon::new().stroke_width(2.25).into_any_element(),
    }
}

struct StateChip {
    key: Key,
    state: InvitationState,
}

component!(StateChip);

impl StateChip {
    #[track_caller]
    pub fn new(state: InvitationState) -> Self {
        Self {
            key: Key::here(),
            state,
        }
    }
}

impl RenderOnce for StateChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { state, .. } = self;

        Swap::new()
            .swap_key(state.value().to_string())
            .kind(SwapKind::Label)
            .content(move || {
                Chip::new()
                    .look(Look::new().h_5())
                    .color(css_color(state.color()))
                    .child(state_glyph_of(state))
                    .child(state.label())
            })
    }
}

struct RevokeButton {
    key: Key,
    email: String,
    on_revoke: EventHandler<()>,
}

component!(RevokeButton);

impl RevokeButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            email: String::new(),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(()) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for RevokeButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            email, on_revoke, ..
        } = self;

        let is_armed = use_signal(window, cx, || false);
        let timer = use_signal(window, cx, || None::<Task>);
        let revoke_label = format!("Revoke the invitation sent to {email}");
        let disarm = {
            let is_armed = is_armed.clone();
            let timer = timer.clone();
            move || {
                is_armed.set(false);
                let running = std::mem::take(&mut *timer.write());
                if let Some(task) = running {
                    task.cancel();
                }
            }
        };
        let arm = {
            let is_armed = is_armed.clone();
            move |_| {
                is_armed.set(true);
                let task = spawn(disarm_later(is_armed));
                timer.set(Some(task));
            }
        };
        let focus_on_mount = move |event: FocusHandle| {
            spawn(async move {
                control::focus(&event);
            });
        };
        if is_armed() {
            return Button::new()
                .look(revoke_armed_look())
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_mounted(focus_on_mount)
                .on_click(move |_| on_revoke.call(()))
                .on_blur(move |_| disarm())
                .child("Revoke")
                .into_any_element();
        }
        Button::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .hover(|look| look.text_color(theme().destructive_ink)),
            )
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .aria_label(revoke_label)
            .on_click(arm)
            .child(TrashIcon::new())
            .into_any_element()
    }
}

fn resend_glyph_of(state: ActionState) -> AnyElement {
    match state {
        ActionState::Working => LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        ActionState::Done => CheckIcon::new().into_any_element(),
        ActionState::Idle => SendIcon::new().into_any_element(),
    }
}

struct ResendButton {
    key: Key,
    email: String,
    on_resend: EventHandler<()>,
}

component!(ResendButton);

impl ResendButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            email: String::new(),
            on_resend: Callback::new(|_| {}),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }

    pub fn on_resend(mut self, on_resend: impl Fn(()) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }
}

impl RenderOnce for ResendButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            email, on_resend, ..
        } = self;

        let action = use_timed_action(window, cx);
        let state = action.state();
        let is_working = state == ActionState::Working;
        let is_done = state == ActionState::Done;
        let resend_label = format!("Send the invitation to {email} again");
        Button::new()
            .look(resend_look_of(is_done))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .aria_label(resend_label)
            .aria_busy(is_working)
            .on_click(move |_| {
                action.run({
                    let on_resend = on_resend.clone();
                    move || on_resend.call(())
                })
            })
            .child(
                Swap::new()
                    .swap_key(key_of(state).to_string())
                    .content(move || resend_glyph_of(state)),
            )
    }
}

struct InvitationRow {
    key: Key,
    invitation: Invitation,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(InvitationRow);

impl InvitationRow {
    #[track_caller]
    pub fn new(invitation: Invitation, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            invitation,
            presence,
            motion,
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn on_resend(mut self, on_resend: impl Fn(String) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(String) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for InvitationRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invitation,
            presence,
            motion,
            on_resend,
            on_revoke,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let row_line = row_line_of(&invitation);
        let resend_id = invitation.id.clone();
        let revoke_id = invitation.id.clone();
        div()
            .look(presence.look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h(rems(3.5))
                            .items_center()
                            .gap_3()
                            .py_2()
                            .pr_1p5()
                            .pl_3(),
                    )
                    .child(PendingAvatar::new())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .line_height(relative(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(invitation.email.clone()),
                            )
                            .child(
                                Swap::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .min_w_0()
                                            .text_xs()
                                            .line_height(relative(1.25)),
                                    )
                                    .swap_key(invitation.line.clone())
                                    .kind(SwapKind::Label)
                                    .content_look(Look::new().max_w_full().min_w_0())
                                    .content(move || {
                                        div().look(Look::new().truncate()).child(row_line.clone())
                                    }),
                            ),
                    )
                    .child(StateChip::new(invitation.state))
                    .child(
                        div()
                            .look(Look::new().flex().flex_shrink_0().items_center())
                            .child(
                                ResendButton::new()
                                    .email(invitation.email.clone())
                                    .on_resend(move |_| on_resend.call(resend_id.clone())),
                            )
                            .child(
                                RevokeButton::new()
                                    .email(invitation.email.clone())
                                    .on_revoke(move |_| on_revoke.call(revoke_id.clone())),
                            ),
                    ),
            )
            .carried(presence)
    }
}

struct InvitationRows {
    key: Key,
    shown: Vec<Invitation>,
    motion: PresenceMotion,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(InvitationRows);

impl InvitationRows {
    #[track_caller]
    pub fn new(shown: Vec<Invitation>, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            shown,
            motion,
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn on_resend(mut self, on_resend: impl Fn(String) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(String) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for InvitationRows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shown,
            motion,
            on_resend,
            on_revoke,
            ..
        } = self;

        let list = use_presence_list(
            window,
            cx,
            &shown,
            |invitation: &Invitation| invitation.id.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(Look::new().flex().flex_col().py_1())
            .role(Role::List)
            .children(rows.into_iter().map(|row| {
                InvitationRow::new(row.item, row.presence, motion)
                    .key(row.key.clone())
                    .on_resend({
                        let on_resend = on_resend.clone();
                        move |event| on_resend.call(event)
                    })
                    .on_revoke({
                        let on_revoke = on_revoke.clone();
                        move |event| on_revoke.call(event)
                    })
            }))
    }
}

struct PendingList {
    key: Key,
    invitations: Vec<Invitation>,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(PendingList);

impl PendingList {
    #[track_caller]
    pub fn new(invitations: Vec<Invitation>) -> Self {
        Self {
            key: Key::here(),
            invitations,
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn on_resend(mut self, on_resend: impl Fn(String) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(String) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for PendingList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invitations,
            on_resend,
            on_revoke,
            ..
        } = self;

        let is_expanded = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_variants = row_variants_of(should_reduce_motion());
        let hidden_count = hidden_count_of(&invitations);
        let can_expand = hidden_count > 0;
        let has_invitations = !invitations.is_empty();
        let expanded = is_expanded();
        let shown = shown_invitations_of(&invitations, expanded);
        let more_label = more_label_of(expanded, hidden_count);
        let count_value = count_value_of(invitations.len());
        if !has_invitations {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("Nobody is waiting to join the team")
                .into_any_element();
        }
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Pending invitations"),
                    )
                    .child(Kbd::new().child(MotionNumber::new().value(count_value))),
            )
            .child(
                div()
                    .look(invitation_list_look())
                    .child(
                        InvitationRows::new(shown, row_variants)
                            .on_resend(move |event| on_resend.call(event))
                            .on_revoke(move |event| on_revoke.call(event)),
                    )
                    .when(can_expand, |parent| {
                        parent.child(
                            html::button()
                                .look(more_button_look())
                                .aria_expanded(expanded)
                                .on_click({
                                    let expanded = expanded.clone();
                                    move |_| is_expanded.set(!expanded)
                                })
                                .child(ChevronDownIcon::new().look(chevron_look_of(expanded)))
                                .child(
                                    Swap::new()
                                        .swap_key(more_label.clone())
                                        .kind(SwapKind::Label)
                                        .content(move || more_label.clone()),
                                ),
                        )
                    }),
            )
            .into_any_element()
    }
}

struct InvitePeople {
    key: Key,
}

roots!(InvitePeople);

impl InvitePeople {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for InvitePeople {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let addresses = use_signal(window, cx, first_addresses);
        let role = use_signal(window, cx, || FIRST_ROLE);
        let invitations = use_signal(window, cx, first_invitations);
        let action = use_timed_action(window, cx);
        let summary_id = use_id(window, cx);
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
        let start_send = {
            let action = action.clone();
            let addresses = addresses.clone();
            let current_role = current_role;
            let invitations = invitations.clone();
            move |sent: Vec<AddressEntry>| {
                if sent.is_empty() {
                    return;
                }
                action.run({
                    let addresses = addresses.clone();
                    let current_role = current_role;
                    let invitations = invitations.clone();
                    move || {
                        let next_invitations =
                            invitations_after_send(&invitations.peek(), &sent, current_role);
                        invitations.set(next_invitations);
                        let next_addresses = addresses_after_send(&addresses.peek(), &sent);
                        addresses.set(next_addresses);
                    }
                });
            }
        };
        let sent_on_submit = sendable.clone();
        let send = {
            let start_send = start_send.clone();
            move |_: FormEvent| {
                prevent_default();
                start_send(sent_on_submit.clone());
            }
        };
        let sent_on_shortcut = sendable.clone();
        Roots::new()
            .child(
                ModalHeader::new()
                    .child(TeamContext::new())
                    .child(ModalTitle::new().child("Invite people"))
                    .child(
                        ModalDescription::new()
                            .child("They get an e-mail with a link to join the team"),
                    ),
            )
            .child(
                control::form(
                    send,
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            div()
                                .look(Look::new().flex().items_start().gap_2())
                                .child(
                                    AddressField::new(chips)
                                        .look(Look::new().flex_1())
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
                                        .on_submit_shortcut(move |_| start_send(
                                            sent_on_shortcut.clone(),
                                        ))
                                        .described_by(summary_id.clone())
                                        .is_invalid(has_invalid)
                                        .trailing(
                                            RoleSelect::new(TEAM_ROLES)
                                                .label("Role of the people invited")
                                                .value(current_role)
                                                .on_value_change(move |next: &'static str| role.set(next))
                                                .into_any_element(),
                                        ),
                                )
                                .child(
                                    ActionButton::new(
                                            action.state(),
                                            invite_labels_of(sendable_count),
                                        )
                                        .r#type("submit")
                                        .size(ButtonSize::Lg)
                                        .disabled(is_send_disabled)
                                        .idle_icon(|| SendIcon::new().into_any_element()),
                                ),
                        )
                        .child(
                            AnimatedSize::new()
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex()
                                                        .items_center()
                                                        .gap_1p5()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(
                                                    InfoIcon::new().look(Look::new().size_3p5().flex_shrink_0()),
                                                )
                                                .child(
                                                    "Press Enter or a comma after each address, or paste a list",
                                                ),
                                        )
                                        .when(
                                            has_summary,
                                            |parent| {
                                                parent
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .flex()
                                                                    .flex_col()
                                                                    .gap_0p5()
                                                                    .pl_5()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .role(Role::List)
                                                            .children(
                                                                summary_lines
                                                                    .into_iter()
                                                                    .map(|line| {
                                                                        div()
                                                                            .id(format!("{:?}", line.state))
                                                                            .look(summary_look_of(line.state))
                                                                            .child(summary_line_of(line.state, line.count))
                                                                    }),
                                                            ),
                                                    )
                                            },
                                        ),
                                ),
                        ),
                ),
            )
            .child(
                PendingList::new(shown_invitations)
                    .on_resend({
                        let invitations = invitations.clone();
                        move |invitation_id: String| {
                            let next = resent_in(&invitations.peek(), &invitation_id);
                            invitations.set(next);
                        }
                    })
                    .on_revoke(move |invitation_id: String| {
                        invitations
                            .write()
                            .retain(|invitation| invitation.id != invitation_id);
                    }),
            )
    }
}

fn invite_people(_: ()) -> AnyElement {
    InvitePeople::new().into_any_element()
}

pub struct Modal01 {
    key: Key,
}

component!(Modal01);
ndekoui_gpui::default_new!(Modal01);

#[allow(dead_code)]
impl Modal01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(invite_people)
            .trigger_label("Open the invite dialog")
            .size(ModalSize::Lg)
    }
}
