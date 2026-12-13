use std::cmp::Ordering;
use std::collections::HashSet;
use std::sync::OnceLock;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CheckIcon, EraserIcon, FileTextIcon, HistoryIcon, MessageCircleIcon, PencilIcon, PinIcon,
    PinOffIcon, RotateCcwIcon, SearchIcon, TrashIcon, XIcon,
};
use ndekoui_dioxus::json::JsonValue;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    CallStatus, RunEvent, RunSnapshot, ToolCall, ToolCallPatch,
};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::{row_presence_of, spring_of};
use crate::components::lib::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::focus_later::focus_later;
use super::parts::relative_time::RelativeTime;

/// What an agent remembers, as a list a person can search, pin, edit and
/// forget, with an Undo while a forget is still pending. A memory lights
/// for a moment when a turn uses it.
#[component]
pub fn Agent08() -> Element {
    let mut variant = use_signal(|| MemoryVariant::Full);
    let mut message = use_signal(String::new);
    let mut round = use_signal(|| 0_u32);
    let session = use_session(session_config());
    let kept = use_kept_height();
    let state = session.state();
    let shown = with_recalls(&state.memories, &state.run.calls);
    let pressed_pin_id = pressed_pin_of(session.pressed());
    let spoken = spoken_unless(session.is_autoplaying(), &state.note).to_string();
    let chosen = variant();
    let rounds = [round()];
    let edit = move |(memory_id, text): (&'static str, String)| {
        session.act(MemoryAction::Edit { memory_id, text });
        message.set("Memory saved".to_string());
    };
    let change_pin = move |(memory_id, is_pinned): (&'static str, bool)| {
        session.act(MemoryAction::Pin {
            memory_id,
            is_pinned,
        });
        message.set(pin_message_of(is_pinned).to_string());
    };
    let forget = move |memory_ids: Vec<&'static str>| {
        let word = count_of(memory_ids.len(), "memory", Some("memories"));
        session.act(MemoryAction::Forget(memory_ids));
        message.set(format!("Forgot {word} for good"));
    };
    let start_over = move |_: MouseEvent| {
        message.set("Every memory is back".to_string());
        round.with_mut(|current| *current += 1);
        session.restart();
    };
    let change_variant = move |value: String| variant.set(variant_of(&value));
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[50.5rem] w-full max-w-[32rem] flex-col gap-3",
            Segments {
                value: chosen.value(),
                segments: variants(),
                on_value_change: change_variant,
                label: "Variant",
                class: "w-40 self-end",
            }
            ClockGate { is_active: session.is_in_view(),
                // A new round draws the list again from its first state.
                for shown_round in rounds {
                    AgentMemory {
                        key: "{shown_round}",
                        memories: shown.clone(),
                        variant: chosen,
                        on_edit: edit,
                        on_pin_change: change_pin,
                        on_forget: forget,
                        pressed_pin_id,
                    }
                }
            }
            div { class: "flex h-7 items-center justify-end",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: start_over,
                    class: "text-muted-foreground",
                    RotateCcwIcon {}
                    "Start over"
                }
            }
            LiveRegion { message: message() }
            LiveRegion { message: spoken }
        }
    }
}

const UNDO_MS: u64 = 5000;

const HOUR_MS: f64 = 60.0 * 60.0 * 1000.0;

const DAY_MS: f64 = 24.0 * HOUR_MS;

const RECENT_MS: f64 = 7.0 * DAY_MS;

const COMPACT_LIMIT: usize = 5;

const LOOP_AFTER_MS: f64 = 3400.0;

const SAVED_ID: &str = "credit-on-invoice";

const SAVED_TEXT: &str = "Brightmoor settles a credit on the next invoice, never as a refund.";

/// A memory lights for a moment when a turn uses it, then the tint leaves:
/// one transition on its colour, started by the row being drawn again for
/// that turn. Nothing lights when the list is first shown.
const USED_FLASH: &str = "bg-primary/0 pointer-events-none absolute inset-x-0 inset-y-0.5 -z-10 rounded-lg transition-colors duration-[1600ms] ease-linear starting:bg-primary/[0.09]";

const SOURCE_TRIGGER: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 -ms-1 flex min-w-0 cursor-pointer items-center gap-1.5 rounded-md px-1 py-0.5 text-xs outline-none focus-visible:ring-[3px] [&_svg]:size-3.5 [&_svg]:shrink-0";

const UNDO_BAR: &str = "bg-foreground/25 absolute inset-x-2 bottom-1 h-px origin-left scale-x-0 transition-transform duration-[5000ms] ease-linear starting:scale-x-100";

const SECTION_CLASS: &str = "bg-card hairline-ring ring-border @container flex flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemoryScope {
    Project,
    Everywhere,
}

const SCOPES: [MemoryScope; 2] = [MemoryScope::Project, MemoryScope::Everywhere];

const fn scope_value_of(scope: MemoryScope) -> &'static str {
    match scope {
        MemoryScope::Project => "project",
        MemoryScope::Everywhere => "everywhere",
    }
}

const fn scope_label_of(scope: MemoryScope) -> &'static str {
    match scope {
        MemoryScope::Project => "This project",
        MemoryScope::Everywhere => "Everywhere",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceKind {
    Conversation,
    File,
}

fn source_glyph_of(kind: SourceKind) -> Element {
    match kind {
        SourceKind::Conversation => rsx! {
            MessageCircleIcon {}
        },
        SourceKind::File => rsx! {
            FileTextIcon {}
        },
    }
}

/// Where a memory was learned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MemorySource {
    id: &'static str,
    kind: SourceKind,
    title: &'static str,
}

/// One thing the agent remembers.
#[derive(Clone, Debug, PartialEq)]
struct AgentMemoryItem {
    id: &'static str,
    text: String,
    scope: MemoryScope,
    source: MemorySource,
    is_pinned: bool,
    last_used_at: f64,
    /// The recall of the turn that used it last, for "Why was this used?".
    used_by: Option<ToolCall>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemoryVariant {
    Full,
    Compact,
}

impl MemoryVariant {
    const fn value(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Compact => "compact",
        }
    }
}

fn variant_of(value: &str) -> MemoryVariant {
    if value == MemoryVariant::Compact.value() {
        return MemoryVariant::Compact;
    }
    MemoryVariant::Full
}

fn variants() -> Vec<Segment> {
    vec![
        Segment::new("full", "Full"),
        Segment::new("compact", "Compact"),
    ]
}

/// A forget that waits for its Undo window to close.
#[derive(Clone, Debug, PartialEq)]
struct PendingForget {
    key: String,
    memory_ids: Vec<&'static str>,
    anchor_id: &'static str,
    label: String,
}

/// A line of the list: a group heading, a memory, or the Undo a forgotten
/// memory leaves in its place.
#[derive(Clone, Debug, PartialEq)]
enum ListEntry {
    Heading {
        key: &'static str,
        label: &'static str,
    },
    Memory(Box<AgentMemoryItem>),
    Undo(PendingForget),
}

impl ListEntry {
    fn key(&self) -> String {
        match self {
            Self::Heading { key, .. } => key.to_string(),
            Self::Memory(memory) => memory.id.to_string(),
            Self::Undo(pending) => pending.key.clone(),
        }
    }
}

/// A piece of a text, marked when it matches the search.
struct TextPiece {
    text: String,
    is_match: bool,
}

fn unmarked(text: &str) -> Vec<TextPiece> {
    let piece = TextPiece {
        text: text.to_string(),
        is_match: false,
    };
    vec![piece]
}

fn pieces_of(text: &str, query: &str) -> Vec<TextPiece> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return unmarked(text);
    }
    let haystack = text.to_lowercase();
    // A lower case that changes the length would cut the text at the wrong
    // places: such a text is shown unmarked.
    if haystack.len() != text.len() {
        return unmarked(text);
    }
    let mut pieces = Vec::new();
    let mut cursor = 0;
    while let Some(offset) = haystack[cursor..].find(&needle) {
        let found = cursor + offset;
        let match_end = found + needle.len();
        let before = &text[cursor..found];
        if !before.is_empty() {
            pieces.push(TextPiece {
                text: before.to_string(),
                is_match: false,
            });
        }
        pieces.push(TextPiece {
            text: text[found..match_end].to_string(),
            is_match: true,
        });
        cursor = match_end;
    }
    let rest = &text[cursor..];
    if !rest.is_empty() {
        pieces.push(TextPiece {
            text: rest.to_string(),
            is_match: false,
        });
    }
    pieces
}

fn piece_view(piece: TextPiece) -> Element {
    if piece.is_match {
        return rsx! {
            mark { class: "bg-warning/25 text-foreground rounded-[3px] px-px", "{piece.text}" }
        };
    }
    rsx! {
        span { "{piece.text}" }
    }
}

fn marked_view(text: &str, query: &str) -> Element {
    let pieces = pieces_of(text, query);
    rsx! {
        for piece in pieces {
            {piece_view(piece)}
        }
    }
}

fn matches_query(memory: &AgentMemoryItem, query: &str) -> bool {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let text = memory.text.to_lowercase();
    let source = memory.source.title.to_lowercase();
    let is_in_text = text.contains(&needle);
    let is_in_source = source.contains(&needle);
    is_in_text || is_in_source
}

fn by_pin_then_use(first: &AgentMemoryItem, second: &AgentMemoryItem) -> Ordering {
    let pin_order = second.is_pinned.cmp(&first.is_pinned);
    if pin_order != Ordering::Equal {
        return pin_order;
    }
    second.last_used_at.total_cmp(&first.last_used_at)
}

fn newest_use_of(memories: &[AgentMemoryItem]) -> f64 {
    let mut newest = 0.0_f64;
    for memory in memories {
        newest = newest.max(memory.last_used_at);
    }
    newest
}

fn is_kept_in_compact(memory: &AgentMemoryItem, newest: f64) -> bool {
    let age = newest - memory.last_used_at;
    let is_recent = age < RECENT_MS;
    memory.is_pinned || is_recent
}

fn compact_of(sorted: &[AgentMemoryItem]) -> Vec<AgentMemoryItem> {
    let newest = newest_use_of(sorted);
    let kept = sorted
        .iter()
        .filter(|memory| is_kept_in_compact(memory, newest));
    let first_few = kept.take(COMPACT_LIMIT);
    first_few.cloned().collect()
}

fn is_shown_in(memory: &AgentMemoryItem, scopes: &[MemoryScope], query: &str) -> bool {
    let is_in_scope = scopes.contains(&memory.scope);
    is_in_scope && matches_query(memory, query)
}

/// The compact list shows the pinned and recent memories whatever the
/// search; the full list shows the memories of the chosen scopes that match.
fn shown_of(
    memories: &[AgentMemoryItem],
    scopes: &[MemoryScope],
    query: &str,
    is_compact: bool,
) -> Vec<AgentMemoryItem> {
    let mut sorted = memories.to_vec();
    sorted.sort_by(by_pin_then_use);
    if is_compact {
        return compact_of(&sorted);
    }
    let matching = sorted
        .into_iter()
        .filter(|memory| is_shown_in(memory, scopes, query));
    matching.collect()
}

fn hidden_ids_of(pending: &[PendingForget]) -> HashSet<&'static str> {
    let mut ids = HashSet::new();
    for forget in pending {
        ids.extend(forget.memory_ids.iter().copied());
    }
    ids
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MemoryGroup {
    Pinned,
    Other,
}

fn group_of(memory: &AgentMemoryItem) -> MemoryGroup {
    if memory.is_pinned {
        return MemoryGroup::Pinned;
    }
    MemoryGroup::Other
}

fn heading_of(group: MemoryGroup, other_label: &'static str) -> ListEntry {
    if group == MemoryGroup::Pinned {
        return ListEntry::Heading {
            key: "heading-pinned",
            label: "Pinned",
        };
    }
    ListEntry::Heading {
        key: "heading-other",
        label: other_label,
    }
}

/// Pinned first under its heading, then the rest; a forgotten row leaves
/// its Undo line in its place.
fn entries_of(
    ordered: &[AgentMemoryItem],
    pending: &[PendingForget],
    other_label: &'static str,
) -> Vec<ListEntry> {
    let hidden_ids = hidden_ids_of(pending);
    let mut entries = Vec::new();
    let mut last_group = None;
    for memory in ordered {
        let group = group_of(memory);
        let is_new_group = last_group != Some(group);
        if is_new_group {
            entries.push(heading_of(group, other_label));
            last_group = Some(group);
        }
        let undo_lines = pending
            .iter()
            .filter(|forget| forget.anchor_id == memory.id);
        for forget in undo_lines {
            entries.push(ListEntry::Undo(forget.clone()));
        }
        let is_hidden = hidden_ids.contains(memory.id);
        if !is_hidden {
            let shown = Box::new(memory.clone());
            entries.push(ListEntry::Memory(shown));
        }
    }
    entries
}

/// The order of the rows: a row slides to a new place only when it changes.
fn order_key_of(entries: &[ListEntry]) -> String {
    let keys: Vec<String> = entries.iter().map(ListEntry::key).collect();
    keys.join(" ")
}

const fn other_label_of(is_compact: bool) -> &'static str {
    if is_compact {
        return "Recent";
    }
    "Everything else"
}

const fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin this memory";
    }
    "Pin this memory"
}

fn pin_glyph_of(is_pinned: bool) -> Element {
    if is_pinned {
        return rsx! {
            PinOffIcon {}
        };
    }
    rsx! {
        PinIcon {}
    }
}

fn input_text_of(call: &ToolCall, name: &str) -> Option<JsonValue> {
    let input = call.input.as_ref()?;
    let found = input.iter().find(|(key, _)| key == name);
    let (_, value) = found?;
    Some(value.clone())
}

fn query_of(call: &ToolCall) -> String {
    let Some(JsonValue::String(query)) = input_text_of(call, "query") else {
        return String::new();
    };
    query
}

fn string_of(value: &JsonValue) -> Option<String> {
    let JsonValue::String(text) = value else {
        return None;
    };
    Some(text.clone())
}

fn memory_ids_of(call: &ToolCall) -> Vec<String> {
    let Some(JsonValue::Array(values)) = input_text_of(call, "memoryIds") else {
        return Vec::new();
    };
    values.iter().filter_map(string_of).collect()
}

fn used_key_of(memory: &AgentMemoryItem) -> String {
    let Some(call) = memory.used_by.as_ref() else {
        return "never".to_string();
    };
    call.id.clone()
}

fn used_keys_of(memories: &[AgentMemoryItem]) -> HashSet<String> {
    memories.iter().map(used_key_of).collect()
}

fn quote_of(text: &str) -> String {
    let is_long = text.chars().count() > 42;
    if is_long {
        let cut: String = text.chars().take(40).collect();
        let trimmed = cut.trim_end();
        return format!("\u{201c}{trimmed}\u{2026}\u{201d}");
    }
    format!("\u{201c}{text}\u{201d}")
}

fn is_chosen(scope: MemoryScope, values: &[String]) -> bool {
    let value = scope_value_of(scope);
    values.iter().any(|chosen| chosen == value)
}

fn scopes_of(values: &[String]) -> Vec<MemoryScope> {
    let chosen = SCOPES.into_iter().filter(|scope| is_chosen(*scope, values));
    chosen.collect()
}

fn scope_values_of(scopes: &[MemoryScope]) -> Vec<String> {
    scopes
        .iter()
        .map(|scope| scope_value_of(*scope).to_string())
        .collect()
}

fn count_in_scope(memories: &[AgentMemoryItem], scope: MemoryScope) -> f64 {
    let in_scope = memories
        .iter()
        .filter(|memory| memory.scope == scope)
        .count();
    in_scope as f64
}

fn scope_item_of(
    memories: &[AgentMemoryItem],
    scope: MemoryScope,
) -> (&'static str, &'static str, f64) {
    let value = scope_value_of(scope);
    let label = scope_label_of(scope);
    let count = count_in_scope(memories, scope);
    (value, label, count)
}

fn from_source(memories: &[AgentMemoryItem], source_id: &str) -> Vec<&'static str> {
    let fitting = memories
        .iter()
        .filter(|memory| memory.source.id == source_id);
    fitting.map(|memory| memory.id).collect()
}

fn empty_line_of(query: &str, has_scopes: bool) -> String {
    if !has_scopes {
        return "Turn a scope back on to see memories".to_string();
    }
    let trimmed = query.trim();
    if !trimmed.is_empty() {
        return format!("No memory mentions \u{201c}{trimmed}\u{201d}");
    }
    "Nothing remembered yet".to_string()
}

fn is_save_key(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    let has_command_key = modifiers.meta() || modifiers.ctrl();
    let is_enter = event.key() == Key::Enter;
    is_enter && has_command_key
}

/// Moves the focus to the field that just mounted, as React's `autoFocus`
/// does.
fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

fn memory_selector_of(memory_id: &str, action: &str) -> String {
    format!("[data-memory=\"{memory_id}\"] [data-action=\"{action}\"]")
}

/// What each row of the list reads and calls.
struct ListHandles<'a> {
    memories: &'a [AgentMemoryItem],
    query: &'a str,
    editing_id: Option<&'static str>,
    confirming_id: Option<&'static str>,
    pressed_pin_id: Option<&'static str>,
    quiet_use_keys: &'a HashSet<String>,
    on_start_edit: EventHandler<&'static str>,
    on_end_edit: EventHandler<(&'static str, Option<String>)>,
    on_pin: EventHandler<(&'static str, bool)>,
    on_forget_one: EventHandler<AgentMemoryItem>,
    on_ask_forget_source: EventHandler<&'static str>,
    on_cancel_forget_source: EventHandler<&'static str>,
    on_forget_source: EventHandler<AgentMemoryItem>,
    on_undo: EventHandler<String>,
}

fn memory_row_of(memory: AgentMemoryItem, handles: &ListHandles) -> Element {
    let source_count = from_source(handles.memories, memory.source.id).len();
    let used_key = used_key_of(&memory);
    let shows_use = !handles.quiet_use_keys.contains(&used_key);
    let is_editing = handles.editing_id == Some(memory.id);
    let is_confirming_source = handles.confirming_id == Some(memory.id);
    let is_pin_pressed = handles.pressed_pin_id == Some(memory.id);
    rsx! {
        MemoryRow {
            memory,
            query: handles.query.to_string(),
            source_count,
            is_editing,
            is_confirming_source,
            shows_use,
            is_pin_pressed,
            on_start_edit: handles.on_start_edit,
            on_end_edit: handles.on_end_edit,
            on_pin: handles.on_pin,
            on_forget: handles.on_forget_one,
            on_ask_forget_source: handles.on_ask_forget_source,
            on_cancel_forget_source: handles.on_cancel_forget_source,
            on_forget_source: handles.on_forget_source,
        }
    }
}

fn entry_view(entry: ListEntry, handles: &ListHandles) -> Element {
    match entry {
        ListEntry::Heading { label, .. } => rsx! {
            p {
                "aria-hidden": "true",
                class: "text-muted-foreground px-2 pt-2 pb-0.5 text-xs font-medium",
                "{label}"
            }
        },
        ListEntry::Undo(pending) => rsx! {
            UndoLine { pending, on_undo: handles.on_undo }
        },
        ListEntry::Memory(memory) => memory_row_of(*memory, handles),
    }
}

/// The memories of an agent: searched, filtered by scope, grouped with the
/// pinned ones first. Forgetting holds the memory back behind an Undo for
/// five seconds before `on_forget` runs.
#[component]
fn AgentMemory(
    memories: Vec<AgentMemoryItem>,
    variant: MemoryVariant,
    on_edit: EventHandler<(&'static str, String)>,
    on_pin_change: EventHandler<(&'static str, bool)>,
    /// Runs once the Undo window has closed.
    on_forget: EventHandler<Vec<&'static str>>,
    /// The memory whose pin a demonstration holds down.
    pressed_pin_id: Option<&'static str>,
) -> Element {
    let mut query = use_signal(String::new);
    let mut scopes = use_signal(|| SCOPES.to_vec());
    let mut editing_id = use_signal(|| None::<&'static str>);
    let mut confirming_id = use_signal(|| None::<&'static str>);
    let mut pending = use_signal(Vec::<PendingForget>::new);
    let quiet_use_keys = use_hook(|| used_keys_of(&memories));
    let mut undone_keys = use_hook(|| CopyValue::new(HashSet::<String>::new()));
    let search_id = use_id();
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let row_motion = row_presence_of(reduce);
    let spring = spring_of(reduce);
    let is_compact = variant == MemoryVariant::Compact;
    let chosen = scopes();
    let searched = query();
    let waiting = pending();
    let shown = shown_of(&memories, &chosen, &searched, is_compact);
    let other_label = other_label_of(is_compact);
    let entries = entries_of(&shown, &waiting, other_label);
    let order = order_key_of(&entries);
    let is_empty = shown.is_empty();
    let has_pending = !waiting.is_empty();
    let shows_empty = is_empty && !has_pending;
    let has_scopes = !chosen.is_empty();
    let has_query = !searched.is_empty();
    let empty_line = empty_line_of(&searched, has_scopes);
    let empty = use_presence(shows_empty, row_motion);
    let slide = use_layout_slide();
    // Measures the rows before the new order changes the page.
    slide.follow(&order, &spring, reduce);
    let list = use_presence_list(&entries, ListEntry::key, PresenceMode::Sync);
    let rows = list.rows();
    let mut commit = move |forget: PendingForget| {
        let was_undone = undone_keys.read().contains(&forget.key);
        if was_undone {
            return;
        }
        pending
            .write()
            .retain(|candidate| candidate.key != forget.key);
        on_forget.call(forget.memory_ids);
    };
    let mut hold_forget = move |forget: PendingForget| {
        let selector = format!("[data-undo=\"{}\"]", forget.key);
        pending.write().push(forget.clone());
        confirming_id.set(None);
        focus_later(selector);
        timeouts.schedule(move || commit(forget), UNDO_MS);
    };
    let forget_one = move |memory: AgentMemoryItem| {
        let key = format!("one-{}-{}", memory.id, now_ms());
        let label = format!("Forgot {}", quote_of(&memory.text));
        hold_forget(PendingForget {
            key,
            memory_ids: vec![memory.id],
            anchor_id: memory.id,
            label,
        });
    };
    let known = memories.clone();
    let forget_source = move |memory: AgentMemoryItem| {
        let memory_ids = from_source(&known, memory.source.id);
        let word = count_of(memory_ids.len(), "memory", Some("memories"));
        let key = format!("source-{}-{}", memory.source.id, now_ms());
        let label = format!("Forgot {word} from {}", memory.source.title);
        hold_forget(PendingForget {
            key,
            memory_ids,
            anchor_id: memory.id,
            label,
        });
    };
    let undo = move |key: String| {
        let forget = pending
            .read()
            .iter()
            .find(|candidate| candidate.key == key)
            .cloned();
        undone_keys.write().insert(key.clone());
        pending.write().retain(|candidate| candidate.key != key);
        let Some(forget) = forget else {
            return;
        };
        let selector = memory_selector_of(forget.anchor_id, "forget");
        focus_later(selector);
    };
    // The menu's item asks; the focus then goes to the confirm button
    // instead of back to the menu's trigger.
    let ask_forget_source = move |memory_id: &'static str| {
        confirming_id.set(Some(memory_id));
        let selector = format!("[data-memory=\"{memory_id}\"] > .overflow-hidden button");
        focus_later(selector);
    };
    let cancel_forget_source = move |memory_id: &'static str| {
        confirming_id.set(None);
        let selector = memory_selector_of(memory_id, "source");
        focus_later(selector);
    };
    let start_edit = move |memory_id: &'static str| {
        editing_id.set(Some(memory_id));
        confirming_id.set(None);
    };
    let end_edit = move |(memory_id, text): (&'static str, Option<String>)| {
        editing_id.set(None);
        if let Some(text) = text {
            on_edit.call((memory_id, text));
        }
        let selector = memory_selector_of(memory_id, "edit");
        focus_later(selector);
    };
    let pin = move |(memory_id, is_pinned): (&'static str, bool)| {
        on_pin_change.call((memory_id, is_pinned));
        let selector = memory_selector_of(memory_id, "pin");
        focus_later(selector);
    };
    let clear_search = move |_: MouseEvent| {
        query.set(String::new());
        scopes.set(SCOPES.to_vec());
    };
    let handles = ListHandles {
        memories: &memories,
        query: &searched,
        editing_id: editing_id(),
        confirming_id: confirming_id(),
        pressed_pin_id,
        quiet_use_keys: &quiet_use_keys,
        on_start_edit: EventHandler::new(start_edit),
        on_end_edit: EventHandler::new(end_edit),
        on_pin: EventHandler::new(pin),
        on_forget_one: EventHandler::new(forget_one),
        on_ask_forget_source: EventHandler::new(ask_forget_source),
        on_cancel_forget_source: EventHandler::new(cancel_forget_source),
        on_forget_source: EventHandler::new(forget_source),
        on_undo: EventHandler::new(undo),
    };
    let total = memories.len();
    let noun = noun_of(total, "memory", Some("memories"));
    let scope_values = scope_values_of(&chosen);
    let change_scopes = move |values: Vec<String>| scopes.set(scopes_of(&values));
    let scope_items = SCOPES.map(|scope| scope_item_of(&memories, scope));
    rsx! {
        section { aria_label: "What Writer remembers", class: SECTION_CLASS,
            header { class: "flex items-baseline justify-between gap-3",
                h3 { class: "text-sm font-medium", "Memory" }
                p { class: "text-muted-foreground text-xs",
                    MotionNumber { value: total as f64 }
                    " "
                    "{noun}"
                }
            }
            if !is_compact {
                div { class: "flex flex-col gap-2",
                    div { class: "relative",
                        label { r#for: search_id.clone(), class: "sr-only", "Search the memories" }
                        SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
                        Input {
                            id: search_id.clone(),
                            value: searched.clone(),
                            on_value_change: move |text: String| query.set(text),
                            r#type: "search",
                            placeholder: "Search what it remembers",
                            class: "ps-8 pe-8",
                        }
                        if has_query {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                "aria-label": "Clear the search",
                                onclick: move |_: MouseEvent| query.set(String::new()),
                                class: "text-muted-foreground absolute end-0.5 top-1/2 size-7 -translate-y-1/2",
                                XIcon {}
                            }
                        }
                    }
                    ToggleGroup {
                        multiple: true,
                        "aria-label": "Scopes",
                        value: scope_values,
                        on_value_change: change_scopes,
                        size: ToggleSize::Sm,
                        class: "gap-1",
                        for (value, label, count) in scope_items {
                            ToggleGroupItem {
                                key: "{value}",
                                value,
                                variant: ToggleVariant::Outline,
                                class: "rounded-full px-3 text-xs",
                                "{label}"
                                span { class: "text-muted-foreground tabular-nums",
                                    MotionNumber { value: count }
                                }
                            }
                        }
                    }
                }
            }
            ul {
                "aria-label": "Memories",
                class: "-mx-2 flex flex-col",
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                for row in rows {
                    EntryRow {
                        key: "{row.key}",
                        presence: row.presence,
                        motion: row_motion,
                        {entry_view(row.item, &handles)}
                    }
                }
            }
            if empty.is_mounted() {
                div {
                    class: "overflow-hidden",
                    style: empty.style(),
                    "data-ndekoui-presence": empty.mark(),
                    onmounted: move |event| empty.on_mounted(event),
                    div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col items-center gap-3 rounded-lg px-4 py-6 text-center",
                        p { class: "text-muted-foreground text-[13px]", "{empty_line}" }
                        if !is_compact {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: clear_search,
                                "Show every memory"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One line of the list, entering, at rest or leaving.
#[component]
fn EntryRow(presence: PresenceRow, motion: PresenceMotion, children: Element) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}

/// The turn that used a memory last: its question, and what memory was
/// searched for.
#[component]
fn WhyUsed(call: ToolCall) -> Element {
    let query = query_of(&call);
    let has_query = !query.is_empty();
    let started_at = call.started_at.unwrap_or(0.0);
    let class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        "text-muted-foreground",
    ]);
    rsx! {
        Popover {
            PopoverTrigger { class, aria_label: "Why was this used?", HistoryIcon {} }
            PopoverContent { align: Align::End, class: "flex w-72 flex-col gap-2 p-3",
                PopoverTitle { class: "text-muted-foreground text-xs font-normal", "Used while answering" }
                p { class: "text-[13px] leading-5 font-medium text-balance", "{call.label}" }
                if has_query {
                    p { class: "text-muted-foreground text-xs leading-5",
                        "Memory was searched for \u{201c}"
                        "{query}"
                        "\u{201d}, "
                        RelativeTime { at: started_at }
                    }
                }
            }
        }
    }
}

/// One memory: its text, or the field that edits it, its source and when it
/// was last used, and its actions. Forgetting its whole source asks first.
#[component]
fn MemoryRow(
    memory: AgentMemoryItem,
    query: String,
    source_count: usize,
    is_editing: bool,
    is_confirming_source: bool,
    /// True once a turn used the memory after the list was shown: the row
    /// lights for that turn.
    shows_use: bool,
    is_pin_pressed: bool,
    on_start_edit: EventHandler<&'static str>,
    on_end_edit: EventHandler<(&'static str, Option<String>)>,
    on_pin: EventHandler<(&'static str, bool)>,
    on_forget: EventHandler<AgentMemoryItem>,
    on_ask_forget_source: EventHandler<&'static str>,
    on_cancel_forget_source: EventHandler<&'static str>,
    on_forget_source: EventHandler<AgentMemoryItem>,
) -> Element {
    let first_text = memory.text.clone();
    let mut draft = use_signal(move || first_text);
    let field_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let confirm = use_presence(is_confirming_source, row_motion);
    let used_keys = [used_key_of(&memory)];
    let source_word = count_of(source_count, "memory", Some("memories"));
    let text = draft();
    let is_blank = text.trim().is_empty();
    let memory_id = memory.id;
    let is_pinned = memory.is_pinned;
    let source = memory.source;
    let source_label = format!("Source: {}, more actions", source.title);
    let shown_text = memory.text.clone();
    let start_edit = move |_: MouseEvent| {
        draft.set(shown_text.clone());
        on_start_edit.call(memory_id);
    };
    let save = move || {
        if is_blank {
            return;
        }
        let trimmed = draft.peek().trim().to_string();
        on_end_edit.call((memory_id, Some(trimmed)));
    };
    let cancel = move || on_end_edit.call((memory_id, None));
    let field_keys = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            event.prevent_default();
            cancel();
            return;
        }
        if is_save_key(&event) {
            event.prevent_default();
            save();
        }
    };
    let pin_class = cn(&["text-muted-foreground", pressed_quiet_of(is_pin_pressed)]);
    let pinned_memory = memory.clone();
    let source_memory = memory.clone();
    let used_by = memory.used_by.clone();
    rsx! {
        div { "data-memory": memory_id, class: "relative isolate px-2 py-2.5",
            if shows_use {
                // Keyed on the turn that used it: a new turn draws the tint
                // again, and its transition plays once more.
                for used_key in used_keys {
                    span {
                        key: "{used_key}",
                        "aria-hidden": "true",
                        class: USED_FLASH,
                    }
                }
            }
            if is_pinned {
                span { class: "sr-only", "Pinned. " }
            }
            if is_editing {
                div { class: "flex flex-col gap-2",
                    label { r#for: field_id.clone(), class: "sr-only", "Edit the memory" }
                    Textarea {
                        id: field_id.clone(),
                        value: text.clone(),
                        on_value_change: move |next: String| draft.set(next),
                        onkeydown: field_keys,
                        onmounted: focus_mounted,
                        aria_invalid: is_blank.to_string(),
                        class: "min-h-14",
                    }
                    div { class: "flex flex-wrap items-center gap-2",
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            onclick: move |_: MouseEvent| save(),
                            disabled: is_blank,
                            focusable_when_disabled: true,
                            CheckIcon {}
                            "Save"
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_: MouseEvent| cancel(),
                            "Cancel"
                        }
                        span { class: "text-muted-foreground ms-auto hidden items-center gap-1 text-xs @sm:flex",
                            Kbd { "Ctrl" }
                            Kbd { "Enter" }
                            " saves"
                        }
                    }
                }
            } else {
                p { class: "text-[13px] leading-5 text-pretty", {marked_view(&memory.text, &query)} }
            }
            div { class: "mt-1 flex items-center gap-2",
                DropdownMenu {
                    DropdownMenuTrigger {
                        class: SOURCE_TRIGGER,
                        "aria-label": source_label,
                        "data-action": "source",
                        {source_glyph_of(source.kind)}
                        span { class: "truncate", {marked_view(source.title, &query)} }
                    }
                    DropdownMenuContent { align: Align::Start,
                        DropdownMenuItem {
                            variant: DropdownMenuItemVariant::Destructive,
                            onclick: move |_: MouseEvent| on_ask_forget_source.call(memory_id),
                            EraserIcon {}
                            "Forget everything from this source"
                        }
                    }
                }
                span { class: "text-muted-foreground shrink-0 text-xs",
                    "used "
                    RelativeTime { at: memory.last_used_at }
                }
                if !is_editing {
                    span { class: "ms-auto flex shrink-0 items-center",
                        if let Some(call) = used_by {
                            WhyUsed { call }
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            "aria-label": pin_label_of(is_pinned),
                            onclick: move |_: MouseEvent| on_pin.call((memory_id, !is_pinned)),
                            "data-action": "pin",
                            class: pin_class,
                            Swap { swap_key: is_pinned.to_string(), {pin_glyph_of(is_pinned)} }
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            "aria-label": "Edit this memory",
                            onclick: start_edit,
                            "data-action": "edit",
                            class: "text-muted-foreground",
                            PencilIcon {}
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            "aria-label": "Forget this memory",
                            onclick: move |_: MouseEvent| on_forget.call(pinned_memory.clone()),
                            "data-action": "forget",
                            class: "text-muted-foreground hover:text-destructive-ink",
                            TrashIcon {}
                        }
                    }
                }
            }
            if confirm.is_mounted() {
                div {
                    class: "overflow-hidden",
                    style: confirm.style(),
                    "data-ndekoui-presence": confirm.mark(),
                    onmounted: move |event| confirm.on_mounted(event),
                    div { class: "bg-destructive/[0.06] mt-2 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg px-3 py-2",
                        p { class: "min-w-0 flex-1 text-xs leading-5",
                            "Forget all {source_word} from {source.title}?"
                        }
                        div { class: "flex items-center gap-1.5",
                            Button {
                                r#type: "button",
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Destructive,
                                onclick: move |_: MouseEvent| on_forget_source.call(source_memory.clone()),
                                "Forget {source_word}"
                            }
                            Button {
                                r#type: "button",
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Ghost,
                                onclick: move |_: MouseEvent| on_cancel_forget_source.call(memory_id),
                                "Cancel"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The line a forgotten memory leaves for five seconds, with its Undo.
#[component]
fn UndoLine(pending: PendingForget, on_undo: EventHandler<String>) -> Element {
    let key = pending.key.clone();
    rsx! {
        div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] my-1.5 flex items-center gap-3 rounded-lg py-1.5 ps-3 pe-1.5",
            p { class: "text-muted-foreground min-w-0 flex-1 truncate text-xs", "{pending.label}" }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_: MouseEvent| on_undo.call(key.clone()),
                "data-undo": pending.key.clone(),
                class: "relative shrink-0 overflow-hidden",
                RotateCcwIcon {}
                "Undo"
                span { "aria-hidden": "true", class: UNDO_BAR }
            }
        }
    }
}

const KICKOFF: MemorySource = MemorySource {
    id: "kickoff",
    kind: SourceKind::Conversation,
    title: "Kickoff call, Oct 2",
};

const CONTACTS: MemorySource = MemorySource {
    id: "contacts",
    kind: SourceKind::File,
    title: "vendor-contacts.csv",
};

const STYLE_NOTES: MemorySource = MemorySource {
    id: "style",
    kind: SourceKind::Conversation,
    title: "Style notes with Ines",
};

const WRITING_GUIDE: MemorySource = MemorySource {
    id: "guide",
    kind: SourceKind::File,
    title: "writing-guide.md",
};

const CREDIT_THREAD: MemorySource = MemorySource {
    id: "credit-thread",
    kind: SourceKind::Conversation,
    title: "Credit request, today",
};

/// When the page loaded: the memories were used hours or days before.
fn loaded_at() -> f64 {
    static LOADED_AT: OnceLock<f64> = OnceLock::new();
    *LOADED_AT.get_or_init(now_ms)
}

fn days_ago(days: f64) -> f64 {
    let since = days * DAY_MS;
    loaded_at() - since
}

fn hours_ago(hours: f64) -> f64 {
    let since = hours * HOUR_MS;
    loaded_at() - since
}

fn query_input_of(query: &str) -> Vec<(String, JsonValue)> {
    let value = JsonValue::String(query.to_string());
    vec![("query".to_string(), value)]
}

fn earlier_recall(id: &str, question: &str, query: &str, at: f64) -> ToolCall {
    ToolCall {
        id: id.to_string(),
        tool: "recall".to_string(),
        label: question.to_string(),
        status: CallStatus::Done,
        agent_id: Some("writer".to_string()),
        input: Some(query_input_of(query)),
        started_at: Some(at),
        ended_at: Some(at),
        ..ToolCall::default()
    }
}

fn remembered(
    id: &'static str,
    text: &str,
    scope: MemoryScope,
    source: MemorySource,
    last_used_at: f64,
) -> AgentMemoryItem {
    AgentMemoryItem {
        id,
        text: text.to_string(),
        scope,
        source,
        is_pinned: false,
        last_used_at,
        used_by: None,
    }
}

fn memories() -> Vec<AgentMemoryItem> {
    let terms_used_at = days_ago(3.0);
    let money_used_at = hours_ago(2.0);
    let terms_recall = earlier_recall(
        "earlier-terms",
        "When is the Brightmoor invoice of October due?",
        "Brightmoor payment terms",
        terms_used_at,
    );
    let money_recall = earlier_recall(
        "earlier-money",
        "Write the Q3 spend summary for finance",
        "how to write amounts in reports",
        money_used_at,
    );
    vec![
        AgentMemoryItem {
            is_pinned: true,
            used_by: Some(terms_recall),
            ..remembered(
                "terms",
                "Brightmoor bills at 45 days, not 30. Ask before assuming a late fee.",
                MemoryScope::Project,
                KICKOFF,
                terms_used_at,
            )
        },
        remembered(
            "contact",
            "Dana Ruiz handles credits at Brightmoor: accounts@brightmoor-supply.example",
            MemoryScope::Project,
            CONTACTS,
            days_ago(6.0),
        ),
        AgentMemoryItem {
            used_by: Some(money_recall),
            ..remembered(
                "money",
                "Write money with two decimals in every report: $1,840.20, never $1,840.",
                MemoryScope::Everywhere,
                STYLE_NOTES,
                money_used_at,
            )
        },
        remembered(
            "ostrava",
            "We stopped ordering from Ostrava Supply in August.",
            MemoryScope::Project,
            KICKOFF,
            days_ago(12.0),
        ),
        remembered(
            "tone",
            "Keep vendor emails short and polite, under 150 words.",
            MemoryScope::Everywhere,
            WRITING_GUIDE,
            days_ago(20.0),
        ),
        remembered(
            "fiscal",
            "Our fiscal year starts on February 1.",
            MemoryScope::Everywhere,
            STYLE_NOTES,
            days_ago(41.0),
        ),
    ]
}

fn recall(id: &str, question: &str, query: &str, memory_ids: &[&str]) -> RunEvent {
    let ids = memory_ids
        .iter()
        .map(|memory_id| JsonValue::String(memory_id.to_string()));
    let ids = JsonValue::Array(ids.collect());
    let mut input = query_input_of(query);
    input.push(("memoryIds".to_string(), ids));
    let call = ToolCall {
        id: id.to_string(),
        tool: "recall".to_string(),
        label: question.to_string(),
        status: CallStatus::Running,
        agent_id: Some("writer".to_string()),
        input: Some(input),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn recalled(id: &str) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

#[derive(Clone, Debug, PartialEq)]
struct MemoryState {
    run: RunSnapshot,
    memories: Vec<AgentMemoryItem>,
    /// What the agent last did with its memory, for the live region.
    note: String,
}

#[derive(Clone, Debug, PartialEq)]
enum MemoryAction {
    Events(RunBatch),
    Save,
    Edit {
        memory_id: &'static str,
        text: String,
    },
    Pin {
        memory_id: &'static str,
        is_pinned: bool,
    },
    Forget(Vec<&'static str>),
}

type MemoryStep = SessionStep<MemoryState, MemoryAction>;

fn initial() -> MemoryState {
    let run = RunSnapshot {
        id: "memory".to_string(),
        ..RunSnapshot::default()
    };
    MemoryState {
        run,
        memories: memories(),
        note: String::new(),
    }
}

fn with_change(
    state: &MemoryState,
    memory_id: &str,
    change: impl Fn(&mut AgentMemoryItem),
) -> MemoryState {
    let mut next = state.clone();
    for memory in next.memories.iter_mut() {
        if memory.id == memory_id {
            change(memory);
        }
    }
    next
}

/// The agent keeps what it just learned: the memory joins the list, used a
/// moment ago.
fn with_saved(state: &MemoryState, now: f64) -> MemoryState {
    let is_known = state.memories.iter().any(|memory| memory.id == SAVED_ID);
    if is_known {
        return state.clone();
    }
    let saved = remembered(
        SAVED_ID,
        SAVED_TEXT,
        MemoryScope::Project,
        CREDIT_THREAD,
        now,
    );
    let mut next = state.clone();
    next.memories.push(saved);
    next.note = format!("Writer saved a memory: {SAVED_TEXT}");
    next
}

fn without(state: &MemoryState, memory_ids: &[&'static str]) -> MemoryState {
    let mut next = state.clone();
    next.memories
        .retain(|memory| !memory_ids.contains(&memory.id));
    next
}

fn with_events(state: &MemoryState, events: &RunBatch, now: f64) -> MemoryState {
    let run = apply_batch_at(&state.run, events, now);
    let note = announcement_of(&run.calls);
    MemoryState {
        run,
        memories: state.memories.clone(),
        note,
    }
}

fn apply_at(state: &MemoryState, action: &MemoryAction, now: f64) -> MemoryState {
    match action {
        MemoryAction::Save => with_saved(state, now),
        MemoryAction::Edit { memory_id, text } => {
            with_change(state, memory_id, |memory| memory.text = text.clone())
        }
        MemoryAction::Pin {
            memory_id,
            is_pinned,
        } => with_change(state, memory_id, |memory| memory.is_pinned = *is_pinned),
        MemoryAction::Forget(memory_ids) => without(state, memory_ids),
        MemoryAction::Events(events) => with_events(state, events, now),
    }
}

/// Times are stamped when an action lands, as a backend would stream it.
fn reducer(state: &MemoryState, action: &MemoryAction) -> MemoryState {
    apply_at(state, action, now_ms())
}

/// The memories were used days ago, so the resting state is stamped on the
/// same clock as they are.
fn apply_after_loading(
    state: &MemoryState,
    action: &MemoryAction,
    since_start: f64,
) -> MemoryState {
    let at = loaded_at() + since_start;
    apply_at(state, action, at)
}

fn landing(after: f64, event: RunEvent) -> MemoryStep {
    let events = batch_of(vec![event]);
    SessionStep::new(after, MemoryAction::Events(events))
}

fn script() -> Vec<MemoryStep> {
    let pin_saved = MemoryAction::Pin {
        memory_id: SAVED_ID,
        is_pinned: true,
    };
    vec![
        landing(
            1800.0,
            recall(
                "turn-1",
                "Draft the credit request to Brightmoor",
                "Brightmoor payment terms and contacts",
                &["terms", "contact"],
            ),
        ),
        landing(500.0, recalled("turn-1")),
        SessionStep::new(2600.0, MemoryAction::Save),
        SessionStep::new(2400.0, pin_saved)
            .by(StepBy::Demo)
            .press("pin"),
        landing(
            2600.0,
            recall(
                "turn-2",
                "Which vendors changed their prices in Q3?",
                "vendors we still order from",
                &["ostrava", "money"],
            ),
        ),
        landing(500.0, recalled("turn-2")),
    ]
}

fn session_config() -> SessionConfig<MemoryState, MemoryAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_after_loading);
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn pressed_pin_of(pressed: Option<&str>) -> Option<&'static str> {
    if pressed == Some("pin") {
        return Some(SAVED_ID);
    }
    None
}

fn uses_memory(call: &ToolCall, memory_id: &str) -> bool {
    let memory_ids = memory_ids_of(call);
    memory_ids.iter().any(|used_id| used_id == memory_id)
}

fn with_recall(memory: &AgentMemoryItem, calls: &[ToolCall]) -> AgentMemoryItem {
    let recall = calls.iter().rev().find(|call| uses_memory(call, memory.id));
    let used_by = recall.cloned().or_else(|| memory.used_by.clone());
    let used_at = used_by.as_ref().and_then(|call| call.started_at);
    let used_at = used_at.unwrap_or(0.0);
    let last_used_at = memory.last_used_at.max(used_at);
    AgentMemoryItem {
        used_by,
        last_used_at,
        ..memory.clone()
    }
}

fn with_recalls(memories: &[AgentMemoryItem], calls: &[ToolCall]) -> Vec<AgentMemoryItem> {
    memories
        .iter()
        .map(|memory| with_recall(memory, calls))
        .collect()
}

fn announcement_of(calls: &[ToolCall]) -> String {
    let Some(latest) = calls.last() else {
        return String::new();
    };
    let memory_ids = memory_ids_of(latest);
    let word = count_of(memory_ids.len(), "memory", Some("memories"));
    format!("Writer used {word} to answer: {}", latest.label)
}

const fn pin_message_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Pinned. It moved to the Pinned group";
    }
    "Unpinned"
}
