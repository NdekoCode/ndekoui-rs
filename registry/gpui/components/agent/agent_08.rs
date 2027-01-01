use std::cmp::Ordering;
use std::collections::HashSet;
use std::sync::OnceLock;

use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    CheckIcon, EraserIcon, FileTextIcon, HistoryIcon, MessageCircleIcon, PencilIcon, PinIcon,
    PinOffIcon, RotateCcwIcon, SearchIcon, TrashIcon, XIcon,
};
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::{control, html};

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
use crate::components::ui::timer_ring::{TimerRing, TimerRingSize};
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::focus_later::focus_later;
use super::parts::relative_time::RelativeTime;

pub struct Agent08 {
    key: Key,
}

component!(Agent08);
ndekoui_gpui::default_new!(Agent08);

#[allow(dead_code)]
impl Agent08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let variant = use_signal(window, cx, || MemoryVariant::Full);
        let message = use_signal(window, cx, String::new);
        let round = use_signal(window, cx, || 0_u32);
        let session = use_session(window, cx, session_config());
        let kept = use_kept_height(window, cx);
        let state = session.state();
        let shown = with_recalls(&state.memories, &state.run.calls);
        let pressed_pin_id = pressed_pin_of(session.pressed());
        let spoken = spoken_unless(session.is_autoplaying(), &state.note).to_string();
        let chosen = variant();
        let rounds = [round()];
        let edit = {
            let message = message.clone();
            let session = session.clone();
            move |(memory_id, text): (&'static str, String)| {
                session.act(MemoryAction::Edit { memory_id, text });
                message.set("Memory saved".to_string());
            }
        };
        let change_pin = {
            let message = message.clone();
            let session = session.clone();
            move |(memory_id, is_pinned): (&'static str, bool)| {
                session.act(MemoryAction::Pin {
                    memory_id,
                    is_pinned,
                });
                message.set(pin_message_of(is_pinned).to_string());
            }
        };
        let forget = {
            let message = message.clone();
            let session = session.clone();
            move |memory_ids: Vec<&'static str>| {
                let word = count_of(memory_ids.len(), "memory", Some("memories"));
                session.act(MemoryAction::Forget(memory_ids));
                message.set(format!("Forgot {word} for good"));
            }
        };
        let start_over = {
            let message = message.clone();
            let session = session.clone();
            move |_: ClickEvent| {
                message.set("Every memory is back".to_string());
                round.with_mut(|current| *current += 1);
                session.restart();
            }
        };
        let change_variant = move |value: String| variant.set(variant_of(&value));
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(50.5))
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_3(),
            ]))
            .child(
                Segments::new()
                    .look(Look::new().w_40().self_end())
                    .value(chosen.value())
                    .segments(variants())
                    .on_value_change(change_variant)
                    .label("Variant"),
            )
            .child(ClockGate::new().is_active(session.is_in_view()).children(
                rounds.into_iter().map(|shown_round| {
                    AgentMemory::new(shown.clone(), chosen)
                        .key(shown_round.to_string())
                        .on_edit(edit)
                        .on_pin_change(change_pin)
                        .on_forget(forget)
                        .when_some(pressed_pin_id, |parent, pressed_pin_id| {
                            parent.pressed_pin_id(pressed_pin_id)
                        })
                }),
            ))
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(start_over)
                            .child(RotateCcwIcon::new())
                            .child("Start over"),
                    ),
            )
            .child(LiveRegion::new().message(message()))
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

const UNDO_MS: u64 = 5000;

const UNDO_SECONDS: f64 = UNDO_MS as f64 / 1000.0;

const HOUR_MS: f64 = 60.0 * 60.0 * 1000.0;

const DAY_MS: f64 = 24.0 * HOUR_MS;

const RECENT_MS: f64 = 7.0 * DAY_MS;

const COMPACT_LIMIT: usize = 5;

const LOOP_AFTER_MS: f64 = 3400.0;

const SAVED_ID: &str = "credit-on-invoice";

const SAVED_TEXT: &str = "Brightmoor settles a credit on the next invoice, never as a refund.";

fn used_flash_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.0))
        .pointer_events_none()
        .absolute()
        .left_0()
        .right_0()
        .top_0p5()
        .bottom_0p5()
        .z(-10)
        .rounded(theme().radius_lg)
        .transition(Moves::COLORS, 1600, Curve::Linear)
        .starting(|look| look.bg(theme().primary.opacity(0.09)))
}

fn source_trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_neg_1()
        .flex()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_1()
        .py_0p5()
        .text_xs()
        .line_height(rems(1.0))
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_3p5().flex_shrink_0())
}

fn section_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .container()
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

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

fn source_glyph_of(kind: SourceKind) -> AnyElement {
    match kind {
        SourceKind::Conversation => MessageCircleIcon::new().into_any_element(),
        SourceKind::File => FileTextIcon::new().into_any_element(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MemorySource {
    id: &'static str,
    kind: SourceKind,
    title: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct AgentMemoryItem {
    id: &'static str,
    text: String,
    scope: MemoryScope,
    source: MemorySource,
    is_pinned: bool,
    last_used_at: f64,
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

#[derive(Clone, Debug, PartialEq)]
struct PendingForget {
    key: String,
    memory_ids: Vec<&'static str>,
    anchor_id: &'static str,
    label: String,
}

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

#[derive(Clone)]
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

fn piece_view(piece: TextPiece) -> AnyElement {
    if piece.is_match {
        return div()
            .look(
                Look::new()
                    .bg(theme().warning.opacity(0.25))
                    .text_color(theme().foreground)
                    .rounded(px(3.0))
                    .px_px(),
            )
            .child(piece.text.clone())
            .into_any_element();
    }
    div()
        .look(Look::new())
        .child(piece.text.clone())
        .into_any_element()
}

fn marked_view(text: &str, query: &str) -> Roots {
    let pieces = pieces_of(text, query);
    Roots::new().children(pieces.into_iter().map(|piece| piece_view(piece)))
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

fn pin_glyph_of(is_pinned: bool) -> AnyElement {
    if is_pinned {
        return PinOffIcon::new().into_any_element();
    }
    PinIcon::new().into_any_element()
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
        return format!("“{trimmed}…”");
    }
    format!("“{text}”")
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
        return format!("No memory mentions “{trimmed}”");
    }
    "Nothing remembered yet".to_string()
}

fn is_save_key(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    let has_command_key = modifiers.platform || modifiers.control;
    let is_enter = html::key_of(&event) == WebKey::Enter;
    is_enter && has_command_key
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

fn action_name_of(memory_id: &str, action: &str) -> String {
    format!("memory-action={memory_id}-{action}")
}

fn memory_selector_of(memory_id: &str, action: &str) -> String {
    let name = action_name_of(memory_id, action);
    format!("[data-{name}]")
}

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

fn memory_row_of(memory: AgentMemoryItem, handles: &ListHandles) -> AnyElement {
    let source_count = from_source(handles.memories, memory.source.id).len();
    let used_key = used_key_of(&memory);
    let shows_use = !handles.quiet_use_keys.contains(&used_key);
    let is_editing = handles.editing_id == Some(memory.id);
    let is_confirming_source = handles.confirming_id == Some(memory.id);
    let is_pin_pressed = handles.pressed_pin_id == Some(memory.id);
    MemoryRow::new(memory)
        .query(handles.query.to_string())
        .source_count(source_count)
        .is_editing(is_editing)
        .is_confirming_source(is_confirming_source)
        .shows_use(shows_use)
        .is_pin_pressed(is_pin_pressed)
        .on_start_edit({
            let callback = handles.on_start_edit.clone();
            move |event| callback.call(event)
        })
        .on_end_edit({
            let callback = handles.on_end_edit.clone();
            move |event| callback.call(event)
        })
        .on_pin({
            let callback = handles.on_pin.clone();
            move |event| callback.call(event)
        })
        .on_forget({
            let callback = handles.on_forget_one.clone();
            move |event| callback.call(event)
        })
        .on_ask_forget_source({
            let callback = handles.on_ask_forget_source.clone();
            move |event| callback.call(event)
        })
        .on_cancel_forget_source({
            let callback = handles.on_cancel_forget_source.clone();
            move |event| callback.call(event)
        })
        .on_forget_source({
            let callback = handles.on_forget_source.clone();
            move |event| callback.call(event)
        })
        .into_any_element()
}

fn entry_view(entry: ListEntry, handles: &ListHandles) -> AnyElement {
    match entry {
        ListEntry::Heading { label, .. } => div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .px_2()
                    .pt_2()
                    .pb_0p5()
                    .text_xs()
                    .line_height(rems(1.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .data("aria-hidden", true)
            .child(label)
            .into_any_element(),
        ListEntry::Undo(pending) => UndoLine::new(pending)
            .on_undo({
                let callback = handles.on_undo.clone();
                move |event| callback.call(event)
            })
            .into_any_element(),
        ListEntry::Memory(memory) => memory_row_of(*memory, handles),
    }
}

struct AgentMemory {
    key: Key,
    memories: Vec<AgentMemoryItem>,
    variant: MemoryVariant,
    on_edit: EventHandler<(&'static str, String)>,
    on_pin_change: EventHandler<(&'static str, bool)>,
    on_forget: EventHandler<Vec<&'static str>>,
    pressed_pin_id: Option<&'static str>,
}

component!(AgentMemory);

impl AgentMemory {
    #[track_caller]
    pub fn new(memories: Vec<AgentMemoryItem>, variant: MemoryVariant) -> Self {
        Self {
            key: Key::here(),
            memories,
            variant,
            on_edit: Callback::new(|_| {}),
            on_pin_change: Callback::new(|_| {}),
            on_forget: Callback::new(|_| {}),
            pressed_pin_id: None,
        }
    }

    pub fn on_edit(mut self, on_edit: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_pin_change(mut self, on_pin_change: impl Fn((&'static str, bool)) + 'static) -> Self {
        self.on_pin_change = Callback::new(on_pin_change);
        self
    }

    pub fn on_forget(mut self, on_forget: impl Fn(Vec<&'static str>) + 'static) -> Self {
        self.on_forget = Callback::new(on_forget);
        self
    }

    pub fn pressed_pin_id(mut self, pressed_pin_id: &'static str) -> Self {
        self.pressed_pin_id = Some(pressed_pin_id);
        self
    }
}

impl RenderOnce for AgentMemory {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            memories,
            variant,
            on_edit,
            on_pin_change,
            on_forget,
            pressed_pin_id,
            ..
        } = self;

        let query = use_signal(window, cx, String::new);
        let scopes = use_signal(window, cx, || SCOPES.to_vec());
        let editing_id = use_signal(window, cx, || None::<&'static str>);
        let confirming_id = use_signal(window, cx, || None::<&'static str>);
        let pending = use_signal(window, cx, Vec::<PendingForget>::new);
        let quiet_use_keys = use_hook(window, cx, || used_keys_of(&memories));
        let undone_keys = use_hook(window, cx, || CopyValue::new(HashSet::<String>::new()));
        let search_id = use_id(window, cx);
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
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
        let empty = use_presence(window, cx, shows_empty, row_motion);
        let slide = use_layout_slide(window, cx);
        slide.follow(&order, &spring, reduce);
        let list = use_presence_list(window, cx, &entries, ListEntry::key, PresenceMode::Sync);
        let rows = list.rows();
        let commit = {
            let pending = pending.clone();
            let undone_keys = undone_keys.clone();
            move |forget: PendingForget| {
                let was_undone = undone_keys.read().contains(&forget.key);
                if was_undone {
                    return;
                }
                pending
                    .write()
                    .retain(|candidate| candidate.key != forget.key);
                on_forget.call(forget.memory_ids);
            }
        };
        let hold_forget = {
            let confirming_id = confirming_id.clone();
            let pending = pending.clone();
            move |forget: PendingForget| {
                let selector = format!("[data-undo=\"{}\"]", forget.key);
                pending.write().push(forget.clone());
                confirming_id.set(None);
                focus_later(selector);
                timeouts.schedule(
                    {
                        let commit = commit.clone();
                        move || commit(forget)
                    },
                    UNDO_MS,
                );
            }
        };
        let forget_one = {
            let hold_forget = hold_forget.clone();
            move |memory: AgentMemoryItem| {
                let key = format!("one-{}-{}", memory.id, now_ms());
                let label = format!("Forgot {}", quote_of(&memory.text));
                hold_forget(PendingForget {
                    key,
                    memory_ids: vec![memory.id],
                    anchor_id: memory.id,
                    label,
                });
            }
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
        let ask_forget_source = {
            let confirming_id = confirming_id.clone();
            move |memory_id: &'static str| {
                confirming_id.set(Some(memory_id));
                let selector = memory_selector_of(memory_id, "confirm");
                focus_later(selector);
            }
        };
        let cancel_forget_source = {
            let confirming_id = confirming_id.clone();
            move |memory_id: &'static str| {
                confirming_id.set(None);
                let selector = memory_selector_of(memory_id, "source");
                focus_later(selector);
            }
        };
        let start_edit = {
            let confirming_id = confirming_id.clone();
            let editing_id = editing_id.clone();
            move |memory_id: &'static str| {
                editing_id.set(Some(memory_id));
                confirming_id.set(None);
            }
        };
        let end_edit = {
            let editing_id = editing_id.clone();
            move |(memory_id, text): (&'static str, Option<String>)| {
                editing_id.set(None);
                if let Some(text) = text {
                    on_edit.call((memory_id, text));
                }
                let selector = memory_selector_of(memory_id, "edit");
                focus_later(selector);
            }
        };
        let pin = move |(memory_id, is_pinned): (&'static str, bool)| {
            on_pin_change.call((memory_id, is_pinned));
            let selector = memory_selector_of(memory_id, "pin");
            focus_later(selector);
        };
        let clear_search = {
            let query = query.clone();
            let scopes = scopes.clone();
            move |_: ClickEvent| {
                query.set(String::new());
                scopes.set(SCOPES.to_vec());
            }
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
        div()
            .look(section_look())
            .role(Role::Region)
            .aria_label("What Writer remembers")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Memory"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(MotionNumber::new().value(total as f64))
                            .child(format!(" {noun}")),
                    ),
            )
            .when(!is_compact, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            div()
                                .look(Look::new().relative())
                                .child(
                                    html::label()
                                        .look(Look::new().sr_only())
                                        .r#for(search_id.clone())
                                        .child("Search the memories"),
                                )
                                .child(
                                    SearchIcon::new().look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .pointer_events_none()
                                            .absolute()
                                            .left_2p5()
                                            .top_1_2()
                                            .size_4()
                                            .translate_y(relative(-0.5)),
                                    ),
                                )
                                .child(
                                    Input::new()
                                        .look(Look::new().pl_8().pr_8())
                                        .id(search_id.clone())
                                        .value(searched.clone())
                                        .on_value_change({
                                            let query = query.clone();
                                            move |text: String| query.set(text)
                                        })
                                        .r#type("search")
                                        .placeholder("Search what it remembers"),
                                )
                                .when(has_query, |parent| {
                                    parent.child(
                                        Button::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .absolute()
                                                    .right_0p5()
                                                    .top_1_2()
                                                    .size_7()
                                                    .translate_y(relative(-0.5)),
                                            )
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label("Clear the search")
                                            .on_click(move |_: ClickEvent| query.set(String::new()))
                                            .child(XIcon::new()),
                                    )
                                }),
                        )
                        .child(
                            ToggleGroup::new()
                                .look(Look::new().gap_1())
                                .multiple(true)
                                .aria_label("Scopes")
                                .value(scope_values)
                                .on_value_change(change_scopes)
                                .size(ToggleSize::Sm)
                                .children(scope_items.into_iter().map(|(value, label, count)| {
                                    ToggleGroupItem::new()
                                        .key(value)
                                        .look(
                                            Look::new()
                                                .rounded_full()
                                                .px_3()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .value(value)
                                        .variant(ToggleVariant::Outline)
                                        .child(label)
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .tabular(),
                                                )
                                                .child(MotionNumber::new().value(count)),
                                        )
                                })),
                        ),
                )
            })
            .child(
                div()
                    .look(Look::new().mx_neg_2().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Memories")
                    .children(rows.into_iter().map(|row| {
                        EntryRow::new(row.presence, row_motion)
                            .key(row.key.clone())
                            .child(entry_view(row.item, &handles))
                    })),
            )
            .when(empty.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), empty.look()]))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.03))
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_3()
                                        .rounded(theme().radius_lg)
                                        .px_4()
                                        .py_6()
                                        .text_center()
                                        .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child(empty_line),
                                )
                                .when(!is_compact, |parent| {
                                    parent.child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .on_click(clear_search)
                                            .child("Show every memory"),
                                    )
                                }),
                        )
                        .carried(empty),
                )
            })
    }
}

struct EntryRow {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Vec<AnyElement>,
}

component!(EntryRow);

impl EntryRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            children: Vec::new(),
        }
    }
}

impl ParentElement for EntryRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for EntryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .children(children)
            .carried(presence)
    }
}

struct WhyUsed {
    key: Key,
    call: ToolCall,
}

component!(WhyUsed);

impl WhyUsed {
    #[track_caller]
    pub fn new(call: ToolCall) -> Self {
        Self {
            key: Key::here(),
            call,
        }
    }
}

impl RenderOnce for WhyUsed {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { call, .. } = self;

        let query = query_of(&call);
        let has_query = !query.is_empty();
        let started_at = call.started_at.unwrap_or(0.0);
        let look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
            Look::new().text_color(theme().muted_foreground),
        ]);
        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(look)
                    .aria_label("Why was this used?")
                    .child(HistoryIcon::new()),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().flex().w_72().flex_col().gap_2().p_3())
                    .align(Align::End)
                    .child(
                        PopoverTitle::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child("Used while answering"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .balance(),
                            )
                            .child(call.label.clone()),
                    )
                    .when(has_query, |parent| {
                        parent.child(
                            html::inline()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                )
                                .child(format!("Memory was searched for “{query}”, "))
                                .child(RelativeTime::new().at(started_at)),
                        )
                    }),
            )
    }
}

struct MemoryRow {
    key: Key,
    memory: AgentMemoryItem,
    query: String,
    source_count: usize,
    is_editing: bool,
    is_confirming_source: bool,
    shows_use: bool,
    is_pin_pressed: bool,
    on_start_edit: EventHandler<&'static str>,
    on_end_edit: EventHandler<(&'static str, Option<String>)>,
    on_pin: EventHandler<(&'static str, bool)>,
    on_forget: EventHandler<AgentMemoryItem>,
    on_ask_forget_source: EventHandler<&'static str>,
    on_cancel_forget_source: EventHandler<&'static str>,
    on_forget_source: EventHandler<AgentMemoryItem>,
}

component!(MemoryRow);

impl MemoryRow {
    #[track_caller]
    pub fn new(memory: AgentMemoryItem) -> Self {
        Self {
            key: Key::here(),
            memory,
            query: String::new(),
            source_count: 0,
            is_editing: false,
            is_confirming_source: false,
            shows_use: false,
            is_pin_pressed: false,
            on_start_edit: Callback::new(|_| {}),
            on_end_edit: Callback::new(|_| {}),
            on_pin: Callback::new(|_| {}),
            on_forget: Callback::new(|_| {}),
            on_ask_forget_source: Callback::new(|_| {}),
            on_cancel_forget_source: Callback::new(|_| {}),
            on_forget_source: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn source_count(mut self, source_count: usize) -> Self {
        self.source_count = source_count;
        self
    }

    pub fn is_editing(mut self, is_editing: bool) -> Self {
        self.is_editing = is_editing;
        self
    }

    pub fn is_confirming_source(mut self, is_confirming_source: bool) -> Self {
        self.is_confirming_source = is_confirming_source;
        self
    }

    pub fn shows_use(mut self, shows_use: bool) -> Self {
        self.shows_use = shows_use;
        self
    }

    pub fn is_pin_pressed(mut self, is_pin_pressed: bool) -> Self {
        self.is_pin_pressed = is_pin_pressed;
        self
    }

    pub fn on_start_edit(mut self, on_start_edit: impl Fn(&'static str) + 'static) -> Self {
        self.on_start_edit = Callback::new(on_start_edit);
        self
    }

    pub fn on_end_edit(
        mut self,
        on_end_edit: impl Fn((&'static str, Option<String>)) + 'static,
    ) -> Self {
        self.on_end_edit = Callback::new(on_end_edit);
        self
    }

    pub fn on_pin(mut self, on_pin: impl Fn((&'static str, bool)) + 'static) -> Self {
        self.on_pin = Callback::new(on_pin);
        self
    }

    pub fn on_forget(mut self, on_forget: impl Fn(AgentMemoryItem) + 'static) -> Self {
        self.on_forget = Callback::new(on_forget);
        self
    }

    pub fn on_ask_forget_source(
        mut self,
        on_ask_forget_source: impl Fn(&'static str) + 'static,
    ) -> Self {
        self.on_ask_forget_source = Callback::new(on_ask_forget_source);
        self
    }

    pub fn on_cancel_forget_source(
        mut self,
        on_cancel_forget_source: impl Fn(&'static str) + 'static,
    ) -> Self {
        self.on_cancel_forget_source = Callback::new(on_cancel_forget_source);
        self
    }

    pub fn on_forget_source(
        mut self,
        on_forget_source: impl Fn(AgentMemoryItem) + 'static,
    ) -> Self {
        self.on_forget_source = Callback::new(on_forget_source);
        self
    }
}

impl RenderOnce for MemoryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            memory,
            query,
            source_count,
            is_editing,
            is_confirming_source,
            shows_use,
            is_pin_pressed,
            on_start_edit,
            on_end_edit,
            on_pin,
            on_forget,
            on_ask_forget_source,
            on_cancel_forget_source,
            on_forget_source,
            ..
        } = self;

        let first_text = memory.text.clone();
        let draft = use_signal(window, cx, move || first_text);
        let field_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let confirm = use_presence(window, cx, is_confirming_source, row_motion);
        let used_keys = [used_key_of(&memory)];
        let source_word = count_of(source_count, "memory", Some("memories"));
        let text = draft();
        let is_blank = text.trim().is_empty();
        let memory_id = memory.id;
        let is_pinned = memory.is_pinned;
        let source = memory.source;
        let source_label = format!("Source: {}, more actions", source.title);
        let shown_text = memory.text.clone();
        let start_edit = {
            let draft = draft.clone();
            let memory_id = memory_id;
            move |_: ClickEvent| {
                draft.set(shown_text.clone());
                on_start_edit.call(memory_id);
            }
        };
        let save = {
            let draft = draft.clone();
            let is_blank = is_blank.clone();
            let memory_id = memory_id;
            let on_end_edit = on_end_edit.clone();
            move || {
                if is_blank {
                    return;
                }
                let trimmed = draft.peek().trim().to_string();
                on_end_edit.call((memory_id, Some(trimmed)));
            }
        };
        let cancel = {
            let memory_id = memory_id;
            move || on_end_edit.call((memory_id, None))
        };
        let field_keys = {
            let cancel = cancel.clone();
            let save = save.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) == WebKey::Escape {
                    prevent_default();
                    cancel();
                    return;
                }
                if is_save_key(&event) {
                    prevent_default();
                    save();
                }
            }
        };
        let pin_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_pin_pressed),
        ]);
        let pinned_memory = memory.clone();
        let source_memory = memory.clone();
        let used_by = memory.used_by.clone();
        html::tag()
            .look(Look::new().relative().px_2().py_2p5())
            .when(shows_use, |parent| {
                parent.children(used_keys.into_iter().map(|used_key| {
                    div()
                        .id(used_key)
                        .look(used_flash_look())
                        .data("aria-hidden", true)
                }))
            })
            .when(is_pinned, |parent| {
                parent.child(div().look(Look::new().sr_only()).child("Pinned. "))
            })
            .map(|parent| {
                if is_editing {
                    return parent.child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                html::label()
                                    .look(Look::new().sr_only())
                                    .r#for(field_id.clone())
                                    .child("Edit the memory"),
                            )
                            .child(
                                Textarea::new()
                                    .look(Look::new().min_h(rems(3.5)))
                                    .id(field_id.clone())
                                    .value(text.clone())
                                    .on_value_change(move |next: String| draft.set(next))
                                    .on_key_down(field_keys)
                                    .on_mounted(focus_mounted)
                                    .aria_invalid(is_blank),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_: ClickEvent| save())
                                            .disabled(is_blank)
                                            .focusable_when_disabled(true)
                                            .child(CheckIcon::new())
                                            .child("Save"),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_: ClickEvent| cancel())
                                            .child("Cancel"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .ml_auto()
                                                    .hidden()
                                                    .items_center()
                                                    .gap_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .at_container(px(384.0), |look| look.flex()),
                                            )
                                            .child(Kbd::new().child("Ctrl"))
                                            .child(Kbd::new().child("Enter"))
                                            .child(" saves"),
                                    ),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                        .child("")
                        .children(marked_view(&memory.text, &query)),
                )
            })
            .child(
                div()
                    .look(Look::new().mt_1().flex().items_center().gap_2())
                    .child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(source_trigger_look())
                                    .aria_label(source_label)
                                    .data(action_name_of(memory_id, "source"), true)
                                    .child(source_glyph_of(source.kind))
                                    .child(
                                        div()
                                            .look(Look::new().truncate())
                                            .child("")
                                            .children(marked_view(source.title, &query)),
                                    ),
                            )
                            .child(
                                DropdownMenuContent::new().align(Align::Start).child(
                                    DropdownMenuItem::new()
                                        .variant(DropdownMenuItemVariant::Destructive)
                                        .on_click({
                                            let memory_id = memory_id;
                                            move |_: ClickEvent| {
                                                on_ask_forget_source.call(memory_id)
                                            }
                                        })
                                        .child(EraserIcon::new())
                                        .child("Forget everything from this source"),
                                ),
                            ),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("used ")
                            .child(RelativeTime::new().at(memory.last_used_at)),
                    )
                    .when(!is_editing, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().ml_auto().flex().flex_shrink_0().items_center())
                                .when_some(used_by, |parent, call| parent.child(WhyUsed::new(call)))
                                .child(
                                    Button::new()
                                        .look(pin_look)
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label(pin_label_of(is_pinned))
                                        .on_click({
                                            let is_pinned = is_pinned.clone();
                                            let memory_id = memory_id;
                                            move |_: ClickEvent| {
                                                on_pin.call((memory_id, !is_pinned))
                                            }
                                        })
                                        .data(action_name_of(memory_id, "pin"), true)
                                        .child(
                                            Swap::new()
                                                .swap_key(is_pinned.to_string())
                                                .content(move || pin_glyph_of(is_pinned)),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Edit this memory")
                                        .on_click(start_edit)
                                        .data(action_name_of(memory_id, "edit"), true)
                                        .child(PencilIcon::new()),
                                )
                                .child(
                                    Button::new()
                                        .look(
                                            Look::new().text_color(theme().muted_foreground).hover(
                                                |look| look.text_color(theme().destructive_ink),
                                            ),
                                        )
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Forget this memory")
                                        .on_click(move |_: ClickEvent| {
                                            on_forget.call(pinned_memory.clone())
                                        })
                                        .data(action_name_of(memory_id, "forget"), true)
                                        .child(TrashIcon::new()),
                                ),
                        )
                    }),
            )
            .when(confirm.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), confirm.look()]))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().destructive.opacity(0.06))
                                        .mt_2()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_x_3()
                                        .gap_y_2()
                                        .rounded(theme().radius_lg)
                                        .px_3()
                                        .py_2(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .min_w_0()
                                                .flex_1()
                                                .text_xs()
                                                .line_height(rems(1.25)),
                                        )
                                        .child(format!(
                                            "Forget all {source_word} from {}?",
                                            source.title
                                        )),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().items_center().gap_1p5())
                                        .child(
                                            Button::new()
                                                .r#type("button")
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Destructive)
                                                .data(action_name_of(memory_id, "confirm"), true)
                                                .on_click(move |_: ClickEvent| {
                                                    on_forget_source.call(source_memory.clone())
                                                })
                                                .child(format!("Forget {source_word}")),
                                        )
                                        .child(
                                            Button::new()
                                                .r#type("button")
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(move |_: ClickEvent| {
                                                    on_cancel_forget_source.call(memory_id)
                                                })
                                                .child("Cancel"),
                                        ),
                                ),
                        )
                        .carried(confirm),
                )
            })
    }
}

struct UndoLine {
    key: Key,
    pending: PendingForget,
    on_undo: EventHandler<String>,
}

component!(UndoLine);

impl UndoLine {
    #[track_caller]
    pub fn new(pending: PendingForget) -> Self {
        Self {
            key: Key::here(),
            pending,
            on_undo: Callback::new(|_| {}),
        }
    }

    pub fn on_undo(mut self, on_undo: impl Fn(String) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }
}

impl RenderOnce for UndoLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            pending, on_undo, ..
        } = self;

        let key = pending.key.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .my_1p5()
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .py_1p5()
                    .pl_3()
                    .pr_1p5()
                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(pending.label.clone()),
            )
            .child(
                Button::new()
                    .look(Look::new().flex_shrink_0())
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(move |_: ClickEvent| on_undo.call(key.clone()))
                    .data("undo", true)
                    .data(format!("undo={}", pending.key.clone()), true)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .size_5()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center(),
                            )
                            .child(
                                TimerRing::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .size(TimerRingSize::Around)
                                    .share(0.0)
                                    .from(1.0)
                                    .seconds(UNDO_SECONDS),
                            )
                            .child(RotateCcwIcon::new().look(Look::new().size_2p5())),
                    )
                    .child("Undo"),
            )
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

fn reducer(state: &MemoryState, action: &MemoryAction) -> MemoryState {
    apply_at(state, action, now_ms())
}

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
