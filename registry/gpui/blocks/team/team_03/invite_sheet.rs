use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::Timer;
use ndekoui_gpui::icons::{CheckIcon, InfoIcon, LoaderCircleIcon, MailIcon};
use ndekoui_gpui::motion::{Transition, TravelGroup, use_swap, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::sheet::{
    Sheet, SheetClose, SheetContent, SheetDescription, SheetHeader, SheetTitle,
};
use crate::components::ui::tabs::{Tabs, TabsList, TabsPanel, TabsTab};
use crate::components::ui::textarea::Textarea;

use super::data::{Invitation, Member, ROLE_OPTIONS, RoleName};
use super::email_chips_field::{ChipGlyph, ChipLook, EmailChipsField, FieldChip};
use super::invitation_list::{InvitationList, SwapSlot, icon_swap_of, label_swap_of, restart};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InviteTab {
    Invite,
    Invited,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AddressState {
    New,
    Pending,
    Member,
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AddressEntry {
    email: String,
    state: AddressState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SendState {
    Idle,
    Sending,
    Sent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SummaryLine {
    state: AddressState,
    text: String,
}

const PUNCTUATION_SEPARATORS: &str = ",;<>\"'()";

const SENDING_MS: u64 = 800;

const SENT_MS: u64 = 700;

fn invited_count_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().muted_foreground)
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

const SUMMARY_ORDER: [AddressState; 3] = [
    AddressState::Invalid,
    AddressState::Member,
    AddressState::Pending,
];

fn role_group_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .gap_0()
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn role_choice_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .cursor_pointer()
        .items_start()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
}

fn role_tint_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.07))
        .absolute()
        .inset_0()
        .rounded(theme().radius_lg)
}

fn empty_invited_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .border_dashed()
        .px_4()
        .py_8()
        .text_center()
}

fn chip_look_of(state: AddressState) -> ChipLook {
    match state {
        AddressState::New => ChipLook {
            color: "var(--muted-foreground)",
            icon: None,
            hint: "",
        },
        AddressState::Pending => ChipLook {
            color: "var(--warning)",
            icon: Some(ChipGlyph::Clock),
            hint: "Already invited: they get the e-mail again",
        },
        AddressState::Member => ChipLook {
            color: "var(--muted-foreground)",
            icon: Some(ChipGlyph::User),
            hint: "Already in the team: not invited again",
        },
        AddressState::Invalid => ChipLook {
            color: "var(--destructive)",
            icon: Some(ChipGlyph::AlertCircle),
            hint: "Not a valid e-mail address",
        },
    }
}

fn tab_value_of(tab: InviteTab) -> &'static str {
    match tab {
        InviteTab::Invite => "invite",
        InviteTab::Invited => "invited",
    }
}

fn tab_of(value: &str) -> Option<InviteTab> {
    if value == "invite" {
        return Some(InviteTab::Invite);
    }
    if value == "invited" {
        return Some(InviteTab::Invited);
    }
    None
}

fn role_value_of(role: RoleName) -> &'static str {
    match role {
        RoleName::Manager => "manager",
        RoleName::Member => "member",
        RoleName::Viewer => "viewer",
    }
}

fn role_of(value: &str) -> Option<RoleName> {
    let option = ROLE_OPTIONS
        .iter()
        .find(|option| role_value_of(option.value) == value)?;
    Some(option.value)
}

fn is_js_space(character: char) -> bool {
    matches!(
        character,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn is_separator(character: char) -> bool {
    let is_space = is_js_space(character);
    let is_punctuation = PUNCTUATION_SEPARATORS.contains(character);
    is_space || is_punctuation
}

fn is_email(value: &str) -> bool {
    let has_space = value.chars().any(is_js_space);
    if has_space {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    let has_second_at = domain.contains('@');
    if local.is_empty() || has_second_at {
        return false;
    }
    let dots = domain
        .char_indices()
        .filter(|(_, character)| *character == '.');
    let mut inner_dots = dots.map(|(index, _)| index);
    let last_index = domain.len().saturating_sub(1);
    inner_dots.any(|index| index > 0 && index < last_index)
}

fn normalize_address(value: &str) -> String {
    let trimmed = value.trim_matches(is_js_space);
    trimmed.to_lowercase()
}

fn split_addresses(text: &str) -> Vec<String> {
    let tokens = text.split(is_separator);
    let holds_an_address = text.contains('@');
    let mut addresses: Vec<String> = Vec::new();
    for token in tokens {
        let address = normalize_address(token);
        let is_empty = address.is_empty();
        let is_name_around = holds_an_address && !address.contains('@');
        let is_repeat = addresses.contains(&address);
        if is_empty || is_name_around || is_repeat {
            continue;
        }
        addresses.push(address);
    }
    addresses
}

fn merge_addresses(current: &[String], added: &[String]) -> Vec<String> {
    let mut merged = current.to_vec();
    for address in added {
        if !merged.contains(address) {
            merged.push(address.clone());
        }
    }
    merged
}

fn state_of(email: &str, members: &[Member], invitations: &[Invitation]) -> AddressState {
    if !is_email(email) {
        return AddressState::Invalid;
    }
    let is_member = members.iter().any(|member| member.email == email);
    if is_member {
        return AddressState::Member;
    }
    let is_pending = invitations
        .iter()
        .any(|invitation| invitation.email == email);
    if is_pending {
        return AddressState::Pending;
    }
    AddressState::New
}

fn entries_of(
    addresses: &[String],
    members: &[Member],
    invitations: &[Invitation],
) -> Vec<AddressEntry> {
    let mut entries = Vec::with_capacity(addresses.len());
    for email in addresses {
        let state = state_of(email, members, invitations);
        let email = email.clone();
        entries.push(AddressEntry { email, state });
    }
    entries
}

fn is_sendable(entry: &AddressEntry) -> bool {
    let is_new = entry.state == AddressState::New;
    let is_pending = entry.state == AddressState::Pending;
    is_new || is_pending
}

fn sendable_of(entries: Vec<AddressEntry>) -> Vec<AddressEntry> {
    let sendable = entries.into_iter().filter(is_sendable);
    sendable.collect()
}

fn chips_of(entries: &[AddressEntry]) -> Vec<FieldChip> {
    let mut chips = Vec::with_capacity(entries.len());
    for entry in entries {
        let email = entry.email.clone();
        let look = chip_look_of(entry.state);
        chips.push(FieldChip { email, look });
    }
    chips
}

fn emails_in(entries: &[AddressEntry], state: AddressState) -> Vec<String> {
    let mut emails = Vec::new();
    for entry in entries {
        if entry.state == state {
            emails.push(entry.email.clone());
        }
    }
    emails
}

fn all_emails_of(entries: &[AddressEntry]) -> Vec<String> {
    let mut emails = Vec::with_capacity(entries.len());
    for entry in entries {
        emails.push(entry.email.clone());
    }
    emails
}

fn resent_ids_of(invitations: &[Invitation], resent_emails: &[String]) -> Vec<String> {
    let mut ids = Vec::new();
    for invitation in invitations {
        let is_resent = resent_emails.contains(&invitation.email);
        if is_resent {
            ids.push(invitation.id.clone());
        }
    }
    ids
}

fn send_label_of(state: SendState, count: usize) -> String {
    if state == SendState::Sending {
        return "Sending".to_string();
    }
    if state == SendState::Sent {
        return "Sent".to_string();
    }
    if count > 1 {
        return format!("Send {count} invitations");
    }
    "Send invitation".to_string()
}

fn summary_text_of(state: AddressState, count: usize) -> String {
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

fn summary_of(entries: &[AddressEntry]) -> Vec<SummaryLine> {
    let mut lines = Vec::new();
    for state in SUMMARY_ORDER {
        let matching = entries.iter().filter(|entry| entry.state == state);
        let count = matching.count();
        if count > 0 {
            let text = summary_text_of(state, count);
            lines.push(SummaryLine { state, text });
        }
    }
    lines
}

fn has_invalid_of(lines: &[SummaryLine]) -> bool {
    lines.iter().any(|line| line.state == AddressState::Invalid)
}

fn summary_look_of(state: AddressState) -> Look {
    if state == AddressState::Invalid {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn send_key_of(state: &SendState) -> &'static str {
    match state {
        SendState::Idle => "idle",
        SendState::Sending => "sending",
        SendState::Sent => "sent",
    }
}

fn send_glyph_of(state: SendState) -> AnyElement {
    match state {
        SendState::Sending => LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        SendState::Sent => CheckIcon::new().into_any_element(),
        SendState::Idle => MailIcon::new().into_any_element(),
    }
}

struct SendButton {
    key: Key,
    state: SendState,
    count: usize,
    is_disabled: bool,
}

component!(SendButton);

impl SendButton {
    #[track_caller]
    pub fn new(state: SendState) -> Self {
        Self {
            key: Key::here(),
            state,
            count: 0,
            is_disabled: false,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn is_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }
}

impl RenderOnce for SendButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            count,
            is_disabled,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let icon_variants = icon_swap_of(reduce);
        let label_variants = label_swap_of(reduce);
        let label = send_label_of(state, count);
        let is_sending = state == SendState::Sending;
        let glyphs = use_swap(window, cx, &state, send_key_of);
        let glyph_rows = glyphs.rows();
        let labels = use_swap(window, cx, &label, String::clone);
        let label_rows = labels.rows();
        Button::new()
            .r#type("submit")
            .disabled(is_disabled)
            .aria_busy(is_sending)
            .child(
                div()
                    .look(Look::new().relative().flex())
                    .children(glyph_rows.into_iter().map(|row| {
                        SwapSlot::new(row.presence, icon_variants)
                            .key(row.key)
                            .look(Look::new().flex())
                            .child(send_glyph_of(row.item))
                    })),
            )
            .child(
                AnimatedSize::new()
                    .axis(SizeAxis::Width)
                    .r#as(AnimatedSizeAs::Span)
                    .child(div().look(Look::new().relative().flex()).children(
                        label_rows.into_iter().map(|row| {
                            SwapSlot::new(row.presence, label_variants)
                                .key(row.key.to_string())
                                .look(Look::new().whitespace_nowrap())
                                .child(row.item.to_string())
                        }),
                    )),
            )
    }
}

struct RoleTint {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(RoleTint);

impl RoleTint {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for RoleTint {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let tint = use_travel(window, cx, travel, transition);
        div()
            .look(role_tint_look())
            .data("aria-hidden", true)
            .carried(tint)
    }
}

struct RoleChoice {
    key: Key,
    role: Signal<RoleName>,
}

component!(RoleChoice);

impl RoleChoice {
    #[track_caller]
    pub fn new(role: Signal<RoleName>) -> Self {
        Self {
            key: Key::here(),
            role,
        }
    }
}

impl RenderOnce for RoleChoice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { role, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let role_tint = use_travel_group(window, cx);
        let tint_transition = spring_of(should_reduce_motion());
        let picked = role();
        let role_value = role_value_of(picked);
        let role = role;
        let change_role = move |value: String| {
            let Some(next) = role_of(&value) else {
                return;
            };
            role.set(next);
        };
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .role(Role::Group)
            .child(
                div()
                    .look(
                        Look::new()
                            .mb_1p5()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Role"),
            )
            .child(
                RadioGroup::new()
                    .look(role_group_look())
                    .value(role_value)
                    .on_value_change(change_role)
                    .children(ROLE_OPTIONS.iter().map(|option| {
                        html::label()
                            .key(option.label)
                            .look(role_choice_look())
                            .when(option.value == picked, |parent| {
                                parent.child(RoleTint::new(role_tint, tint_transition))
                            })
                            .child(
                                RadioGroupItem::new()
                                    .look(Look::new().relative().mt_0p5())
                                    .value(role_value_of(option.value)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .flex()
                                            .min_w_0()
                                            .flex_col()
                                            .gap_0p5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(option.label),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(option.line),
                                    ),
                            )
                    })),
            )
    }
}

#[allow(dead_code)]
struct SummaryNote {
    key: Key,
    id: String,
    summary: Vec<SummaryLine>,
}

component!(SummaryNote);

#[allow(dead_code)]
impl SummaryNote {
    #[track_caller]
    pub fn new(summary: Vec<SummaryLine>) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            summary,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for SummaryNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { summary, .. } = self;

        let has_summary = !summary.is_empty();
        AnimatedSize::new().child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .items_center()
                                .gap_1p5(),
                        )
                        .child(InfoIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
                        .child("Press Enter or a comma after each address, or paste a list"),
                )
                .when(has_summary, |parent| {
                    parent.child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5().pl_5())
                            .role(Role::List)
                            .children(summary.into_iter().map(|line| {
                                div()
                                    .id(line.text.clone())
                                    .look(summary_look_of(line.state))
                                    .child(line.text.clone())
                            })),
                    )
                }),
        )
    }
}

struct InvitedPanel {
    key: Key,
    invitations: Vec<Invitation>,
    on_tab_change: EventHandler<InviteTab>,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(InvitedPanel);

impl InvitedPanel {
    #[track_caller]
    pub fn new(invitations: Vec<Invitation>) -> Self {
        Self {
            key: Key::here(),
            invitations,
            on_tab_change: Callback::new(|_| {}),
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn on_tab_change(mut self, on_tab_change: impl Fn(InviteTab) + 'static) -> Self {
        self.on_tab_change = Callback::new(on_tab_change);
        self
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

impl RenderOnce for InvitedPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            invitations,
            on_tab_change,
            on_resend,
            on_revoke,
            ..
        } = self;

        let has_invitations = !invitations.is_empty();
        div()
            .look(Look::new().flex().flex_col().gap_3().px_5().pt_4().pb_5())
            .map(|parent| {
                if has_invitations {
                    return parent.child(
                        InvitationList::new(invitations)
                            .is_compact(true)
                            .on_resend(move |event| on_resend.call(event))
                            .on_revoke(move |event| on_revoke.call(event)),
                    );
                }
                parent.child(
                    div()
                        .look(empty_invited_look())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("No pending invitation"),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| on_tab_change.call(InviteTab::Invite))
                                .child("Invite people"),
                        ),
                )
            })
    }
}

pub struct InviteSheet {
    key: Key,
    open: bool,
    on_open_change: EventHandler<bool>,
    tab: InviteTab,
    on_tab_change: EventHandler<InviteTab>,
    team_name: &'static str,
    members: &'static [Member],
    invitations: Signal<Vec<Invitation>>,
    on_send: EventHandler<(Vec<String>, RoleName)>,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(InviteSheet);

#[allow(dead_code)]
impl InviteSheet {
    #[track_caller]
    pub fn new(
        tab: InviteTab,
        members: &'static [Member],
        invitations: Signal<Vec<Invitation>>,
    ) -> Self {
        Self {
            key: Key::here(),
            open: false,
            on_open_change: Callback::new(|_| {}),
            tab,
            on_tab_change: Callback::new(|_| {}),
            team_name: "",
            members,
            invitations,
            on_send: Callback::new(|_| {}),
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Callback::new(on_open_change);
        self
    }

    pub fn on_tab_change(mut self, on_tab_change: impl Fn(InviteTab) + 'static) -> Self {
        self.on_tab_change = Callback::new(on_tab_change);
        self
    }

    pub fn team_name(mut self, team_name: &'static str) -> Self {
        self.team_name = team_name;
        self
    }

    pub fn on_send(mut self, on_send: impl Fn((Vec<String>, RoleName)) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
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

impl RenderOnce for InviteSheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            open,
            on_open_change,
            tab,
            on_tab_change,
            team_name,
            members,
            invitations,
            on_send,
            on_resend,
            on_revoke,
            ..
        } = self;

        let addresses = use_signal(window, cx, Vec::<String>::new);
        let draft = use_signal(window, cx, String::new);
        let role = use_signal(window, cx, || RoleName::Member);
        let note = use_signal(window, cx, String::new);
        let send_state = use_signal(window, cx, || SendState::Idle);
        let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
        let field_id = use_id(window, cx);
        let summary_id = use_id(window, cx);
        let note_id = use_id(window, cx);
        let title = format!("Invite to {team_name}");
        let cancel_look = button_variants(ButtonVariant::Ghost, ButtonSize::Default);
        let listed = invitations();
        let typed = split_addresses(&draft.read());
        let with_draft = merge_addresses(&addresses.read(), &typed);
        let with_draft_entries = entries_of(&with_draft, members, &listed);
        let sendable = sendable_of(with_draft_entries);
        let send_count = sendable.len();
        let is_send_disabled = send_count == 0;
        let entries = entries_of(&addresses.read(), members, &listed);
        let summary = summary_of(&entries);
        let has_invalid = has_invalid_of(&summary);
        let chips = chips_of(&entries);
        let listed_count = listed.len();
        let invitation_count = listed_count as f64;
        let tab_value = tab_value_of(tab);
        let current_state = send_state();
        let deliver = {
            let addresses = addresses.clone();
            let invitations = invitations.clone();
            let note = note.clone();
            let on_resend = on_resend.clone();
            let role = role.clone();
            move |queued: Vec<AddressEntry>| {
                let new_emails = emails_in(&queued, AddressState::New);
                let resent_emails = emails_in(&queued, AddressState::Pending);
                let sent_emails = all_emails_of(&queued);
                let has_new = !new_emails.is_empty();
                if has_new {
                    let picked = *role.peek();
                    on_send.call((new_emails, picked));
                }
                let resent_ids = resent_ids_of(&invitations.peek(), &resent_emails);
                for invitation_id in resent_ids {
                    on_resend.call(invitation_id);
                }
                addresses
                    .write()
                    .retain(|email| !sent_emails.contains(email));
                note.set(String::new());
            }
        };
        let send = {
            let addresses = addresses.clone();
            let draft = draft.clone();
            let on_tab_change = on_tab_change.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_idle = *send_state.peek() == SendState::Idle;
                if !is_idle {
                    return;
                }
                let typed = split_addresses(&draft.peek());
                let merged = merge_addresses(&addresses.peek(), &typed);
                let merged_entries = entries_of(&merged, members, &invitations.peek());
                let queued = sendable_of(merged_entries);
                addresses.set(merged);
                draft.set(String::new());
                if queued.is_empty() {
                    return;
                }
                send_state.set(SendState::Sending);
                restart(
                    timer,
                    {
                        let deliver = deliver.clone();
                        let on_tab_change = on_tab_change.clone();
                        let send_state = send_state.clone();
                        let timer = timer.clone();
                        move || {
                            deliver(queued);
                            send_state.set(SendState::Sent);
                            restart(
                                timer,
                                {
                                    let on_tab_change = on_tab_change.clone();
                                    let send_state = send_state.clone();
                                    move || {
                                        send_state.set(SendState::Idle);
                                        on_tab_change.call(InviteTab::Invited);
                                    }
                                },
                                SENT_MS,
                            );
                        }
                    },
                    SENDING_MS,
                );
            }
        };
        let commit = {
            let addresses = addresses.clone();
            let draft = draft.clone();
            move |text: String| {
                let added = split_addresses(&text);
                let merged = merge_addresses(&addresses.peek(), &added);
                addresses.set(merged);
                draft.set(String::new());
            }
        };
        let remove_email = move |email: String| {
            addresses.write().retain(|item| *item != email);
        };
        let change_tab = {
            let on_tab_change = on_tab_change.clone();
            move |value: String| {
                let Some(picked) = tab_of(&value) else {
                    return;
                };
                on_tab_change.call(picked);
            }
        };
        Sheet::new()
            .open(open)
            .on_open_change(move |event| on_open_change.call(event))
            .child(
                SheetContent::new()
                    .look(
                        Look::new()
                            .bottom_auto()
                            .max_h(vh(100.0) + px(-16.0))
                            .max_w(rems(28.0))
                            .gap_0()
                            .p_0(),
                    )
                    .child(
                        SheetHeader::new()
                            .look(Look::new().px_5().pt_5().pb_3())
                            .child(SheetTitle::new().child(title))
                            .child(
                                SheetDescription::new()
                                    .child("They get an e-mail with a link to join the team"),
                            ),
                    )
                    .child(
                        Tabs::new()
                            .look(Look::new().gap_0())
                            .value(tab_value)
                            .on_value_change(change_tab)
                            .child(
                                TabsList::new()
                                    .look(Look::new().mx_5())
                                    .aria_label("Invitations")
                                    .child(TabsTab::new().value("invite").child("Invite"))
                                    .child(
                                        TabsTab::new()
                                            .value("invited")
                                            .child("Invited")
                                            .child(
                                                MotionNumber::new()
                                                    .look(invited_count_look())
                                                    .value(invitation_count),
                                            ),
                                    ),
                            )
                            .child(
                                AnimatedSize::new()
                                    .look(Look::new().m_0())
                                    .content_look(Look::new().p_0())
                                    .child(
                                        TabsPanel::new()
                                            .look(Look::new().rounded_none())
                                            .value("invite")
                                            .child(
                                                control::form(
                                                    send,
                                                    div()
                                                        .look(
                                                            Look::new().flex().flex_col().gap_5().px_5().pt_4().pb_5(),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(Look::new().flex().flex_col().gap_1p5())
                                                                .child(
                                                                    html::label()
                                                                        .look(
                                                                            Look::new()
                                                                                .text_size(px(13.0))
                                                                                .font_weight(FontWeight::MEDIUM),
                                                                        )
                                                                        .r#for(field_id.clone())
                                                                        .child("E-mail addresses"),
                                                                )
                                                                .child(
                                                                    EmailChipsField::new(chips)
                                                                        .id(field_id.clone())
                                                                        .draft(draft())
                                                                        .is_invalid(has_invalid)
                                                                        .described_by(summary_id.clone())
                                                                        .on_draft_change(move |next: String| draft.set(next))
                                                                        .on_commit(commit)
                                                                        .on_remove(remove_email),
                                                                )
                                                                .child(SummaryNote::new(summary).id(summary_id.clone())),
                                                        )
                                                        .child(RoleChoice::new(role))
                                                        .child(
                                                            div()
                                                                .look(Look::new().flex().flex_col().gap_1p5())
                                                                .child(
                                                                    html::label()
                                                                        .look(
                                                                            Look::new()
                                                                                .text_size(px(13.0))
                                                                                .font_weight(FontWeight::MEDIUM),
                                                                        )
                                                                        .r#for(note_id.clone())
                                                                        .child("Note")
                                                                        .child(
                                                                            div()
                                                                                .look(
                                                                                    Look::new()
                                                                                        .text_color(theme().muted_foreground)
                                                                                        .font_weight(FontWeight::NORMAL),
                                                                                )
                                                                                .child(" (optional)"),
                                                                        ),
                                                                )
                                                                .child(
                                                                    Textarea::new()
                                                                        .id(note_id)
                                                                        .placeholder("Added to the invitation e-mail")
                                                                        .value(note())
                                                                        .on_value_change(move |text: String| note.set(text)),
                                                                ),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new().flex().items_center().justify_end().gap_2(),
                                                                )
                                                                .child(SheetClose::new().look(cancel_look).child("Cancel"))
                                                                .child(
                                                                    SendButton::new(current_state)
                                                                        .count(send_count)
                                                                        .is_disabled(is_send_disabled),
                                                                ),
                                                        ),
                                                ),
                                            ),
                                    )
                                    .child(
                                        TabsPanel::new()
                                            .look(Look::new().rounded_none())
                                            .value("invited")
                                            .child(
                                                InvitedPanel::new(listed)
                                                    .on_tab_change(move |event| on_tab_change.call(event))
                                                    .on_resend(move |event| on_resend.call(event))
                                                    .on_revoke(move |event| on_revoke.call(event)),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
