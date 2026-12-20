//! Several addresses at once, each a chip tinted by what sending does to
//! it, and the role of the batch inside the field. Sending morphs the
//! button to Sent, then the popover closes and the invitations join the
//! list.

use std::rc::Rc;

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::Timer;
use ndekoui_dioxus::icons::{
    AlertCircleIcon, CheckIcon, ClockIcon, EyeIcon, Icon, IconProps, InfoIcon, LoaderCircleIcon,
    SendIcon, UserIcon, UserPenIcon, UserRoundPlusIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, LayoutSlide, PresenceItem, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, use_layout_slide, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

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

/// Takes over the pastes into the address field whose id comes first: it
/// reads the pasted text and keeps the browser from inserting it, as the
/// React field does, and sends the text. Any later message stops it.
const TAKE_PASTES: &str = r#"
const fieldId = await dioxus.recv();
function paste(event) {
  const isField = event.target?.id === fieldId;
  if (!isField) {
    return;
  }
  const pasted = event.clipboardData.getData('text');
  event.preventDefault();
  dioxus.send(pasted);
}
document.addEventListener('paste', paste);
await dioxus.recv();
document.removeEventListener('paste', paste);
"#;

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

fn send_key_of(state: &SendState) -> &'static str {
    match state {
        SendState::Idle => "idle",
        SendState::Sending => "sending",
        SendState::Sent => "sent",
    }
}

fn send_glyph_of(state: SendState) -> Element {
    match state {
        SendState::Sending => rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        },
        SendState::Sent => rsx! {
            CheckIcon {}
        },
        SendState::Idle => rsx! {
            SendIcon {}
        },
    }
}

fn chip_glyph_of(icon: Icon) -> Element {
    let props = IconProps {
        stroke_width: Some(CHIP_GLYPH_STROKE),
        ..IconProps::default()
    };
    icon(props)
}

fn role_glyph_of(icon: Icon) -> Element {
    let props = IconProps {
        class: Some("size-3.5 text-current".to_string()),
        ..IconProps::default()
    };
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

fn tile_style_of(option: &RoleOption) -> String {
    format!("--chip:{}", option.color)
}

/// The chips drawn, the leaving ones included, in their order: the slide
/// follows it, so the others slide once a chip comes in or starts leaving.
fn layout_of(rows: &[PresenceItem<String, AddressEntry>]) -> String {
    let keys: Vec<&str> = rows.iter().map(|row| row.key.as_str()).collect();
    keys.join(",")
}

/// The send button becomes its next state: its icon swaps, its label
/// crossfades and its width follows.
#[component]
fn SendButton(state: SendState, count: usize, is_disabled: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_swap_of(should_reduce_motion());
    let label_variants = label_swap_of(should_reduce_motion());
    let label = send_label_of(state, count);
    let is_sending = state == SendState::Sending;
    let glyphs = use_swap(&state, send_key_of);
    let glyph_rows = glyphs.rows();
    let labels = use_swap(&label, String::clone);
    let label_rows = labels.rows();
    rsx! {
        Button {
            r#type: "submit",
            disabled: is_disabled,
            aria_busy: "{is_sending}",
            span { class: "relative flex",
                for row in glyph_rows {
                    SwapSlot {
                        key: "{row.key}",
                        class: "flex",
                        presence: row.presence,
                        motion: icon_variants,
                        {send_glyph_of(row.item)}
                    }
                }
            }
            AnimatedSize { axis: SizeAxis::Width, r#as: AnimatedSizeAs::Span,
                span { class: "relative flex",
                    for row in label_rows {
                        SwapSlot {
                            key: "{row.key}",
                            class: "whitespace-nowrap",
                            presence: row.presence,
                            motion: label_variants,
                            "{row.item}"
                        }
                    }
                }
            }
        }
    }
}

/// The role the people invited get, inside the field.
#[component]
fn RoleSelect(role: Role, on_change: EventHandler<Role>) -> Element {
    let items = role_item_labels();
    let value = role_value_of(role);
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let Some(picked) = role_of(&next) else {
            return;
        };
        on_change.call(picked);
    };
    rsx! {
        Select {
            items,
            value: Some(value.to_string()),
            on_value_change: change_value,
            SelectTrigger {
                size: ControlSize::Sm,
                aria_label: "Role of the people invited",
                class: ROLE_TRIGGER,
                SelectValue {}
            }
            SelectContent { align: Align::End, class: "w-72",
                for option in ROLE_OPTIONS.iter() {
                    SelectItem {
                        key: "{role_value_of(option.value)}",
                        value: role_value_of(option.value),
                        class: "h-auto py-1.5",
                        span {
                            style: tile_style_of(option),
                            class: "chip-3d flex size-7 shrink-0 items-center justify-center rounded-md",
                            {role_glyph_of(option.icon)}
                        }
                        span { class: "flex min-w-0 flex-col",
                            span { class: "text-foreground text-[13px] font-medium",
                                "{role_label_of(option.value)}"
                            }
                            span { class: "text-muted-foreground truncate text-xs leading-snug",
                                "{option.line}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One address, scaling in and out while the others slide to their new
/// places.
#[component]
fn AddressChip(
    entry: AddressEntry,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide: LayoutSlide,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let look = chip_look_of(entry.state);
    let has_hint = !look.hint.is_empty();
    let glyph = look.icon.map(chip_glyph_of);
    let remove_label = format!("Remove {}", entry.email);
    let removed = entry.email.clone();
    rsx! {
        li {
            title: look.hint,
            class: "flex max-w-full",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-slide-item": slide.mark(),
            onmounted: move |event: MountedEvent| {
                presence.on_mounted(event.clone());
                slide.on_mounted(event);
            },
            Chip { color: look.color, class: CHIP,
                {glyph}
                span { class: "truncate", "{entry.email}" }
                if has_hint {
                    span { class: "sr-only", "{look.hint}" }
                }
                button {
                    r#type: "button",
                    aria_label: remove_label,
                    onclick: move |_| on_remove.call(removed.clone()),
                    class: REMOVE,
                    XIcon { class: "size-3" }
                }
            }
        }
    }
}

/// The chips of the field. It comes with the first address, so a chip that
/// joins an empty field does not animate in.
#[component]
fn AddressList(entries: Vec<AddressEntry>, on_remove: EventHandler<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let motion = chip_variants_of(reduce);
    let slide = use_layout_slide();
    let list = use_presence_list(
        &entries,
        |entry: &AddressEntry| entry.email.clone(),
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    let layout = layout_of(&rows);
    // Before the page draws a chip that came in or pops one that leaves, so
    // the slide reads where the others stood, as elements with `layout`.
    slide.follow(&layout, &LAYOUT_TRANSITION, reduce);
    rsx! {
        ul { aria_label: "Addresses to invite", class: "contents",
            for row in rows {
                AddressChip {
                    key: "{row.key}",
                    entry: row.item,
                    presence: row.presence,
                    motion,
                    slide,
                    on_remove,
                }
            }
        }
    }
}

/// What the typed addresses do once sent, under the field.
#[component]
fn SummaryNote(id: String, summary: Vec<SummaryLine>) -> Element {
    let has_summary = !summary.is_empty();
    rsx! {
        AnimatedSize {
            div { id, class: "flex flex-col gap-0.5 text-xs",
                p { class: "text-muted-foreground flex items-center gap-1.5",
                    InfoIcon { class: "size-3.5 shrink-0" }
                    "Press Enter or a comma after each address"
                }
                if has_summary {
                    ul { class: "flex flex-col gap-0.5 pl-5",
                        for line in summary {
                            li {
                                key: "{line.text}",
                                class: summary_class_of(line.is_error),
                                "{line.text}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Hands each paste the page script reads to `on_paste`, for as long as the
/// script runs.
async fn take_pastes(mut script: Eval, on_paste: Callback<String>) {
    loop {
        let received = script.recv::<String>().await;
        match received {
            Ok(pasted) => on_paste.call(pasted),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// Several addresses at once, each a chip tinted by what sending does to
/// it, and the role of the batch inside the field. Sending morphs the
/// button to Sent, then the popover closes and the invitations join the
/// list.
#[component]
pub fn InvitePopover(
    team_name: &'static str,
    taken_emails: Vec<String>,
    on_invite: EventHandler<(String, Role)>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let mut addresses = use_signal(Vec::<String>::new);
    let mut draft = use_signal(String::new);
    let mut role = use_signal(|| Role::Member);
    let mut send_state = use_signal(|| SendState::Idle);
    let timer = use_hook(|| CopyValue::new(None::<Timer>));
    let mut input_ref = use_signal(|| None::<Rc<MountedData>>);
    let mut paste_script = use_hook(|| CopyValue::new(None::<Eval>));
    let input_id = use_id();
    let summary_id = use_id();
    let field_class = cn(&[CONTROL_RECIPE, FIELD, FIELD_FOCUS]);
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let entries = entries_of(&addresses(), &taken_emails);
    let typed = split_addresses(&draft());
    let with_draft = merge_addresses(&addresses(), &typed);
    let with_draft_entries = entries_of(&with_draft, &taken_emails);
    let new_emails = new_emails_of(&with_draft_entries);
    let send_count = new_emails.len();
    let is_send_disabled = send_count == 0;
    let summary = summary_of(&entries);
    let has_entries = !entries.is_empty();
    let has_invalid = has_invalid_of(&summary);
    let invalid_mark = has_invalid.then_some("true");
    let last_email = last_email_of(&entries);
    let current_draft = draft();
    let is_draft_blank = current_draft.trim().is_empty();
    let has_no_draft = current_draft.is_empty();
    let focus_input = move || {
        let Some(element) = input_ref() else {
            return;
        };
        spawn(async move {
            let _ = element.set_focus(true).await;
        });
    };
    // The address field takes the focus as the popover opens, as
    // `autoFocus` does, whatever opened it.
    let focus_id = input_id.clone();
    let focus_field = use_callback(move |_: Option<InteractionType>| {
        let target_id = focus_id.clone();
        InitialFocusTarget::Element(target_id)
    });
    let change_open = move |(next_open, _): (bool, OpenChangeReason)| {
        if next_open {
            stop(timer);
            addresses.set(Vec::new());
            draft.set(String::new());
            send_state.set(SendState::Idle);
        }
        is_open.set(next_open);
    };
    let mut add_from_text = move |text: &str| {
        let added = split_addresses(text);
        let merged = merge_addresses(&addresses.peek(), &added);
        addresses.set(merged);
    };
    let mut commit_draft = move || {
        let typed = draft.peek().clone();
        let typed = typed.trim();
        if typed.is_empty() {
            return false;
        }
        add_from_text(typed);
        draft.set(String::new());
        true
    };
    let mut remove_address = move |email: String| {
        addresses.with_mut(|current| current.retain(|item| *item != email));
        focus_input();
    };
    // A paste joins the draft and the pasted text with a space, then turns
    // them into chips, as the React field reads `clipboardData`.
    let take_paste = use_callback(move |pasted: String| {
        let typed = draft.peek().clone();
        let text = format!("{typed} {pasted}");
        add_from_text(&text);
        draft.set(String::new());
    });
    let paste_field_id = input_id.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let script = document::eval(TAKE_PASTES);
        let field_id = paste_field_id.clone();
        let _ = script.send(field_id);
        paste_script.set(Some(script));
        spawn(take_pastes(script, take_paste));
    });
    use_drop(move || {
        let script = paste_script.try_peek().map(|script| *script);
        if let Ok(Some(script)) = script {
            let _ = script.send(());
        }
    });
    let change_draft = move |event: FormEvent| {
        let value = event.value();
        draft.set(value);
    };
    let handle_key_down = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_enter = key == "Enter";
        let sends_from_empty_line = is_enter && is_draft_blank;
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
        let takes_last_chip = is_backspace && has_no_draft;
        if !takes_last_chip {
            return;
        }
        let Some(last_email) = last_email.clone() else {
            return;
        };
        remove_address(last_email);
    };
    let commit_on_blur = move |_| {
        commit_draft();
    };
    let mut deliver = move |queued: Vec<String>| {
        let picked = *role.peek();
        for email in &queued {
            on_invite.call((email.clone(), picked));
        }
        addresses.with_mut(|current| current.retain(|email| !queued.contains(email)));
    };
    let send = move |event: FormEvent| {
        event.prevent_default();
        let is_idle = *send_state.peek() == SendState::Idle;
        if !is_idle {
            return;
        }
        let queued = new_emails.clone();
        addresses.set(with_draft.clone());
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
    rsx! {
        Popover { open: is_open(), on_open_change: change_open,
            PopoverTrigger { class: trigger_class,
                UserRoundPlusIcon {}
                "Invite"
            }
            PopoverContent {
                align: Align::End,
                class: "w-[min(24rem,calc(100vw-2rem))]",
                initial_focus: focus_field,
                form {
                    onsubmit: send,
                    autocomplete: "off",
                    class: "flex flex-col gap-3",
                    div { class: "flex flex-col gap-1",
                        PopoverTitle { "Invite to {team_name}" }
                        PopoverDescription { "They get an e-mail with a link to join the team" }
                    }
                    div { class: "flex flex-col gap-1.5",
                        div {
                            role: "presentation",
                            onclick: move |_| focus_input(),
                            "data-invalid": invalid_mark,
                            class: field_class,
                            div { class: CHIPS,
                                if has_entries {
                                    AddressList {
                                        entries,
                                        on_remove: move |email: String| remove_address(email),
                                    }
                                }
                                label { r#for: input_id.clone(), class: "sr-only", "E-mail addresses" }
                                input {
                                    onmounted: move |event| input_ref.set(Some(event.data())),
                                    id: input_id.clone(),
                                    r#type: "text",
                                    inputmode: "email",
                                    autocomplete: "off",
                                    spellcheck: "false",
                                    value: "{current_draft}",
                                    aria_describedby: summary_id.clone(),
                                    aria_invalid: invalid_mark,
                                    placeholder: "name@company.com, another@company.com",
                                    oninput: change_draft,
                                    onkeydown: handle_key_down,
                                    onblur: commit_on_blur,
                                    class: INPUT,
                                }
                            }
                            div { class: "flex h-7 shrink-0 items-center",
                                RoleSelect {
                                    role: role(),
                                    on_change: move |picked: Role| role.set(picked),
                                }
                            }
                        }
                        SummaryNote { id: summary_id.clone(), summary }
                    }
                    div { class: "flex justify-end",
                        SendButton {
                            state: send_state(),
                            count: send_count,
                            is_disabled: is_send_disabled,
                        }
                    }
                }
            }
        }
    }
}
