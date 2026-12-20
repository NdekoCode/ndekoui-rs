//! Several addresses at once, each a chip tinted by what sending does to
//! it, and the role of the batch inside the field. Sending morphs the
//! button to Sent, then the popover closes and the invitations join the
//! list.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::Timer;
use ndekoui_leptos::icons::{
    AlertCircleIcon, CheckIcon, ClockIcon, EyeIcon, Icon, IconProps, InfoIcon, LoaderCircleIcon,
    SendIcon, UserIcon, UserPenIcon, UserRoundPlusIcon, XIcon,
};
use ndekoui_leptos::motion::{
    BothNodes, CubicBezier, LayoutSlide, PresenceItem, PresenceMode, PresenceMotion, PresenceRow,
    Target, Transition, use_layout_slide, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::recipes::{CONTROL_RECIPE, ControlSize};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chip::Chip;
use crate::components::ui::popover::{
    Align, InitialFocusTarget, InteractionType, OpenChangeReason, Popover, PopoverContent,
    PopoverDescription, PopoverTitle, PopoverTrigger,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::data::{Role, role_label_of, role_of, role_value_of};
use super::member_parts::{SwapSlot, icon_swap_of, label_swap_of, restart, stop};

/// What sending does to an address: a new invitation, nothing for a
/// pending one or a typo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AddressState {
    New,
    Pending,
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AddressEntry {
    email: String,
    state: AddressState,
}

/// Where a send stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SendState {
    Idle,
    Sending,
    Sent,
}

/// How a chip looks for what sending does with its address.
#[derive(Clone, Copy)]
struct ChipLook {
    color: &'static str,
    icon: Option<Icon>,
    hint: &'static str,
}

/// A role to pick for the people invited, with what it lets them do.
struct RoleOption {
    value: Role,
    line: &'static str,
    color: &'static str,
    icon: Icon,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SummaryLine {
    text: String,
    is_error: bool,
}

const PUNCTUATION_SEPARATORS: &str = ",;<>\"'()";

const COMMIT_KEYS: [&str; 5] = ["Enter", ",", ";", " ", "Tab"];

const SENDING_MS: u64 = 800;

const SENT_MS: u64 = 900;

const CHIP_GLYPH_STROKE: f64 = 2.25;

const ROLE_OPTIONS: &[RoleOption] = &[
    RoleOption {
        value: Role::Member,
        line: "Tracks time and works on tasks",
        color: "var(--info)",
        icon: UserIcon,
    },
    RoleOption {
        value: Role::Manager,
        line: "Also invites people and changes the team",
        color: "var(--success)",
        icon: UserPenIcon,
    },
    RoleOption {
        value: Role::Viewer,
        line: "Reads tasks and reports without editing them",
        color: "var(--muted-foreground)",
        icon: EyeIcon,
    },
];

const PRESENCE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PRESENCE_OUT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

/// Motion's own transition for an opacity that names none.
const MOTION_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

/// Motion's own transition for a `layout` element that names none.
const LAYOUT_TRANSITION: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const CHIP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: CHIP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: CHIP_HIDDEN,
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const CHIP_FADE: PresenceMotion = PresenceMotion {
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
    transition: MOTION_DEFAULT,
    delay: 0.0,
    exit_transition: MOTION_DEFAULT,
    exit_delay: 0.0,
};

const FIELD: &str = "flex min-h-9 cursor-text items-start gap-1 p-1";

const FIELD_FOCUS: &str =
    "focus-within:border-foreground/30 focus-within:ring-ring/25 focus-within:ring-[3px]";

const CHIPS: &str = "relative flex max-h-[5.5rem] min-w-0 flex-1 flex-wrap items-center gap-1 overflow-y-auto overscroll-contain";

const CHIP: &str = "h-6 max-w-full gap-1 pr-0.5 pl-1.5 text-xs";

const REMOVE: &str = "hover:bg-foreground/10 focus-visible:ring-ring/25 flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-[5px] opacity-70 outline-none hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-[3px]";

const INPUT: &str = "placeholder:text-muted-foreground/75 h-7 min-w-32 flex-1 bg-transparent px-1.5 text-base outline-none md:text-[13px]";

const ROLE_TRIGGER: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground data-popup-open:bg-foreground/5 w-auto shrink-0 gap-1 border-transparent bg-transparent px-2 shadow-none ring-0 dark:bg-transparent";

fn chip_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE;
    }
    CHIP_PRESENCE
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
            icon: Some(ClockIcon),
            hint: "Already invited: resend it from the list",
        },
        AddressState::Invalid => ChipLook {
            color: "var(--destructive)",
            icon: Some(AlertCircleIcon),
            hint: "Not a valid e-mail address",
        },
    }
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

fn state_of(email: &str, taken_emails: &[String]) -> AddressState {
    if !is_email(email) {
        return AddressState::Invalid;
    }
    let is_taken = taken_emails.iter().any(|taken| taken == email);
    if is_taken {
        return AddressState::Pending;
    }
    AddressState::New
}

fn entries_of(addresses: &[String], taken_emails: &[String]) -> Vec<AddressEntry> {
    let mut entries = Vec::with_capacity(addresses.len());
    for email in addresses {
        let state = state_of(email, taken_emails);
        let email = email.clone();
        entries.push(AddressEntry { email, state });
    }
    entries
}

fn new_emails_of(entries: &[AddressEntry]) -> Vec<String> {
    let mut emails = Vec::new();
    for entry in entries {
        if entry.state == AddressState::New {
            emails.push(entry.email.clone());
        }
    }
    emails
}

fn state_by_email(entries: &[AddressEntry], email: &str) -> Option<AddressState> {
    let found = entries.iter().find(|entry| entry.email == email)?;
    Some(found.state)
}

fn last_email_of(entries: &[AddressEntry]) -> Option<String> {
    let last = entries.last()?;
    Some(last.email.clone())
}

fn count_in(entries: &[AddressEntry], state: AddressState) -> usize {
    let matching = entries.iter().filter(|entry| entry.state == state);
    matching.count()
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

fn invalid_line_of(count: usize) -> Option<SummaryLine> {
    if count == 0 {
        return None;
    }
    if count == 1 {
        return Some(SummaryLine {
            text: "1 address is not valid. Fix or remove it".to_string(),
            is_error: true,
        });
    }
    Some(SummaryLine {
        text: format!("{count} addresses are not valid. Fix or remove them"),
        is_error: true,
    })
}

fn pending_line_of(count: usize) -> Option<SummaryLine> {
    if count == 0 {
        return None;
    }
    if count == 1 {
        return Some(SummaryLine {
            text: "1 address already has an invitation and is skipped".to_string(),
            is_error: false,
        });
    }
    Some(SummaryLine {
        text: format!("{count} addresses already have an invitation and are skipped"),
        is_error: false,
    })
}

fn summary_of(entries: &[AddressEntry]) -> Vec<SummaryLine> {
    let invalid_count = count_in(entries, AddressState::Invalid);
    let pending_count = count_in(entries, AddressState::Pending);
    let lines = [
        invalid_line_of(invalid_count),
        pending_line_of(pending_count),
    ];
    let present = lines.into_iter().flatten();
    present.collect()
}

fn has_invalid_of(lines: &[SummaryLine]) -> bool {
    lines.iter().any(|line| line.is_error)
}

fn summary_class_of(is_error: bool) -> &'static str {
    if is_error {
        return "text-destructive-ink";
    }
    "text-muted-foreground"
}

fn summary_line_of(line: SummaryLine) -> impl IntoView {
    let class = summary_class_of(line.is_error);
    view! { <li class=class>{line.text}</li> }
}

fn send_key_of(state: &SendState) -> &'static str {
    match state {
        SendState::Idle => "idle",
        SendState::Sending => "sending",
        SendState::Sent => "sent",
    }
}

fn send_glyph_of(state: SendState) -> AnyView {
    match state {
        SendState::Sending => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        SendState::Sent => view! { <CheckIcon /> }.into_any(),
        SendState::Idle => view! { <SendIcon /> }.into_any(),
    }
}

fn chip_glyph_of(icon: Icon) -> AnyView {
    let props = IconProps::builder().stroke_width(CHIP_GLYPH_STROKE).build();
    icon(props)
}

fn role_item_label_of(option: &RoleOption) -> ItemLabel {
    let value = role_value_of(option.value);
    let label = role_label_of(option.value);
    ItemLabel::new(value, label)
}

fn role_item_labels() -> Vec<ItemLabel> {
    let labels = ROLE_OPTIONS.iter().map(role_item_label_of);
    labels.collect()
}

fn role_item_of(option: &'static RoleOption) -> impl IntoView {
    let tile_style = format!("--chip:{}", option.color);
    let props = IconProps::builder().class("size-3.5 text-current").build();
    let glyph = (option.icon)(props);
    let value = role_value_of(option.value);
    let label = role_label_of(option.value);
    view! {
        <SelectItem value=value class="h-auto py-1.5">
            <span
                style=tile_style
                class="chip-3d flex size-7 shrink-0 items-center justify-center rounded-md"
            >
                {glyph}
            </span>
            <span class="flex min-w-0 flex-col">
                <span class="text-foreground text-[13px] font-medium">{label}</span>
                <span class="text-muted-foreground truncate text-xs leading-snug">
                    {option.line}
                </span>
            </span>
        </SelectItem>
    }
}

fn same_keys(
    drawn: &[PresenceItem<String, AddressEntry>],
    next: &[PresenceItem<String, AddressEntry>],
) -> bool {
    let drawn_keys = drawn.iter().map(|row| &row.key);
    let next_keys = next.iter().map(|row| &row.key);
    drawn_keys.eq(next_keys)
}

/// The send button becomes its next state: its icon swaps, its label
/// crossfades and its width follows.
#[component]
fn SendButton(
    state: RwSignal<SendState>,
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
    let glyphs = use_swap(state, send_key_of);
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
                        <SwapSlot
                            class="whitespace-nowrap"
                            presence=row.presence
                            motion=label_variants
                        >
                            {row.item}
                        </SwapSlot>
                    </For>
                </span>
            </AnimatedSize>
        </Button>
    }
}

/// The role the people invited get, inside the field.
#[component]
fn RoleSelect(role: RwSignal<Role>) -> impl IntoView {
    let items = role_item_labels();
    let value = Signal::derive(move || {
        let value = role_value_of(role.get());
        Some(value.to_string())
    });
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let Some(picked) = role_of(&next) else {
            return;
        };
        role.set(picked);
    };
    let role_items = move || {
        let items = ROLE_OPTIONS.iter().map(role_item_of);
        items.collect_view()
    };
    view! {
        <Select items=items value=value on_value_change=change_value>
            <SelectTrigger
                size=ControlSize::Sm
                attr:aria-label="Role of the people invited"
                class=ROLE_TRIGGER
            >
                <SelectValue />
            </SelectTrigger>
            <SelectContent align=Align::End class="w-72">
                {role_items}
            </SelectContent>
        </Select>
    }
}

/// One address, scaling in and out while the others slide to their new
/// places.
#[component]
fn AddressChip(
    first: AddressEntry,
    entries: Memo<Vec<AddressEntry>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    slide: LayoutSlide,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let email = first.email;
    let first_state = first.state;
    let state_email = email.clone();
    // A row keeps its first item: read the state anew, and keep the last
    // one once the chip leaves.
    let state = Memo::new(move |previous: Option<&AddressState>| {
        let found = entries.with(|all| state_by_email(all, &state_email));
        let kept = previous.copied().unwrap_or(first_state);
        found.unwrap_or(kept)
    });
    let look = move || chip_look_of(state.get());
    let color = Signal::derive(move || {
        let color = look().color;
        color.to_string()
    });
    let hint = move || look().hint;
    let has_hint = move || !hint().is_empty();
    let glyph = move || {
        let icon = look().icon;
        icon.map(chip_glyph_of)
    };
    let remove_label = format!("Remove {email}");
    let removed = email.clone();
    let remove = move |_| on_remove.run(removed.clone());
    let nodes = BothNodes(presence.node(), slide.item());
    view! {
        <li
            title=hint
            class="flex max-w-full"
            style=move || presence.style()
            node_ref=nodes
        >
            <Chip color=color class=CHIP>
                {glyph}
                <span class="truncate">{email}</span>
                <Show when=has_hint>
                    <span class="sr-only">{hint}</span>
                </Show>
                <button type="button" aria-label=remove_label on:click=remove class=REMOVE>
                    <XIcon class="size-3" />
                </button>
            </Chip>
        </li>
    }
}

/// The chips of the field. It comes with the first address, so a chip that
/// joins an empty field does not animate in.
#[component]
fn AddressList(entries: Memo<Vec<AddressEntry>>, on_remove: Callback<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let list = use_presence_list(
        entries,
        |entry: &AddressEntry| entry.email.clone(),
        PresenceMode::PopLayout,
    );
    let drawn = RwSignal::new_local(list.rows());
    // Effects run after mount, and never on the server. When a chip comes
    // in or starts leaving, the chips are measured before the page changes,
    // then slide to their new places, as elements with `layout`.
    Effect::new(move |_| {
        let next = list.rows();
        let is_same = drawn.with_untracked(|rows| same_keys(rows, &next));
        if !is_same {
            let reduce = should_reduce_motion.get_untracked();
            slide.slide_on_change(LAYOUT_TRANSITION, reduce);
        }
        drawn.set(next);
    });
    view! {
        <ul aria-label="Addresses to invite" class="contents">
            <For each=move || drawn.get() key=|row| row.key.clone() let:row>
                <AddressChip
                    first=row.item
                    entries=entries
                    presence=row.presence
                    motion=motion
                    slide=slide
                    on_remove=on_remove
                />
            </For>
        </ul>
    }
}

/// What the typed addresses do once sent, under the field.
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
                    "Press Enter or a comma after each address"
                </p>
                <Show when=has_summary>
                    <ul class="flex flex-col gap-0.5 pl-5">{lines}</ul>
                </Show>
            </div>
        </AnimatedSize>
    }
}

/// Several addresses at once, each a chip tinted by what sending does to
/// it, and the role of the batch inside the field. Sending morphs the
/// button to Sent, then the popover closes and the invitations join the
/// list.
#[component]
pub fn InvitePopover(
    team_name: &'static str,
    #[prop(into)] taken_emails: Signal<Vec<String>>,
    on_invite: Callback<(String, Role)>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let addresses = RwSignal::new(Vec::<String>::new());
    let draft = RwSignal::new(String::new());
    let role = RwSignal::new(Role::Member);
    let send_state = RwSignal::new(SendState::Idle);
    let timer = StoredValue::new(None::<Timer>);
    let input_ref = NodeRef::<html::Input>::new();
    let input_id = StoredValue::new(use_id());
    let summary_id = StoredValue::new(use_id());
    let field_class = StoredValue::new(cn(&[CONTROL_RECIPE, FIELD, FIELD_FOCUS]));
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let entries_in = move |list: &[String]| taken_emails.with(|taken| entries_of(list, taken));
    let entries = Memo::new(move |_| addresses.with(|list| entries_in(list)));
    let with_draft = Memo::new(move |_| {
        let typed = draft.with(|text| split_addresses(text));
        addresses.with(|current| merge_addresses(current, &typed))
    });
    let new_emails = Memo::new(move |_| {
        let with_draft_entries = with_draft.with(|list| entries_in(list));
        new_emails_of(&with_draft_entries)
    });
    let send_count = Signal::derive(move || new_emails.with(Vec::len));
    let is_send_disabled = Signal::derive(move || send_count.get() == 0);
    let summary = Memo::new(move |_| entries.with(|list| summary_of(list)));
    let has_entries = move || entries.with(|list| !list.is_empty());
    let has_invalid = Signal::derive(move || summary.with(|lines| has_invalid_of(lines)));
    let invalid_mark = move || has_invalid.get().then_some("true");
    on_cleanup(move || stop(timer));
    let focus_input = move || {
        let Some(input) = input_ref.get_untracked() else {
            return;
        };
        let _ = input.focus();
    };
    // The address field takes the focus as the popover opens, as
    // `autoFocus` does, whatever opened it.
    let focus_field = Callback::new(move |_: Option<InteractionType>| {
        let Some(input) = input_ref.get_untracked() else {
            return InitialFocusTarget::FirstTabbable;
        };
        InitialFocusTarget::Element(input.into())
    });
    let change_open = Callback::new(move |(next_open, _): (bool, OpenChangeReason)| {
        if next_open {
            stop(timer);
            addresses.set(Vec::new());
            draft.set(String::new());
            send_state.set(SendState::Idle);
        }
        is_open.set(next_open);
    });
    let add_from_text = move |text: &str| {
        let added = split_addresses(text);
        addresses.update(|current| *current = merge_addresses(current, &added));
    };
    let commit_draft = move || {
        let typed = draft.get_untracked();
        let typed = typed.trim();
        if typed.is_empty() {
            return false;
        }
        add_from_text(typed);
        draft.set(String::new());
        true
    };
    let remove_address = Callback::new(move |email: String| {
        addresses.update(|current| current.retain(|item| *item != email));
        focus_input();
    });
    let change_draft = move |event: ev::Event| draft.set(event_target_value(&event));
    let handle_key_down = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_enter = key == "Enter";
        let is_draft_empty = draft.with_untracked(|text| text.trim().is_empty());
        let sends_from_empty_line = is_enter && is_draft_empty;
        if sends_from_empty_line {
            return;
        }
        let is_commit_key = COMMIT_KEYS.contains(&key.as_str());
        if is_commit_key {
            let has_committed = commit_draft();
            let is_tab = key == "Tab";
            let keeps_tab_moving = is_tab && !has_committed;
            if !keeps_tab_moving {
                event.prevent_default();
            }
            return;
        }
        let is_backspace = key == "Backspace";
        let has_no_draft = draft.with_untracked(String::is_empty);
        let takes_last_chip = is_backspace && has_no_draft;
        if !takes_last_chip {
            return;
        }
        let last_email = entries.with_untracked(|list| last_email_of(list));
        let Some(last_email) = last_email else {
            return;
        };
        remove_address.run(last_email);
    };
    let handle_paste = move |event: ev::ClipboardEvent| {
        let data = event.clipboard_data();
        let pasted = data.and_then(|data| data.get_data("text").ok());
        let pasted = pasted.unwrap_or_default();
        event.prevent_default();
        let typed = draft.get_untracked();
        let text = format!("{typed} {pasted}");
        add_from_text(&text);
        draft.set(String::new());
    };
    let commit_on_blur = move |_: ev::FocusEvent| {
        commit_draft();
    };
    let deliver = move |queued: Vec<String>| {
        let picked = role.get_untracked();
        for email in &queued {
            on_invite.run((email.clone(), picked));
        }
        addresses.update(|current| current.retain(|email| !queued.contains(email)));
    };
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let is_idle = send_state.get_untracked() == SendState::Idle;
        if !is_idle {
            return;
        }
        let merged = with_draft.get_untracked();
        let queued = new_emails.get_untracked();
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
                restart(timer, move || is_open.set(false), SENT_MS);
            },
            SENDING_MS,
        );
    };
    let field = move || {
        view! {
            <div
                role="presentation"
                on:click=move |_| focus_input()
                data-invalid=invalid_mark
                class=field_class.get_value()
            >
                <div class=CHIPS>
                    <Show when=has_entries>
                        <AddressList entries=entries on_remove=remove_address />
                    </Show>
                    <label for=input_id.get_value() class="sr-only">
                        "E-mail addresses"
                    </label>
                    <input
                        node_ref=input_ref
                        id=input_id.get_value()
                        type="text"
                        inputmode="email"
                        autocomplete="off"
                        spellcheck="false"
                        value=""
                        prop:value=move || draft.get()
                        aria-describedby=summary_id.get_value()
                        aria-invalid=invalid_mark
                        placeholder="name@company.com, another@company.com"
                        on:input=change_draft
                        on:keydown=handle_key_down
                        on:paste=handle_paste
                        on:blur=commit_on_blur
                        class=INPUT
                    />
                </div>
                <div class="flex h-7 shrink-0 items-center">
                    <RoleSelect role=role />
                </div>
            </div>
        }
        .into_any()
    };
    view! {
        <Popover open=is_open on_open_change=change_open>
            <PopoverTrigger class=trigger_class>
                <UserRoundPlusIcon />
                "Invite"
            </PopoverTrigger>
            <PopoverContent
                align=Align::End
                class="w-[min(24rem,calc(100vw-2rem))]"
                initial_focus=focus_field
            >
                <form on:submit=send autocomplete="off" class="flex flex-col gap-3">
                    <div class="flex flex-col gap-1">
                        <PopoverTitle>{format!("Invite to {team_name}")}</PopoverTitle>
                        <PopoverDescription>
                            "They get an e-mail with a link to join the team"
                        </PopoverDescription>
                    </div>
                    <div class="flex flex-col gap-1.5">
                        {field}
                        <SummaryNote id=summary_id.get_value() summary=summary />
                    </div>
                    <div class="flex justify-end">
                        <SendButton
                            state=send_state
                            count=send_count
                            is_disabled=is_send_disabled
                        />
                    </div>
                </form>
            </PopoverContent>
        </Popover>
    }
}
