use std::cmp::Ordering;
use std::collections::HashSet;
use std::sync::OnceLock;

use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::html::{Div, Section};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::icons::{
    CheckIcon, EraserIcon, FileTextIcon, HistoryIcon, MessageCircleIcon, PencilIcon, PinIcon,
    PinOffIcon, RotateCcwIcon, SearchIcon, TrashIcon, XIcon,
};
use ndekoui_leptos::json::JsonValue;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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
pub fn Agent08() -> impl IntoView {
    let variant = RwSignal::new(MemoryVariant::Full);
    let message = RwSignal::new(String::new());
    let round = RwSignal::new(0_u32);
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let restart = session.restart;
    let shown = Memo::new(move |_| {
        state.with(|current| with_recalls(&current.memories, &current.run.calls))
    });
    let pressed_pin_id = Signal::derive(move || pressed_pin_of(pressed.get()));
    let variant_value = Signal::derive(move || variant.get().value().to_string());
    let spoken = Signal::derive(move || {
        let note = state.with(|current| current.note.clone());
        spoken_unless(is_autoplaying.get(), &note).to_string()
    });
    let change_variant = Callback::new(move |value: String| variant.set(variant_of(&value)));
    let edit = Callback::new(move |(memory_id, text): (&'static str, String)| {
        act.run(MemoryAction::Edit { memory_id, text });
        message.set("Memory saved".to_string());
    });
    let change_pin = Callback::new(move |(memory_id, is_pinned): (&'static str, bool)| {
        act.run(MemoryAction::Pin {
            memory_id,
            is_pinned,
        });
        message.set(pin_message_of(is_pinned).to_string());
    });
    let forget = Callback::new(move |memory_ids: Vec<&'static str>| {
        let word = count_of(memory_ids.len(), "memory", Some("memories"));
        act.run(MemoryAction::Forget(memory_ids));
        message.set(format!("Forgot {word} for good"));
    });
    let start_over = Callback::new(move |_: MouseEvent| {
        message.set("Every memory is back".to_string());
        round.update(|current| *current += 1);
        restart.run(());
    });
    let memory = move || {
        round.track();
        view! {
            <AgentMemory
                memories=shown
                variant=variant
                on_edit=edit
                on_pin_change=change_pin
                on_forget=forget
                pressed_pin_id=pressed_pin_id
            />
        }
        .into_any()
    };
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[50.5rem] w-full max-w-[32rem] flex-col gap-3">
            <Segments
                value=variant_value
                segments=variants()
                on_value_change=change_variant
                label="Variant"
                class="w-40 self-end"
            />
            <ClockGate is_active=session.is_in_view>{memory}</ClockGate>
            <div class="flex h-7 items-center justify-end">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=start_over
                    class="text-muted-foreground"
                >
                    <RotateCcwIcon />
                    "Start over"
                </Button>
            </div>
            <LiveRegion message=message />
            <LiveRegion message=spoken />
        </div>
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

fn source_glyph_of(kind: SourceKind) -> AnyView {
    match kind {
        SourceKind::Conversation => view! { <MessageCircleIcon /> }.into_any(),
        SourceKind::File => view! { <FileTextIcon /> }.into_any(),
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

fn heading_label_of(entry: &ListEntry) -> &'static str {
    let ListEntry::Heading { label, .. } = entry else {
        return "";
    };
    label
}

fn memory_in(entry: &ListEntry) -> Option<AgentMemoryItem> {
    let ListEntry::Memory(memory) = entry else {
        return None;
    };
    let shown = memory.as_ref();
    Some(shown.clone())
}

fn entry_in(entries: &[ListEntry], key: &str) -> Option<ListEntry> {
    let found = entries.iter().find(|entry| entry.key() == key);
    found.cloned()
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

fn piece_view(piece: TextPiece) -> AnyView {
    if piece.is_match {
        return view! { <mark class="bg-warning/25 text-foreground rounded-[3px] px-px">{piece.text}</mark> }
            .into_any();
    }
    view! { <span>{piece.text}</span> }.into_any()
}

fn marked_view(text: &str, query: &str) -> AnyView {
    let pieces = pieces_of(text, query);
    pieces.into_iter().map(piece_view).collect_view().into_any()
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

fn pin_glyph_of(is_pinned: bool) -> AnyView {
    if is_pinned {
        return view! { <PinOffIcon /> }.into_any();
    }
    view! { <PinIcon /> }.into_any()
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

fn root_element(root: NodeRef<Section>) -> Option<Element> {
    let section = root.get_untracked()?;
    Some(section.into())
}

fn focus_field(wrapper: &HtmlElement) {
    let Ok(Some(field)) = wrapper.query_selector("textarea") else {
        return;
    };
    let Ok(field) = field.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = field.focus();
}

/// What each row of the list reads and calls.
#[derive(Clone, Copy)]
struct ListHandles {
    drawn: RwSignal<Vec<ListEntry>>,
    memories: Signal<Vec<AgentMemoryItem>>,
    query: RwSignal<String>,
    editing_id: RwSignal<Option<&'static str>>,
    confirming_id: RwSignal<Option<&'static str>>,
    pressed_pin_id: Signal<Option<&'static str>>,
    quiet_use_keys: StoredValue<HashSet<String>>,
    on_start_edit: Callback<&'static str>,
    on_end_edit: Callback<(&'static str, Option<String>)>,
    on_pin: Callback<(&'static str, bool)>,
    on_forget_one: Callback<AgentMemoryItem>,
    on_ask_forget_source: Callback<&'static str>,
    on_cancel_forget_source: Callback<&'static str>,
    on_forget_source: Callback<AgentMemoryItem>,
    on_undo: Callback<String>,
}

/// The memories of an agent: searched, filtered by scope, grouped with the
/// pinned ones first. Forgetting holds the memory back behind an Undo for
/// five seconds before `on_forget` runs.
#[component]
fn AgentMemory(
    #[prop(into)] memories: Signal<Vec<AgentMemoryItem>>,
    #[prop(into)] variant: Signal<MemoryVariant>,
    on_edit: Callback<(&'static str, String)>,
    on_pin_change: Callback<(&'static str, bool)>,
    /// Runs once the Undo window has closed.
    on_forget: Callback<Vec<&'static str>>,
    /// The memory whose pin a demonstration holds down.
    #[prop(into)]
    pressed_pin_id: Signal<Option<&'static str>>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let scopes = RwSignal::new(SCOPES.to_vec());
    let editing_id = RwSignal::new(None::<&'static str>);
    let confirming_id = RwSignal::new(None::<&'static str>);
    let pending = RwSignal::new(Vec::<PendingForget>::new());
    let first_memories = memories.get_untracked();
    let quiet_use_keys = StoredValue::new(used_keys_of(&first_memories));
    let root = NodeRef::<Section>::new();
    let undone_keys = StoredValue::new(HashSet::<String>::new());
    let search_id = StoredValue::new(use_id());
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let is_compact = Signal::derive(move || variant.get() == MemoryVariant::Compact);
    let shown = Memo::new(move |_| {
        let compact = is_compact.get();
        let chosen = scopes.get();
        let text = query.get();
        memories.with(|all| shown_of(all, &chosen, &text, compact))
    });
    let entries = Memo::new(move |_| {
        let other_label = other_label_of(is_compact.get());
        let waiting = pending.get();
        shown.with(|ordered| entries_of(ordered, &waiting, other_label))
    });
    let shows_empty = Signal::derive(move || {
        let is_empty = shown.with(Vec::is_empty);
        let has_pending = pending.with(|waiting| !waiting.is_empty());
        is_empty && !has_pending
    });
    let has_query = Signal::derive(move || query.with(|text| !text.is_empty()));
    let empty = use_presence(shows_empty, row_motion);
    let slide = use_layout_slide();
    let drawn = RwSignal::new(entries.get_untracked());
    // Effects run after mount, and never on the server. The rows are
    // measured before the page shows the new order, then slide there.
    Effect::new(move |_| {
        let next = entries.get();
        let next_order = order_key_of(&next);
        let drawn_order = drawn.with_untracked(|shown| order_key_of(shown));
        if next_order != drawn_order {
            let reduce = should_reduce_motion.get_untracked();
            let spring = spring_of(reduce);
            slide.slide_on_change(spring, reduce);
        }
        drawn.set(next);
    });
    let rows = use_presence_list(drawn, ListEntry::key, PresenceMode::Sync);
    let close_undo =
        move |key: &str| pending.update(|waiting| waiting.retain(|forget| forget.key != key));
    let commit = move |forget: PendingForget| {
        let was_undone = undone_keys.with_value(|keys| keys.contains(&forget.key));
        if was_undone {
            return;
        }
        close_undo(&forget.key);
        on_forget.run(forget.memory_ids);
    };
    let hold_forget = move |forget: PendingForget| {
        let selector = format!("[data-undo=\"{}\"]", forget.key);
        let waiting = forget.clone();
        pending.update(|all| all.push(waiting));
        confirming_id.set(None);
        focus_later(root_element(root), selector);
        timeouts.schedule(move || commit(forget), UNDO_MS);
    };
    let forget_one = Callback::new(move |memory: AgentMemoryItem| {
        let key = format!("one-{}-{}", memory.id, now_ms());
        let label = format!("Forgot {}", quote_of(&memory.text));
        hold_forget(PendingForget {
            key,
            memory_ids: vec![memory.id],
            anchor_id: memory.id,
            label,
        });
    });
    let forget_source = Callback::new(move |memory: AgentMemoryItem| {
        let memory_ids = memories.with_untracked(|all| from_source(all, memory.source.id));
        let word = count_of(memory_ids.len(), "memory", Some("memories"));
        let key = format!("source-{}-{}", memory.source.id, now_ms());
        let label = format!("Forgot {word} from {}", memory.source.title);
        hold_forget(PendingForget {
            key,
            memory_ids,
            anchor_id: memory.id,
            label,
        });
    });
    let undo = Callback::new(move |key: String| {
        let forget = pending.with_untracked(|waiting| {
            waiting
                .iter()
                .find(|candidate| candidate.key == key)
                .cloned()
        });
        undone_keys.update_value(|keys| {
            keys.insert(key.clone());
        });
        close_undo(&key);
        let Some(forget) = forget else {
            return;
        };
        let selector = format!(
            "[data-memory=\"{}\"] [data-action=\"forget\"]",
            forget.anchor_id
        );
        focus_later(root_element(root), selector);
    });
    // The menu's item asks; the focus then goes to the confirm button
    // instead of back to the menu's trigger.
    let ask_forget_source = Callback::new(move |memory_id: &'static str| {
        confirming_id.set(Some(memory_id));
        let selector = format!("[data-memory=\"{memory_id}\"] > .overflow-hidden button");
        focus_later(root_element(root), selector);
    });
    let cancel_forget_source = Callback::new(move |memory_id: &'static str| {
        confirming_id.set(None);
        let selector = format!("[data-memory=\"{memory_id}\"] [data-action=\"source\"]");
        focus_later(root_element(root), selector);
    });
    let start_edit = Callback::new(move |memory_id: &'static str| {
        editing_id.set(Some(memory_id));
        confirming_id.set(None);
    });
    let end_edit = Callback::new(move |(memory_id, text): (&'static str, Option<String>)| {
        editing_id.set(None);
        if let Some(text) = text {
            on_edit.run((memory_id, text));
        }
        let selector = format!("[data-memory=\"{memory_id}\"] [data-action=\"edit\"]");
        focus_later(root_element(root), selector);
    });
    let pin = Callback::new(move |(memory_id, is_pinned): (&'static str, bool)| {
        on_pin_change.run((memory_id, is_pinned));
        let selector = format!("[data-memory=\"{memory_id}\"] [data-action=\"pin\"]");
        focus_later(root_element(root), selector);
    });
    let clear_search = move |_: MouseEvent| {
        query.set(String::new());
        scopes.set(SCOPES.to_vec());
    };
    let handles = ListHandles {
        drawn,
        memories,
        query,
        editing_id,
        confirming_id,
        pressed_pin_id,
        quiet_use_keys,
        on_start_edit: start_edit,
        on_end_edit: end_edit,
        on_pin: pin,
        on_forget_one: forget_one,
        on_ask_forget_source: ask_forget_source,
        on_cancel_forget_source: cancel_forget_source,
        on_forget_source: forget_source,
        on_undo: undo,
    };
    let total = Signal::derive(move || memories.with(Vec::len) as f64);
    let noun = move || {
        let count = memories.with(Vec::len);
        noun_of(count, "memory", Some("memories"))
    };
    let scope_values = Signal::derive(move || scopes.with(|chosen| scope_values_of(chosen)));
    let change_scopes = Callback::new(move |values: Vec<String>| scopes.set(scopes_of(&values)));
    let query_value = Signal::derive(move || query.get());
    let clear_query = move |_: MouseEvent| query.set(String::new());
    let clear_button = move || {
        let is_shown = has_query.get();
        is_shown.then(|| {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Clear the search"
                    on_click=clear_query
                    class="text-muted-foreground absolute end-0.5 top-1/2 size-7 -translate-y-1/2"
                >
                    <XIcon />
                </Button>
            }
        })
    };
    let scope_items = move || {
        SCOPES
            .into_iter()
            .map(|scope| {
                let in_scope =
                    Signal::derive(move || memories.with(|all| count_in_scope(all, scope)));
                view! {
                    <ToggleGroupItem
                        value=scope_value_of(scope).to_string()
                        variant=ToggleVariant::Outline
                        class="rounded-full px-3 text-xs"
                    >
                        {scope_label_of(scope)}
                        <span class="text-muted-foreground tabular-nums">
                            <MotionNumber value=in_scope />
                        </span>
                    </ToggleGroupItem>
                }
            })
            .collect_view()
    };
    let search = move || {
        let compact = is_compact.get();
        (!compact).then(|| {
            view! {
                <div class="flex flex-col gap-2">
                    <div class="relative">
                        <label for=search_id.get_value() class="sr-only">
                            "Search the memories"
                        </label>
                        <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
                        <Input
                            id=search_id.get_value()
                            value=query_value
                            on_value_change=move |text: String| query.set(text)
                            attr:r#type="search"
                            attr:placeholder="Search what it remembers"
                            class="ps-8 pe-8"
                        />
                        {clear_button}
                    </div>
                    <ToggleGroup
                        multiple=true
                        attr:aria-label="Scopes"
                        value=scope_values
                        on_value_change=change_scopes
                        size=ToggleSize::Sm
                        class="gap-1"
                    >
                        {scope_items}
                    </ToggleGroup>
                </div>
            }
            .into_any()
        })
    };
    let empty_line = move || {
        let has_scopes = scopes.with(|chosen| !chosen.is_empty());
        query.with(|text| empty_line_of(text, has_scopes))
    };
    let show_every = move || {
        let compact = is_compact.get();
        (!compact).then(|| {
            view! {
                <Button r#type="button" variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=clear_search>
                    "Show every memory"
                </Button>
            }
        })
    };
    view! {
        <section node_ref=root aria-label="What Writer remembers" class=SECTION_CLASS>
            <header class="flex items-baseline justify-between gap-3">
                <h3 class="text-sm font-medium">"Memory"</h3>
                <p class="text-muted-foreground text-xs">
                    <MotionNumber value=total />
                    " "
                    {noun}
                </p>
            </header>
            {search}
            <ul aria-label="Memories" class="-mx-2 flex flex-col" node_ref=slide.node()>
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <EntryRow first=row.item presence=row.presence motion=row_motion handles=handles />
                </For>
            </ul>
            <Show when=move || empty.is_mounted()>
                <div class="overflow-hidden" style=move || empty.style() node_ref=empty.node()>
                    <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col items-center gap-3 rounded-lg px-4 py-6 text-center">
                        <p class="text-muted-foreground text-[13px]">{empty_line}</p>
                        {show_every}
                    </div>
                </div>
            </Show>
        </section>
    }
    .into_any()
}

/// One line of the list, entering, at rest or leaving. It follows its entry
/// while the list holds it, and keeps its last look once it leaves.
#[component]
fn EntryRow(
    first: ListEntry,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    handles: ListHandles,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let key = first.key();
    let kept = first.clone();
    let current = Memo::new(move |previous: Option<&ListEntry>| {
        let found = handles.drawn.with(|all| entry_in(all, &key));
        let latest = found.or_else(|| previous.cloned());
        latest.unwrap_or_else(|| kept.clone())
    });
    let content = match first {
        ListEntry::Heading { .. } => {
            let label = move || current.with(heading_label_of);
            view! {
                <p aria-hidden="true" class="text-muted-foreground px-2 pt-2 pb-0.5 text-xs font-medium">
                    {label}
                </p>
            }
            .into_any()
        }
        ListEntry::Undo(pending) => {
            view! { <UndoLine pending=pending on_undo=handles.on_undo /> }.into_any()
        }
        ListEntry::Memory(memory) => {
            let fallback = *memory;
            let latest = Memo::new(move |_| {
                let found = current.with(memory_in);
                found.unwrap_or_else(|| fallback.clone())
            });
            view! { <MemoryRow memory=latest handles=handles /> }.into_any()
        }
    };
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            {content}
        </li>
    }
}

/// The turn that used a memory last: its question, and what memory was
/// searched for.
#[component]
fn WhyUsed(call: ToolCall) -> impl IntoView {
    let label = StoredValue::new(call.label.clone());
    let query = StoredValue::new(query_of(&call));
    let started_at = call.started_at.unwrap_or(0.0);
    let class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        "text-muted-foreground",
    ]);
    let query_line = move || {
        let searched = query.get_value();
        let has_query = !searched.is_empty();
        has_query.then(|| {
            view! {
                <p class="text-muted-foreground text-xs leading-5">
                    "Memory was searched for \u{201c}"
                    {searched}
                    "\u{201d}, "
                    <RelativeTime at=started_at />
                </p>
            }
        })
    };
    view! {
        <Popover>
            <PopoverTrigger class=class attr:aria-label="Why was this used?">
                <HistoryIcon />
            </PopoverTrigger>
            <PopoverContent align=Align::End class="flex w-72 flex-col gap-2 p-3">
                <PopoverTitle class="text-muted-foreground text-xs font-normal">"Used while answering"</PopoverTitle>
                <p class="text-[13px] leading-5 font-medium text-balance">{label.get_value()}</p>
                {query_line}
            </PopoverContent>
        </Popover>
    }
}

/// One memory: its text, or the field that edits it, its source and when it
/// was last used, and its actions. Forgetting its whole source asks first.
#[component]
fn MemoryRow(memory: Memo<AgentMemoryItem>, handles: ListHandles) -> impl IntoView {
    let memory_id = memory.with_untracked(|current| current.id);
    let source = memory.with_untracked(|current| current.source);
    let first_text = memory.with_untracked(|current| current.text.clone());
    let draft = RwSignal::new(first_text);
    let field_id = StoredValue::new(use_id());
    let editor_ref = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let used_key = Memo::new(move |_| memory.with(used_key_of));
    let shows_use = Signal::derive(move || {
        let key = used_key.get();
        let is_quiet = handles
            .quiet_use_keys
            .with_value(|keys| keys.contains(&key));
        !is_quiet
    });
    let used_by = Memo::new(move |_| memory.with(|current| current.used_by.clone()));
    let is_pinned = Memo::new(move |_| memory.with(|current| current.is_pinned));
    let last_used_at = Signal::derive(move || memory.with(|current| current.last_used_at));
    let is_editing = Memo::new(move |_| handles.editing_id.get() == Some(memory_id));
    let is_confirming = Memo::new(move |_| handles.confirming_id.get() == Some(memory_id));
    let is_pin_pressed = Signal::derive(move || handles.pressed_pin_id.get() == Some(memory_id));
    let source_word = Signal::derive(move || {
        let count = handles
            .memories
            .with(|all| from_source(all, source.id).len());
        count_of(count, "memory", Some("memories"))
    });
    let is_blank = Signal::derive(move || draft.with(|text| text.trim().is_empty()));
    let confirm = use_presence(is_confirming, row_motion);
    // The field takes the focus as it opens, as React's autoFocus does.
    Effect::new(move |_| {
        let Some(editor) = editor_ref.get() else {
            return;
        };
        focus_field(&editor);
    });
    let start_edit = move |_: MouseEvent| {
        let text = memory.with_untracked(|current| current.text.clone());
        draft.set(text);
        handles.on_start_edit.run(memory_id);
    };
    let save = move || {
        if is_blank.get_untracked() {
            return;
        }
        let text = draft.with_untracked(|text| text.trim().to_string());
        handles.on_end_edit.run((memory_id, Some(text)));
    };
    let cancel = move || handles.on_end_edit.run((memory_id, None));
    let field_keys = move |event: KeyboardEvent| {
        if event.key() == "Escape" {
            event.prevent_default();
            cancel();
            return;
        }
        let has_command_key = event.meta_key() || event.ctrl_key();
        let is_save_key = event.key() == "Enter" && has_command_key;
        if is_save_key {
            event.prevent_default();
            save();
        }
    };
    let flash = move || {
        used_key.track();
        let is_shown = shows_use.get();
        is_shown.then(|| view! { <span aria-hidden="true" class=USED_FLASH></span> })
    };
    let pinned_word = move || {
        let is_shown = is_pinned.get();
        is_shown.then(|| view! { <span class="sr-only">"Pinned. "</span> })
    };
    let editor = move || {
        let is_shown = is_editing.get();
        is_shown.then(|| {
            view! {
                <div class="flex flex-col gap-2" node_ref=editor_ref>
                    <label for=field_id.get_value() class="sr-only">
                        "Edit the memory"
                    </label>
                    <Textarea
                        value=draft
                        on_value_change=move |text: String| draft.set(text)
                        on:keydown=field_keys
                        attr:id=field_id.get_value()
                        attr:aria-invalid=move || is_blank.get().to_string()
                        class="min-h-14"
                    />
                    <div class="flex flex-wrap items-center gap-2">
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            on_click=move |_: MouseEvent| save()
                            disabled=is_blank
                            focusable_when_disabled=true
                        >
                            <CheckIcon />
                            "Save"
                        </Button>
                        <Button r#type="button" variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=move |_: MouseEvent| cancel()>
                            "Cancel"
                        </Button>
                        <span class="text-muted-foreground ms-auto hidden items-center gap-1 text-xs @sm:flex">
                            <Kbd>"Ctrl"</Kbd>
                            <Kbd>"Enter"</Kbd>
                            " saves"
                        </span>
                    </div>
                </div>
            }
            .into_any()
        })
    };
    let text_line = move || {
        let is_shown = !is_editing.get();
        is_shown.then(|| {
            let text = memory.with(|current| current.text.clone());
            let marked = handles.query.with(|searched| marked_view(&text, searched));
            view! { <p class="text-[13px] leading-5 text-pretty">{marked}</p> }
        })
    };
    let source_label = format!("Source: {}, more actions", source.title);
    let source_title = move || {
        handles
            .query
            .with(|searched| marked_view(source.title, searched))
    };
    let why_used = move || used_by.get().map(|call| view! { <WhyUsed call=call /> });
    let pin_class = Signal::derive(move || {
        cn(&[
            "text-muted-foreground",
            pressed_quiet_of(is_pin_pressed.get()),
        ])
    });
    let pin_key = Signal::derive(move || is_pinned.get().to_string());
    let pin_label = move || pin_label_of(is_pinned.get());
    let pin = move |_: MouseEvent| {
        let next = !is_pinned.get_untracked();
        handles.on_pin.run((memory_id, next));
    };
    let forget = move |_: MouseEvent| handles.on_forget_one.run(memory.get_untracked());
    let actions = move || {
        let is_shown = !is_editing.get();
        is_shown.then(|| {
            view! {
                <span class="ms-auto flex shrink-0 items-center">
                    {why_used}
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=pin_label
                        on_click=pin
                        attr:data-action="pin"
                        class=pin_class
                    >
                        <Swap swap_key=pin_key>{move || pin_glyph_of(is_pinned.get())}</Swap>
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Edit this memory"
                        on_click=start_edit
                        attr:data-action="edit"
                        class="text-muted-foreground"
                    >
                        <PencilIcon />
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Forget this memory"
                        on_click=forget
                        attr:data-action="forget"
                        class="text-muted-foreground hover:text-destructive-ink"
                    >
                        <TrashIcon />
                    </Button>
                </span>
            }
            .into_any()
        })
    };
    let ask = move |_: MouseEvent| handles.on_ask_forget_source.run(memory_id);
    let forget_source = move |_: MouseEvent| handles.on_forget_source.run(memory.get_untracked());
    let cancel_source = move |_: MouseEvent| handles.on_cancel_forget_source.run(memory_id);
    let source_menu = view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=SOURCE_TRIGGER attr:aria-label=source_label attr:data-action="source">
                {source_glyph_of(source.kind)}
                <span class="truncate">{source_title}</span>
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::Start>
                <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive on_click=ask>
                    <EraserIcon />
                    "Forget everything from this source"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any();
    view! {
        <div data-memory=memory_id class="relative isolate px-2 py-2.5">
            {flash}
            {pinned_word}
            {editor}
            {text_line}
            <div class="mt-1 flex items-center gap-2">
                {source_menu}
                <span class="text-muted-foreground shrink-0 text-xs">
                    "used "
                    <RelativeTime at=last_used_at />
                </span>
                {actions}
            </div>
            <Show when=move || confirm.is_mounted()>
                <div class="overflow-hidden" style=move || confirm.style() node_ref=confirm.node()>
                    <div class="bg-destructive/[0.06] mt-2 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg px-3 py-2">
                        <p class="min-w-0 flex-1 text-xs leading-5">
                            "Forget all "
                            {source_word}
                            " from "
                            {source.title}
                            "?"
                        </p>
                        <div class="flex items-center gap-1.5">
                            <Button
                                r#type="button"
                                size=ButtonSize::Sm
                                variant=ButtonVariant::Destructive
                                on_click=forget_source
                            >
                                "Forget "
                                {source_word}
                            </Button>
                            <Button
                                r#type="button"
                                size=ButtonSize::Sm
                                variant=ButtonVariant::Ghost
                                on_click=cancel_source
                            >
                                "Cancel"
                            </Button>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
    .into_any()
}

/// The line a forgotten memory leaves for five seconds, with its Undo.
#[component]
fn UndoLine(pending: PendingForget, on_undo: Callback<String>) -> impl IntoView {
    let key = pending.key.clone();
    view! {
        <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] my-1.5 flex items-center gap-3 rounded-lg py-1.5 ps-3 pe-1.5">
            <p class="text-muted-foreground min-w-0 flex-1 truncate text-xs">{pending.label}</p>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=move |_: MouseEvent| on_undo.run(key.clone())
                attr:data-undo=pending.key
                class="relative shrink-0 overflow-hidden"
            >
                <RotateCcwIcon />
                "Undo"
                <span aria-hidden="true" class=UNDO_BAR></span>
            </Button>
        </div>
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
