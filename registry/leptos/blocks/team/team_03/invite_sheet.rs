//! Invites people the way the invite dialog does: every address becomes a
//! chip tinted by what sending does to it, a summary says what is skipped
//! or sent again, and sending morphs the button before the Invited tab
//! shows the rows.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::Timer;
use ndekoui_leptos::icons::{CheckIcon, InfoIcon, LoaderCircleIcon, MailIcon};
use ndekoui_leptos::motion::{Transition, TravelGroup, use_swap, use_travel, use_travel_group};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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

use super::data::{Invitation, Member, ROLE_OPTIONS, Role, RoleOption};
use super::email_chips_field::{ChipGlyph, ChipLook, EmailChipsField, FieldChip};
use super::invitation_list::{
    InvitationList, SwapSlot, icon_swap_of, label_swap_of, restart, stop,
};

/// The tab the sheet shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InviteTab {
    Invite,
    Invited,
}

/// What sending does to an address: a new invitation, the e-mail again for
/// a pending one, nothing for a member or a typo.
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

/// Where a send stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

const INVITED_COUNT: &str = "bg-foreground/[0.06] text-muted-foreground h-5 min-w-5 items-center justify-center rounded-sm px-1.5 text-xs";

const SUMMARY_ORDER: [AddressState; 3] = [
    AddressState::Invalid,
    AddressState::Member,
    AddressState::Pending,
];

const ROLE_GROUP: &str =
    "bg-card hairline-ring ring-border gap-0 rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROLE_CHOICE: &str = "relative flex cursor-pointer items-start gap-3 rounded-lg px-3 py-2.5";

const ROLE_TINT: &str = "bg-primary/[0.07] absolute inset-0 rounded-lg";

const EMPTY_INVITED: &str = "hairline-border border-foreground/20 flex flex-col items-center gap-3 rounded-xl border-dashed px-4 py-8 text-center";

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

fn role_value_of(role: Role) -> &'static str {
    match role {
        Role::Manager => "manager",
        Role::Member => "member",
        Role::Viewer => "viewer",
    }
}

fn role_of(value: &str) -> Option<Role> {
    let option = ROLE_OPTIONS
        .iter()
        .find(|option| role_value_of(option.value) == value)?;
    Some(option.value)
}

/// The characters JavaScript's `\s` matches.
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

/// Whether `value` reads as an e-mail address: no spaces, one `@`, and a
/// dot inside the part after it.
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

/// The addresses in what was typed or pasted; words around an address,
/// such as names copied from a mail, are left out.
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

/// The invitations whose address is sent again.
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

fn summary_class_of(state: AddressState) -> &'static str {
    if state == AddressState::Invalid {
        return "text-destructive-ink";
    }
    "text-muted-foreground"
}

fn summary_line_of(line: SummaryLine) -> impl IntoView {
    let class = summary_class_of(line.state);
    view! { <li class=class>{line.text}</li> }
}

fn send_glyph_of(state: SendState) -> AnyView {
    match state {
        SendState::Sending => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        SendState::Sent => view! { <CheckIcon /> }.into_any(),
        SendState::Idle => view! { <MailIcon /> }.into_any(),
    }
}

/// The send button becomes its next state: its icon swaps, its label
/// crossfades and its width follows.
#[component]
fn SendButton(
    #[prop(into)] state: Signal<SendState>,
    count: Signal<usize>,
    is_disabled: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = Signal::derive(move || icon_swap_of(should_reduce_motion.get()));
    let label_variants = Signal::derive(move || label_swap_of(should_reduce_motion.get()));
    let label = Signal::derive(move || send_label_of(state.get(), count.get()));
    let busy = move || {
        let is_sending = state.get() == SendState::Sending;
        is_sending.to_string()
    };
    let glyphs = use_swap(state, |state: &SendState| *state);
    let labels = use_swap(label, String::clone);
    view! {
        <Button r#type="submit" disabled=is_disabled attr:aria-busy=busy>
            <span class="relative flex">
                <For each=move || glyphs.rows() key=|row| row.key let:row>
                    <SwapSlot class="flex" presence=row.presence motion=icon_variants>
                        {send_glyph_of(row.item)}
                    </SwapSlot>
                </For>
            </span>
            <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span>
                <span class="relative flex">
                    <For each=move || labels.rows() key=|row| row.key.clone() let:row>
                        <SwapSlot class="whitespace-nowrap" presence=row.presence motion=label_variants>
                            {row.item}
                        </SwapSlot>
                    </For>
                </span>
            </AnimatedSize>
        </Button>
    }
}

/// The tint behind the picked role, travelling to the next pick as a
/// `layoutId` does.
#[component]
fn RoleTint(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let tint = use_travel(travel, transition);
    view! { <span node_ref=tint.node() aria-hidden="true" class=ROLE_TINT></span> }
}

/// The role the people invited get, the tint travelling to the pick.
#[component]
fn RoleChoice(role: RwSignal<Role>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let role_tint = use_travel_group();
    let tint_transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let role_value = Signal::derive(move || {
        let value = role_value_of(role.get());
        value.to_string()
    });
    let change_role = Callback::new(move |value: String| {
        let Some(picked) = role_of(&value) else {
            return;
        };
        role.set(picked);
    });
    let option_of = move |option: &'static RoleOption| {
        let value = option.value;
        let item_value = role_value_of(value);
        let is_picked = move || role.get() == value;
        view! {
            <label class=ROLE_CHOICE>
                <Show when=is_picked>
                    <RoleTint travel=role_tint transition=tint_transition />
                </Show>
                <RadioGroupItem value=item_value class="relative mt-0.5" />
                <span class="relative flex min-w-0 flex-col gap-0.5">
                    <span class="text-[13px] font-medium">{option.label}</span>
                    <span class="text-muted-foreground text-xs">{option.line}</span>
                </span>
            </label>
        }
    };
    // Built inside the group, so each item finds it.
    let options = move || {
        let options = ROLE_OPTIONS.iter().map(option_of);
        options.collect_view()
    };
    view! {
        <fieldset class="flex flex-col gap-1.5">
            <legend class="mb-1.5 text-[13px] font-medium">"Role"</legend>
            <RadioGroup value=role_value on_value_change=change_role class=ROLE_GROUP>
                {options}
            </RadioGroup>
        </fieldset>
    }
}

/// What the typed addresses will do once sent, under the field.
#[component]
fn SummaryNote(id: String, summary: Memo<Vec<SummaryLine>>) -> impl IntoView {
    let has_summary = move || summary.with(|lines| !lines.is_empty());
    let lines = move || {
        let lines = summary.get().into_iter().map(summary_line_of);
        lines.collect_view()
    };
    view! {
        <AnimatedSize>
            <div id=id class="flex flex-col gap-0.5 text-xs">
                <p class="text-muted-foreground flex items-center gap-1.5">
                    <InfoIcon class="size-3.5 shrink-0" />
                    "Press Enter or a comma after each address, or paste a list"
                </p>
                <Show when=has_summary>
                    <ul class="flex flex-col gap-0.5 pl-5">{lines}</ul>
                </Show>
            </div>
        </AnimatedSize>
    }
}

/// The invitations already sent, or a way back to the Invite tab.
#[component]
fn InvitedPanel(
    invitations: Signal<Vec<Invitation>>,
    on_tab_change: Callback<InviteTab>,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let has_invitations = move || invitations.with(|list| !list.is_empty());
    let show_invite_tab = move |_| on_tab_change.run(InviteTab::Invite);
    let empty = move || {
        view! {
            <div class=EMPTY_INVITED>
                <p class="text-sm font-medium">"No pending invitation"</p>
                <Button variant=ButtonVariant::Outline on_click=show_invite_tab>
                    "Invite people"
                </Button>
            </div>
        }
    };
    view! {
        <div class="flex flex-col gap-3 px-5 pt-4 pb-5">
            <Show when=has_invitations fallback=empty>
                <InvitationList
                    invitations=invitations
                    is_compact=true
                    on_resend=on_resend
                    on_revoke=on_revoke
                />
            </Show>
        </div>
    }
}

/// Invites people the way the invite dialog does: every address becomes a
/// chip tinted by what sending does to it, a summary says what is skipped
/// or sent again, and sending morphs the button before the Invited tab
/// shows the rows.
#[component]
pub fn InviteSheet(
    #[prop(into)] open: Signal<bool>,
    on_open_change: Callback<bool>,
    #[prop(into)] tab: Signal<InviteTab>,
    on_tab_change: Callback<InviteTab>,
    team_name: &'static str,
    members: &'static [Member],
    #[prop(into)] invitations: Signal<Vec<Invitation>>,
    on_send: Callback<(Vec<String>, Role)>,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let addresses = RwSignal::new(Vec::<String>::new());
    let draft = RwSignal::new(String::new());
    let role = RwSignal::new(Role::Member);
    let note = RwSignal::new(String::new());
    let send_state = RwSignal::new(SendState::Idle);
    let timer = StoredValue::new(None::<Timer>);
    let field_id = StoredValue::new(use_id());
    let summary_id = StoredValue::new(use_id());
    let note_id = StoredValue::new(use_id());
    let title = StoredValue::new(format!("Invite to {team_name}"));
    let ghost_class = button_variants(ButtonVariant::Ghost, ButtonSize::Default);
    let cancel_class = StoredValue::new(ghost_class);
    let entries_in =
        move |list: &[String]| invitations.with(|pending| entries_of(list, members, pending));
    let with_draft = Memo::new(move |_| {
        let typed = draft.with(|text| split_addresses(text));
        addresses.with(|current| merge_addresses(current, &typed))
    });
    let sendable = Memo::new(move |_| {
        let entries = with_draft.with(|list| entries_in(list));
        sendable_of(entries)
    });
    let send_count = Signal::derive(move || sendable.with(Vec::len));
    let is_send_disabled = Signal::derive(move || send_count.get() == 0);
    let entries = Memo::new(move |_| addresses.with(|list| entries_in(list)));
    let summary = Memo::new(move |_| entries.with(|list| summary_of(list)));
    let has_invalid = Signal::derive(move || summary.with(|lines| has_invalid_of(lines)));
    let chips = Signal::derive(move || entries.with(|list| chips_of(list)));
    let tab_value = Signal::derive(move || {
        let value = tab_value_of(tab.get());
        value.to_string()
    });
    let invitation_count = Signal::derive(move || {
        let count = invitations.with(Vec::len);
        count as f64
    });
    on_cleanup(move || stop(timer));
    let deliver = move |queued: Vec<AddressEntry>| {
        let new_emails = emails_in(&queued, AddressState::New);
        let resent_emails = emails_in(&queued, AddressState::Pending);
        let sent_emails = all_emails_of(&queued);
        let has_new = !new_emails.is_empty();
        if has_new {
            let picked = role.get_untracked();
            on_send.run((new_emails, picked));
        }
        let resent_ids = invitations.with_untracked(|list| resent_ids_of(list, &resent_emails));
        for invitation_id in resent_ids {
            on_resend.run(invitation_id);
        }
        addresses.update(|current| current.retain(|email| !sent_emails.contains(email)));
        note.set(String::new());
    };
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let is_idle = send_state.get_untracked() == SendState::Idle;
        if !is_idle {
            return;
        }
        let merged = with_draft.get_untracked();
        let queued = sendable.get_untracked();
        addresses.set(merged);
        draft.set(String::new());
        if queued.is_empty() {
            return;
        }
        send_state.set(SendState::Sending);
        restart(
            timer,
            move || {
                deliver(queued);
                send_state.set(SendState::Sent);
                restart(
                    timer,
                    move || {
                        send_state.set(SendState::Idle);
                        on_tab_change.run(InviteTab::Invited);
                    },
                    SENT_MS,
                );
            },
            SENDING_MS,
        );
    };
    let commit = Callback::new(move |text: String| {
        let added = split_addresses(&text);
        addresses.update(|current| *current = merge_addresses(current, &added));
        draft.set(String::new());
    });
    let change_draft = Callback::new(move |next: String| draft.set(next));
    let remove_email = Callback::new(move |email: String| {
        addresses.update(|current| current.retain(|item| *item != email));
    });
    let change_note = Callback::new(move |text: String| note.set(text));
    let change_tab = Callback::new(move |value: String| {
        let Some(picked) = tab_of(&value) else {
            return;
        };
        on_tab_change.run(picked);
    });
    view! {
        <Sheet open=open on_open_change=on_open_change>
            <SheetContent class="bottom-auto max-h-[calc(100dvh-1rem)] max-w-md gap-0 p-0">
                <SheetHeader class="px-5 pt-5 pb-3">
                    <SheetTitle>{title.get_value()}</SheetTitle>
                    <SheetDescription>
                        "They get an e-mail with a link to join the team"
                    </SheetDescription>
                </SheetHeader>
                <Tabs value=tab_value on_value_change=change_tab class="gap-0">
                    <TabsList attr:aria-label="Invitations" class="mx-5">
                        <TabsTab value="invite">"Invite"</TabsTab>
                        <TabsTab value="invited">
                            "Invited"
                            <MotionNumber value=invitation_count class=INVITED_COUNT />
                        </TabsTab>
                    </TabsList>
                    <AnimatedSize class="m-0" content_class="p-0">
                        <TabsPanel value="invite" class="rounded-none">
                            <form
                                on:submit=send
                                autocomplete="off"
                                class="flex flex-col gap-5 px-5 pt-4 pb-5"
                            >
                                <div class="flex flex-col gap-1.5">
                                    <label for=field_id.get_value() class="text-[13px] font-medium">
                                        "E-mail addresses"
                                    </label>
                                    <EmailChipsField
                                        id=field_id.get_value()
                                        chips=chips
                                        draft=draft
                                        is_invalid=has_invalid
                                        described_by=summary_id.get_value()
                                        on_draft_change=change_draft
                                        on_commit=commit
                                        on_remove=remove_email
                                    />
                                    <SummaryNote id=summary_id.get_value() summary=summary />
                                </div>
                                <RoleChoice role=role />
                                <div class="flex flex-col gap-1.5">
                                    <label for=note_id.get_value() class="text-[13px] font-medium">
                                        "Note"
                                        <span class="text-muted-foreground font-normal">
                                            " (optional)"
                                        </span>
                                    </label>
                                    <Textarea
                                        attr:id=note_id.get_value()
                                        attr:placeholder="Added to the invitation e-mail"
                                        value=note
                                        on_value_change=change_note
                                    />
                                </div>
                                <div class="flex items-center justify-end gap-2">
                                    <SheetClose class=cancel_class.get_value()>"Cancel"</SheetClose>
                                    <SendButton
                                        state=send_state
                                        count=send_count
                                        is_disabled=is_send_disabled
                                    />
                                </div>
                            </form>
                        </TabsPanel>
                        <TabsPanel value="invited" class="rounded-none">
                            <InvitedPanel
                                invitations=invitations
                                on_tab_change=on_tab_change
                                on_resend=on_resend
                                on_revoke=on_revoke
                            />
                        </TabsPanel>
                    </AnimatedSize>
                </Tabs>
            </SheetContent>
        </Sheet>
    }
}
