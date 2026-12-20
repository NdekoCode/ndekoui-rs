use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{
    ArrowDownIcon, ArrowUpIcon, EllipsisIcon, GripVerticalIcon, ListChecksIcon, PencilIcon,
    PlayIcon, TrashIcon, XIcon,
};
use ndekoui_leptos::motion::{
    BothNodes, CubicBezier, DragArea, DragAxis, DragDirection, DragElastic, DragLimits,
    DragOptions, LayoutSlide, PanInfo, Point, ReorderKeyAction, ReorderKeyPress, Transition,
    TravelGroup, reorder_key_action, use_drag, use_layout_slide, use_travel, use_travel_group,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::visibility::use_document_visible;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::use_autosize::{is_send_key, use_autosize};
use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::words::{noun_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::textarea::Textarea;

const WORD_MS: u64 = 85;

const END_PAUSE_MS: u64 = 650;

const STICK_DISTANCE: i32 = 48;

/// The piece plays itself: once the queue is empty it waits this long and
/// starts again.
const LOOP_AFTER_MS: f64 = 2800.0;

/// The piece opens with the first sentence of the answer written, so it
/// reads before anything plays.
const SEED_WORDS: usize = 16;

const MAX_FIELD_HEIGHT: f64 = 120.0;

const DRAG_ELASTIC: f64 = 0.08;

/// motion's transition for a `layoutId` change when the element names
/// none: the bubble flies in from its card with it.
const BUBBLE_TRAVEL: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

/// The bubble settles once its flight is over, as `onLayoutAnimationComplete`
/// calls it.
const LANDING_DELAY_MS: u64 = 450;

/// The bubble lands: `scale: [1.04, 1]` over 0.32 seconds.
const LANDING_KEYFRAMES: &str = r#"[{"transform":"scale(1.04)","easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"transform":"scale(1)"}]"#;

const LANDING_OPTIONS: &str = r#"{"duration":320}"#;

/// A dragged card lifts a little, as `whileDrag`.
const LIFTED: &str = "scale(1.02)";

const AT_REST: &str = "none";

/// The lift settles back with the card's spring.
const LIFT_SETTLE: &str = "transform 0.3s cubic-bezier(0.23, 1, 0.32, 1)";

/// The list runs down the page, where the writing direction turns no
/// arrow round.
const IS_RIGHT_TO_LEFT: bool = false;

const FIRST_PROMPT: &str = "Compare the shipping terms of Brightmoor and Ostrava";

const REFUNDS_PROMPT: &str = "Also compare the refund policies";

const FINANCE_PROMPT: &str = "Then draft a short note for finance";

const FIRST_ANSWER: &str = "Brightmoor ships within 3 working days and charges a flat $18 per order, free above $500. Ostrava takes 5 to 7 days, bills freight by weight and only covers damage when the box is opened in front of the driver. For your usual orders Brightmoor is faster and about $40 cheaper a month.";

const REFUNDS_ANSWER: &str = "Brightmoor refunds within 30 days and pays the return shipping when the item is faulty. Ostrava gives store credit only, within 14 days, and keeps a 10% restocking fee.";

const FINANCE_ANSWER: &str = "Here is a note you can send: We compared Brightmoor and Ostrava on shipping and refunds. Brightmoor is faster, cheaper for our order sizes and refunds in cash, so we suggest moving the October orders there.";

const CARD: &str = "bg-card hairline-ring ring-border relative flex items-center gap-1 rounded-lg py-1 ps-1 pe-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const GRIP: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground grid size-7 shrink-0 cursor-grab touch-none place-items-center rounded-md active:cursor-grabbing";

const EDIT_FIELD: &str = "focus-visible:ring-ring/25 bg-foreground/[0.04] h-7 min-w-0 flex-1 rounded-md px-2 text-[13px] outline-none focus-visible:ring-[3px]";

const TEXT_BUTTON: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 h-7 min-w-0 flex-1 cursor-text truncate rounded-md px-2 text-start text-[13px] outline-none focus-visible:ring-[3px]";

const BUBBLE: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] ms-auto max-w-[85%] rounded-2xl rounded-ee-md px-3 py-2 text-[13px] leading-5";

const ANSWER_TEXT: &str = "text-[13px] leading-6 text-pretty";

const WORD: &str = "transition-opacity duration-300 starting:opacity-0";

const CURSOR: &str = "bg-primary inline-block h-3.5 w-1.5 rounded-[2px] align-[-2px]";

const COMPOSER: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] has-[textarea:focus]:ring-ring/25 flex items-end gap-1.5 rounded-lg p-1.5 has-[textarea:focus]:ring-[3px]";

const FIELD: &str = "max-h-none min-h-8 border-0 bg-transparent px-1.5 py-1.5 shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent";

#[derive(Clone, Debug, PartialEq, Eq)]
struct QueuedPrompt {
    id: String,
    text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    User,
    Assistant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MessageStatus {
    Streaming,
    Done,
    Stopped,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Message {
    id: String,
    role: Role,
    text: String,
    status: MessageStatus,
    /// The prompt waited in the queue: its bubble flies in from its card
    /// and settles where it lands.
    came_from_queue: bool,
    /// Words already written when the answer first shows.
    starts_at: usize,
}

/// What the key next to the field shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyGlyph {
    Send,
    Stop,
}

fn queued(id: &str, text: &str) -> QueuedPrompt {
    QueuedPrompt {
        id: id.to_string(),
        text: text.to_string(),
    }
}

fn seed_queue() -> Vec<QueuedPrompt> {
    vec![
        queued("refunds", REFUNDS_PROMPT),
        queued("finance", FINANCE_PROMPT),
    ]
}

fn seed_messages() -> Vec<Message> {
    let prompt = Message {
        id: String::from("first"),
        role: Role::User,
        text: FIRST_PROMPT.to_string(),
        status: MessageStatus::Done,
        came_from_queue: false,
        starts_at: 0,
    };
    let answer = Message {
        id: String::from("first-answer"),
        role: Role::Assistant,
        text: FIRST_ANSWER.to_string(),
        status: MessageStatus::Streaming,
        came_from_queue: false,
        starts_at: SEED_WORDS,
    };
    vec![prompt, answer]
}

fn answer_for(prompt: &str) -> String {
    match prompt {
        FIRST_PROMPT => FIRST_ANSWER.to_string(),
        REFUNDS_PROMPT => REFUNDS_ANSWER.to_string(),
        FINANCE_PROMPT => FINANCE_ANSWER.to_string(),
        _ => format!(
            "Looked into “{prompt}”. The two vendors differ less here: both answer within a day and both keep the details in their terms page, which I linked in the notes."
        ),
    }
}

fn prompt_messages_of(item: &QueuedPrompt, came_from_queue: bool) -> Vec<Message> {
    let prompt = Message {
        id: item.id.clone(),
        role: Role::User,
        text: item.text.clone(),
        status: MessageStatus::Done,
        came_from_queue,
        starts_at: 0,
    };
    let answer = Message {
        id: format!("{}-answer", item.id),
        role: Role::Assistant,
        text: answer_for(&item.text),
        status: MessageStatus::Streaming,
        came_from_queue: false,
        starts_at: 0,
    };
    vec![prompt, answer]
}

/// The streaming answer ended with `status`, cut to `shown_text` when
/// given.
fn finished_one(message: &Message, status: MessageStatus, shown_text: Option<&str>) -> Message {
    let is_streaming = message.status == MessageStatus::Streaming;
    if !is_streaming {
        return message.clone();
    }
    let full_text = message.text.as_str();
    let text = shown_text.unwrap_or(full_text);
    Message {
        status,
        text: text.to_string(),
        ..message.clone()
    }
}

fn finished_of(
    messages: &[Message],
    status: MessageStatus,
    shown_text: Option<&str>,
) -> Vec<Message> {
    let finished = messages
        .iter()
        .map(|message| finished_one(message, status, shown_text));
    finished.collect()
}

fn streaming_of(messages: &[Message]) -> Option<Message> {
    let found = messages
        .iter()
        .find(|message| message.status == MessageStatus::Streaming);
    found.cloned()
}

fn status_of(message: Option<&Message>) -> Option<MessageStatus> {
    message.map(|message| message.status)
}

fn message_of(messages: &[Message], id: &str) -> Option<Message> {
    let found = messages.iter().find(|message| message.id == id);
    found.cloned()
}

/// The first `count` words, as the answer showed them.
fn shown_text_of(words: &[String], count: usize) -> String {
    let shown = words.iter().take(count);
    let kept: Vec<&str> = shown.map(String::as_str).collect();
    kept.join(" ")
}

fn word_text_of(words: &[String], index: usize) -> String {
    let word = words.get(index);
    let text = word.map(String::as_str).unwrap_or_default();
    format!("{text} ")
}

fn moved(items: &[QueuedPrompt], from: usize, to: usize) -> Vec<QueuedPrompt> {
    let mut next = items.to_vec();
    let item = next.remove(from);
    next.insert(to, item);
    next
}

fn rest_of(items: &[QueuedPrompt]) -> Vec<QueuedPrompt> {
    let rest = items.iter().skip(1);
    rest.cloned().collect()
}

fn without(items: &[QueuedPrompt], id: &str) -> Vec<QueuedPrompt> {
    let kept = items.iter().filter(|item| item.id != id);
    kept.cloned().collect()
}

fn with_text(items: &mut [QueuedPrompt], id: &str, text: &str) {
    let found = items.iter_mut().find(|item| item.id == id);
    let Some(item) = found else {
        return;
    };
    item.text = text.to_string();
}

fn index_of(items: &[QueuedPrompt], id: &str) -> Option<usize> {
    items.iter().position(|item| item.id == id)
}

/// Where the card stands, from 0.
fn position_of(items: &[QueuedPrompt], id: &str) -> usize {
    let found = index_of(items, id);
    found.unwrap_or_default()
}

fn text_of(items: &[QueuedPrompt], id: &str) -> String {
    let found = items.iter().find(|item| item.id == id);
    let text = found.map(|item| item.text.clone());
    text.unwrap_or_default()
}

/// The prompt the queue sends on its own once the answer is over.
fn continuing_of(first: Option<QueuedPrompt>, is_paused: bool) -> Option<QueuedPrompt> {
    if is_paused {
        return None;
    }
    first
}

fn next_id(counter: StoredValue<usize>) -> String {
    counter.update_value(|count| *count += 1);
    let count = counter.get_value();
    format!("typed-{count}")
}

fn place_word_of(index: usize) -> &'static str {
    if index == 0 {
        return "Next";
    }
    "Then"
}

fn move_step_of(event: &ev::KeyboardEvent) -> isize {
    if !event.alt_key() {
        return 0;
    }
    let key = event.key();
    match key.as_str() {
        "ArrowUp" => -1,
        "ArrowDown" => 1,
        _ => 0,
    }
}

/// Where the card at `index` goes one `step` on, inside the queue.
fn target_of(index: usize, step: isize, count: usize) -> Option<usize> {
    let target = index.checked_add_signed(step)?;
    let is_inside = target < count;
    is_inside.then_some(target)
}

fn lift_of(is_dragging: bool, should_reduce_motion: bool) -> &'static str {
    let is_lifted = is_dragging && !should_reduce_motion;
    if is_lifted {
        return LIFTED;
    }
    AT_REST
}

fn lift_settle_of(has_lifted: bool) -> Option<&'static str> {
    has_lifted.then_some(LIFT_SETTLE)
}

/// A dragged card stays above the others until it is back in its place,
/// as `Reorder.Item` raises it.
fn z_index_of(offset: Point) -> &'static str {
    let is_away = offset != Point { x: 0.0, y: 0.0 };
    if is_away {
        return "1";
    }
    "unset"
}

/// The card the tab key stops on: the one focused last, or the first one
/// while none was, as `Reorder.Group` keeps it.
fn tab_stop_of(items: &[QueuedPrompt], active: Option<&str>) -> Option<String> {
    let is_listed = |id: &&str| index_of(items, id).is_some();
    let focused = active.filter(is_listed);
    let first = items.first().map(|item| item.id.as_str());
    let stop = focused.or(first);
    stop.map(str::to_owned)
}

fn tab_index_of(is_tab_stop: bool) -> &'static str {
    if is_tab_stop {
        return "0";
    }
    "-1"
}

/// The card a key was pressed on.
fn row_of(event: &ev::KeyboardEvent) -> Option<HtmlElement> {
    let target = event.current_target()?;
    target.dyn_into::<HtmlElement>().ok()
}

fn sibling_of(row: &HtmlElement, is_before: bool) -> Option<Element> {
    if is_before {
        return row.previous_element_sibling();
    }
    row.next_element_sibling()
}

/// Carries the focus to the card next to `row` that stands at `target`.
fn focus_neighbour(row: &HtmlElement, index: usize, target: usize) {
    let is_before = target < index;
    let Some(neighbour) = sibling_of(row, is_before) else {
        return;
    };
    let Ok(neighbour) = neighbour.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = neighbour.focus();
}

fn focus_button(button: NodeRef<html::Button>) {
    let Some(button) = button.get_untracked() else {
        return;
    };
    let _ = button.focus();
}

fn delay_of(is_complete: bool) -> u64 {
    if is_complete {
        return END_PAUSE_MS;
    }
    WORD_MS
}

fn has_text_of(text: &str) -> bool {
    !text.trim().is_empty()
}

fn send_label_of(is_answering: bool, has_text: bool) -> &'static str {
    if !is_answering {
        return "Send";
    }
    if has_text {
        return "Add to the queue";
    }
    "Stop the answer"
}

fn key_glyph_of(is_answering: bool, has_text: bool) -> KeyGlyph {
    let is_stop = is_answering && !has_text;
    if is_stop {
        return KeyGlyph::Stop;
    }
    KeyGlyph::Send
}

fn glyph_key_of(glyph: KeyGlyph) -> &'static str {
    match glyph {
        KeyGlyph::Send => "send",
        KeyGlyph::Stop => "stop",
    }
}

fn glyph_view_of(glyph: KeyGlyph) -> AnyView {
    if glyph == KeyGlyph::Stop {
        return view! { <span aria-hidden="true" class="size-2.5 rounded-[2px] bg-current"></span> }
            .into_any();
    }
    view! { <ArrowUpIcon /> }.into_any()
}

fn cursor_class_of(is_active: bool) -> String {
    let mut pulse = "";
    if is_active {
        pulse = "animate-pulse";
    }
    cn(&[CURSOR, pulse])
}

fn placeholder_of(is_answering: bool) -> &'static str {
    if is_answering {
        return "Type the next prompt, it waits in the queue";
    }
    "Message"
}

fn hint_of(is_answering: bool) -> &'static str {
    if is_answering {
        return "Escape stops the answer";
    }
    "Enter sends"
}

fn stop_message_of(queued: usize) -> String {
    if queued == 0 {
        return String::from("Answer stopped");
    }
    let prompts = noun_of(queued, "prompt", None);
    format!("Answer stopped. {queued} {prompts} wait in the queue, Send next releases them")
}

/// One play of `keyframes` on the element, as motion's `animate` of
/// `useAnimate` does it, through the browser's own animations.
fn play_keyframes(element: &HtmlElement, keyframes: &str, options: &str) {
    let Ok(frames) = JSON::parse(keyframes) else {
        return;
    };
    let Ok(timing) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(found) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(animate) = found.dyn_into::<Function>() else {
        return;
    };
    let _ = animate.call2(element, &frames, &timing);
}

/// A queued prompt: its grip drags it, Alt and the arrows move it, a press
/// on its text edits it in place, and its menu moves or removes it.
#[component]
fn QueuedCard(
    item: QueuedPrompt,
    queue: RwSignal<Vec<QueuedPrompt>>,
    group: TravelGroup,
    area: DragArea,
    active: RwSignal<Option<String>>,
    tab_stop: Memo<Option<String>>,
    on_reorder: Callback<(usize, usize)>,
    on_edit: Callback<(String, String)>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let item_id = StoredValue::new(item.id.clone());
    let index_id = item.id.clone();
    let index = Memo::new(move |_| queue.with(|all| position_of(all, &index_id)));
    let count = Memo::new(move |_| queue.with(Vec::len));
    let text_id = item.id.clone();
    let text = Memo::new(move |_| queue.with(|all| text_of(all, &text_id)));
    let place_word = Signal::derive(move || place_word_of(index.get()).to_string());
    let is_first = Signal::derive(move || index.get() == 0);
    let is_last = Signal::derive(move || index.get() + 1 == count.get());
    let is_editing = RwSignal::new(false);
    let draft = RwSignal::new(item.text.clone());
    let has_lifted = RwSignal::new(false);
    let text_button_ref = NodeRef::<html::Button>::new();
    let field_ref = NodeRef::<html::Input>::new();
    let travel_key = format!("prompt-{}", item.id);
    let settle = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let card_group = group.part(&travel_key);
    let travel = use_travel(card_group, settle);
    let lift = Callback::new(move |_: PanInfo| has_lifted.set(true));
    let drag = use_drag(DragOptions {
        limits: DragLimits::Inside(area),
        elastic: DragElastic::Uniform(DRAG_ELASTIC),
        snaps_to_origin: true,
        listens: false,
        on_start: Some(lift),
        reorders: true,
        on_reorder: Some(on_reorder),
        ..DragOptions::new(Some(DragDirection::Y))
    });
    // The field takes the focus once the page has it, as `autoFocus`.
    Effect::new(move |_| {
        let Some(field) = field_ref.get() else {
            return;
        };
        let _ = field.focus();
    });
    let start_edit = move || {
        draft.set(text.get_untracked());
        is_editing.set(true);
    };
    let end_edit = move |should_save: bool| {
        // The field's blur, as it leaves the page, finds the edit over.
        let is_open = is_editing.get_untracked();
        if !is_open {
            return;
        }
        is_editing.set(false);
        let trimmed = draft.with_untracked(|value| value.trim().to_string());
        let can_save = should_save && !trimmed.is_empty();
        if can_save {
            on_edit.run((item_id.get_value(), trimmed));
        }
        request_animation_frame(move || focus_button(text_button_ref));
    };
    let handle_field_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            event.prevent_default();
            end_edit(true);
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            event.stop_propagation();
            end_edit(false);
        }
    };
    let move_from_keys = move |event: ev::KeyboardEvent| {
        let step = move_step_of(&event);
        if step == 0 {
            return;
        }
        event.prevent_default();
        let at = index.get_untracked();
        let length = count.get_untracked();
        let Some(target) = target_of(at, step, length) else {
            return;
        };
        on_reorder.run((at, target));
    };
    let move_by = move |step: isize| {
        let at = index.get_untracked();
        let length = count.get_untracked();
        let Some(target) = target_of(at, step, length) else {
            return;
        };
        on_reorder.run((at, target));
    };
    // Where the card stood when Space grabbed it, for Escape to put it back.
    let grabbed_at = StoredValue::new(None::<usize>);
    // A card moved by its keys leaves the page for a moment: that blur
    // keeps it grabbed.
    let is_moving = StoredValue::new(false);
    let move_row = move |row: HtmlElement, at: usize, target: usize| {
        is_moving.set_value(true);
        on_reorder.run((at, target));
        request_animation_frame(move || {
            let _ = row.focus();
            is_moving.set_value(false);
        });
    };
    let handle_row_key_down = move |event: ev::KeyboardEvent| {
        let is_on_row = event.target() == event.current_target();
        let is_taken = event.default_prevented();
        let is_left_alone = !is_on_row || is_taken;
        if is_left_alone {
            return;
        }
        let Some(row) = row_of(&event) else {
            return;
        };
        let key = event.key();
        let is_alt = event.alt_key();
        let is_control = event.ctrl_key();
        let is_meta = event.meta_key();
        let has_modifier = is_alt || is_control || is_meta;
        let grabbed = grabbed_at.get_value();
        let press = ReorderKeyPress {
            key: &key,
            has_modifier,
            is_repeat: event.repeat(),
            is_grabbed: grabbed.is_some(),
            is_right_to_left: IS_RIGHT_TO_LEFT,
        };
        let at = index.get_untracked();
        let length = count.get_untracked();
        let action = reorder_key_action(press, DragAxis::Y, at, length);
        match action {
            ReorderKeyAction::Pass => return,
            ReorderKeyAction::Hold => {}
            ReorderKeyAction::Grab => grabbed_at.set_value(Some(at)),
            ReorderKeyAction::Drop => grabbed_at.set_value(None),
            ReorderKeyAction::Restore => {
                grabbed_at.set_value(None);
                let from = grabbed.unwrap_or(at);
                let has_moved = from != at;
                if has_moved {
                    move_row(row, at, from);
                }
            }
            ReorderKeyAction::Move(target) => move_row(row, at, target),
            ReorderKeyAction::Focus(target) => focus_neighbour(&row, at, target),
        }
        event.prevent_default();
    };
    let handle_focus_in = move |_: ev::FocusEvent| active.set(Some(item_id.get_value()));
    let handle_focus_out = move |_: ev::FocusEvent| {
        let is_held = is_moving.get_value();
        if is_held {
            return;
        }
        grabbed_at.set_value(None);
    };
    let tab_index = move || {
        let id = item_id.get_value();
        let is_tab_stop = tab_stop.with(|stop| stop.as_deref() == Some(id.as_str()));
        tab_index_of(is_tab_stop)
    };
    let text_label = move || {
        let word = place_word.get();
        let current = text.get();
        format!("{word}: {current}. Edit it, or move it with Alt and the arrows")
    };
    let more_label = move || {
        let current = text.get();
        format!("More for “{current}”")
    };
    let remove_label = move || {
        let current = text.get();
        format!("Remove “{current}” from the queue")
    };
    let ghost = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&ghost, "text-muted-foreground"]);
    let remove = move || on_remove.run(item_id.get_value());
    let text_button = move || {
        view! {
            <button
                node_ref=text_button_ref
                type="button"
                on:click=move |_| start_edit()
                on:keydown=move_from_keys
                aria-label=text_label
                class=TEXT_BUTTON
            >
                {move || text.get()}
            </button>
        }
    };
    view! {
        <li
            node_ref=BothNodes(drag.node(), travel.node())
            class=CARD
            style:z-index=move || z_index_of(drag.offset())
            style:transform=move || lift_of(drag.is_dragging(), should_reduce_motion.get())
            style:transition=move || lift_settle_of(has_lifted.get())
            tabindex=tab_index
            on:keydown=handle_row_key_down
            on:focusin=handle_focus_in
            on:focusout=handle_focus_out
        >
            <span
                aria-hidden="true"
                on:pointerdown=move |event: ev::PointerEvent| drag.start(&event)
                class=GRIP
            >
                <GripVerticalIcon class="size-4" />
            </span>
            <span class="text-muted-foreground w-9 shrink-0 text-xs">
                <Swap swap_key=place_word>{move || place_word.get()}</Swap>
            </span>
            <Show when=move || is_editing.get() fallback=text_button>
                <input
                    node_ref=field_ref
                    prop:value=move || draft.get()
                    on:input=move |event| draft.set(event_target_value(&event))
                    on:keydown=handle_field_keys
                    on:blur=move |_| end_edit(true)
                    aria-label="Edit the queued prompt"
                    class=EDIT_FIELD
                />
            </Show>
            <DropdownMenu>
                <DropdownMenuTrigger class=trigger_class attr:aria-label=more_label>
                    <EllipsisIcon />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="min-w-48">
                    <DropdownMenuItem on_click=move |_| start_edit()>
                        <PencilIcon />
                        "Edit"
                    </DropdownMenuItem>
                    <DropdownMenuItem disabled=is_first on_click=move |_| move_by(-1)>
                        <ArrowUpIcon />
                        "Move up"
                        <DropdownMenuShortcut>"Alt ↑"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                    <DropdownMenuItem disabled=is_last on_click=move |_| move_by(1)>
                        <ArrowDownIcon />
                        "Move down"
                        <DropdownMenuShortcut>"Alt ↓"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem
                        variant=DropdownMenuItemVariant::Destructive
                        on_click=move |_| remove()
                    >
                        <TrashIcon />
                        "Remove from the queue"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=remove_label
                on_click=move |_| remove()
                class="text-muted-foreground"
            >
                <XIcon />
            </Button>
        </li>
    }
}

/// The prompts waiting their turn: a count, Send next after a stop, and
/// the cards in order.
#[component]
fn PromptQueue(
    queue: RwSignal<Vec<QueuedPrompt>>,
    #[prop(into)] is_paused: Signal<bool>,
    slide: LayoutSlide,
    group: TravelGroup,
    on_reorder: Callback<(usize, usize)>,
    on_edit: Callback<(String, String)>,
    on_remove: Callback<String>,
    on_send_next: Callback<()>,
) -> impl IntoView {
    let area = DragArea::new();
    let active = RwSignal::new(None::<String>);
    let tab_stop = Memo::new(move |_| {
        let focused = active.get();
        queue.with(|all| tab_stop_of(all, focused.as_deref()))
    });
    let has_items = move || queue.with(|all| !all.is_empty());
    let count = Signal::derive(move || {
        let length = queue.with(Vec::len);
        length as f64
    });
    view! {
        <AnimatedSize>
            <Show when=has_items>
                <div class="flex flex-col gap-1.5 pb-2">
                    <div class="flex h-6 items-center justify-between gap-2 px-1">
                        <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                            <ListChecksIcon class="size-3.5" />
                            <MotionNumber value=count />
                            " queued"
                            <Show when=move || is_paused.get()>
                                <span class="text-warning-foreground">", paused"</span>
                            </Show>
                        </p>
                        <Show when=move || is_paused.get()>
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Sm
                                on_click=move |_| on_send_next.run(())
                                class="h-6 px-2"
                            >
                                <PlayIcon />
                                "Send next"
                            </Button>
                        </Show>
                    </div>
                    <ul
                        node_ref=BothNodes(slide.node(), area.node())
                        aria-label="Queued prompts"
                        class="flex flex-col gap-1.5"
                        style="overflow-anchor:none"
                    >
                        <For
                            each=move || queue.get()
                            key=|item| item.id.clone()
                            children=move |item| {
                                view! {
                                    <QueuedCard
                                        item=item
                                        queue=queue
                                        group=group
                                        area=area
                                        active=active
                                        tab_stop=tab_stop
                                        on_reorder=on_reorder
                                        on_edit=on_edit
                                        on_remove=on_remove
                                    />
                                }
                            }
                        />
                    </ul>
                </div>
            </Show>
        </AnimatedSize>
    }
}

/// A sent prompt. One that waited in the queue flies in from its card and
/// settles where it lands.
#[component]
fn UserBubble(message: Message, group: TravelGroup) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_key = format!("prompt-{}", message.id);
    let travel = use_travel(group.part(&travel_key), BUBBLE_TRAVEL);
    let bubble_ref = NodeRef::<html::Div>::new();
    let came_from_queue = message.came_from_queue;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(bubble) = bubble_ref.get() else {
            return;
        };
        if !came_from_queue {
            return;
        }
        let should_reduce = should_reduce_motion.get_untracked();
        if should_reduce {
            return;
        }
        let land = move || play_keyframes(&bubble, LANDING_KEYFRAMES, LANDING_OPTIONS);
        let timer = start_timeout(land, LANDING_DELAY_MS);
        on_cleanup(move || timer.clear());
    });
    view! {
        <div node_ref=BothNodes(travel.node(), bubble_ref) class=BUBBLE>
            <span class="block">{message.text}</span>
        </div>
    }
}

/// The words tick in here, so an answer that streams re-renders its own
/// text and nothing around it.
#[component]
fn StreamingText(
    message: Message,
    /// False off screen and in a hidden tab: the answer holds its place.
    is_active: Signal<bool>,
    /// Called with the number of words written, each time one arrives.
    on_progress: Callback<usize>,
    on_complete: Callback<()>,
) -> impl IntoView {
    let all_words = words_of(&message.text);
    let total = all_words.len();
    let words = StoredValue::new(all_words);
    let shown = RwSignal::new(message.starts_at);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_on = is_active.get();
        let count = shown.get();
        if !is_on {
            return;
        }
        let is_complete = count >= total;
        let tick = move || {
            if is_complete {
                on_complete.run(());
                return;
            }
            shown.update(|current| *current += 1);
        };
        let delay = delay_of(is_complete);
        let timer = start_timeout(tick, delay);
        on_cleanup(move || timer.clear());
    });
    Effect::new(move |_| {
        let count = shown.get();
        on_progress.run(count);
    });
    let shown_indexes = move || {
        let count = shown.get();
        let end = count.min(total);
        0..end
    };
    view! {
        <div class=ANSWER_TEXT>
            <For
                each=shown_indexes
                key=|index| *index
                children=move |index| {
                    let word = words.with_value(|all| word_text_of(all, index));
                    view! { <span class=WORD>{word}</span> }
                }
            />
            <span aria-hidden="true" class=move || cursor_class_of(is_active.get())></span>
        </div>
    }
}

fn finished_view_of(message: &Message) -> AnyView {
    let words = words_of(&message.text);
    let text = words.join(" ");
    let is_stopped = message.status == MessageStatus::Stopped;
    let badge = is_stopped.then(|| {
        view! {
            <Badge variant=BadgeVariant::Secondary class="ms-1.5 align-[1px]">
                "Stopped"
            </Badge>
        }
    });
    view! { <div class=ANSWER_TEXT>{text}{badge}</div> }.into_any()
}

/// An answer: it streams while it is the one under way, then rests as text,
/// marked when it was stopped.
#[component]
fn AssistantText(
    id: String,
    messages: RwSignal<Vec<Message>>,
    is_active: Signal<bool>,
    on_progress: Callback<usize>,
    on_complete: Callback<()>,
) -> impl IntoView {
    let found = Memo::new(move |_| messages.with(|all| message_of(all, &id)));
    let status = Memo::new(move |_| found.with(|message| status_of(message.as_ref())));
    move || {
        let Some(current) = status.get() else {
            return ().into_any();
        };
        let Some(message) = found.get_untracked() else {
            return ().into_any();
        };
        if current != MessageStatus::Streaming {
            return finished_view_of(&message);
        }
        view! {
            <StreamingText
                message=message
                is_active=is_active
                on_progress=on_progress
                on_complete=on_complete
            />
        }
        .into_any()
    }
}

/// A chat whose next prompts wait in a queue while the answer streams:
/// typing during an answer queues the prompt, the cards reorder by drag,
/// keys or menu and edit in place, the next one leaves on its own when
/// the answer ends and flies into the thread. Escape stops the answer and
/// pauses the queue until Send next.
#[component]
pub fn Prompt09() -> impl IntoView {
    let messages = RwSignal::new(seed_messages());
    let queue = RwSignal::new(seed_queue());
    let is_paused = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let announcement = RwSignal::new(String::new());
    let has_acted = RwSignal::new(false);
    let thread_ref = NodeRef::<html::Div>::new();
    let composer_ref = NodeRef::<html::Div>::new();
    let sticks_to_bottom = StoredValue::new(true);
    let shown_words = StoredValue::new(SEED_WORDS);
    let id_counter = StoredValue::new(0_usize);
    let group = use_travel_group();
    let slide = use_layout_slide();
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let streaming = Memo::new(move |_| messages.with(|all| streaming_of(all)));
    let is_answering = Signal::derive(move || streaming.with(Option::is_some));
    let draft_text = Signal::derive(move || draft.get());
    let has_text = Signal::derive(move || draft.with(|text| has_text_of(text)));
    let is_finished = Signal::derive(move || {
        let is_empty = queue.with(Vec::is_empty);
        !is_answering.get() && is_empty
    });
    use_autosize(composer_ref, draft_text, MAX_FIELD_HEIGHT);
    // The cards measure where they stand before the queue changes.
    let change_queue = Callback::new(move |next: Vec<QueuedPrompt>| {
        let reduce = should_reduce_motion.get_untracked();
        let transition = spring_of(reduce);
        slide.slide_on_change(transition, reduce);
        queue.set(next);
    });
    let stick_to_bottom = move || {
        let Some(thread) = thread_ref.get_untracked() else {
            return;
        };
        let sticks = sticks_to_bottom.get_value();
        if !sticks {
            return;
        }
        let height = thread.scroll_height();
        thread.set_scroll_top(height);
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        messages.track();
        stick_to_bottom();
    });
    let follow_answer = Callback::new(move |count: usize| {
        shown_words.set_value(count);
        stick_to_bottom();
    });
    let send_now = move |item: QueuedPrompt, came_from_queue: bool| {
        sticks_to_bottom.set_value(true);
        let sent = prompt_messages_of(&item, came_from_queue);
        messages.update(|current| current.extend(sent));
    };
    let complete_answer = Callback::new(move |()| {
        let finished = messages.with_untracked(|all| finished_of(all, MessageStatus::Done, None));
        let first = queue.with_untracked(|items| items.first().cloned());
        let paused = is_paused.get_untracked();
        let Some(next) = continuing_of(first, paused) else {
            messages.set(finished);
            announcement.set(String::from("Answer finished"));
            return;
        };
        let rest = queue.with_untracked(|items| rest_of(items));
        // The card leaves first, so its bubble flies in from where it stood.
        change_queue.run(rest);
        let sent = prompt_messages_of(&next, true);
        let mut thread = finished;
        thread.extend(sent);
        messages.set(thread);
        announcement.set(format!(
            "Answer finished. Sent the next prompt: {}",
            next.text
        ));
    });
    let track_scroll = move |_: ev::Event| {
        let Some(thread) = thread_ref.get_untracked() else {
            return;
        };
        let bottom = thread.scroll_top() + thread.client_height();
        let distance = thread.scroll_height() - bottom;
        sticks_to_bottom.set_value(distance < STICK_DISTANCE);
    };
    let submit = move || {
        let text = draft.with_untracked(|value| value.trim().to_string());
        if text.is_empty() {
            return;
        }
        let item = QueuedPrompt {
            id: next_id(id_counter),
            text: text.clone(),
        };
        draft.set(String::new());
        if is_answering.get_untracked() {
            let mut next = queue.get_untracked();
            next.push(item);
            change_queue.run(next);
            announcement.set(format!("Queued: {text}"));
            return;
        }
        send_now(item, false);
        announcement.set(format!("Sent: {text}"));
    };
    let stop = move || {
        let Some(current) = streaming.get_untracked() else {
            return;
        };
        let words = words_of(&current.text);
        let count = shown_words.get_value();
        let shown_text = shown_text_of(&words, count);
        messages.update(|all| *all = finished_of(all, MessageStatus::Stopped, Some(&shown_text)));
        let queued = queue.with_untracked(Vec::len);
        is_paused.set(queued > 0);
        announcement.set(stop_message_of(queued));
    };
    let send_next = Callback::new(move |()| {
        let first = queue.with_untracked(|items| items.first().cloned());
        let Some(first) = first else {
            return;
        };
        is_paused.set(false);
        let rest = queue.with_untracked(|items| rest_of(items));
        change_queue.run(rest);
        let text = first.text.clone();
        send_now(first, true);
        announcement.set(format!("Sent the next prompt: {text}"));
    });
    let press_key = move |_: ev::MouseEvent| {
        let is_stop = is_answering.get_untracked() && !has_text.get_untracked();
        if is_stop {
            stop();
            return;
        }
        submit();
    };
    let edit_queued = Callback::new(move |(id, text): (String, String)| {
        queue.update(|items| with_text(items, &id, &text));
        announcement.set(String::from("Queued prompt saved"));
    });
    let remove_queued = Callback::new(move |id: String| {
        let removed = queue.with_untracked(|items| text_of(items, &id));
        let rest = queue.with_untracked(|items| without(items, &id));
        let is_empty = rest.is_empty();
        change_queue.run(rest);
        if is_empty {
            is_paused.set(false);
        }
        announcement.set(format!("Removed from the queue: {removed}"));
    });
    let reorder = Callback::new(move |(from, to): (usize, usize)| {
        let next = queue.with_untracked(|items| moved(items, from, to));
        let first = next.first().map(|item| item.text.clone());
        change_queue.run(next);
        let Some(text) = first else {
            return;
        };
        announcement.set(format!("Next up: {text}"));
    });
    let handle_field_keys = move |event: ev::KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        submit();
    };
    let handle_escape = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let is_stoppable = is_escape && is_answering.get_untracked();
        if !is_stoppable {
            return;
        }
        event.prevent_default();
        stop();
    };
    let restart = move || {
        messages.set(seed_messages());
        let seeded = seed_queue();
        change_queue.run(seeded);
        is_paused.set(false);
        announcement.set(String::new());
        sticks_to_bottom.set_value(true);
    };
    let replay = Callback::new(move |()| {
        restart();
        announcement.set(String::from("The demo starts again"));
    });
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(restart)
        .enabled(is_finished);
    let no_steps = Signal::stored(Vec::<AutoplayStep>::new());
    let autoplay = use_autoplay::<html::Div>(no_steps, options);
    use_kept_height(autoplay.node_ref);
    let is_in_view = autoplay.is_in_view;
    // Under reduced motion the piece does not play by itself: the answer
    // holds until a person acts on it.
    let is_streaming = Signal::derive(move || {
        let plays_alone = !should_reduce_motion.get();
        let can_stream = plays_alone || has_acted.get();
        let is_on_screen = is_in_view.get() && is_visible.get();
        is_on_screen && can_stream
    });
    let note_action = move || has_acted.set(true);
    let key_label = move || send_label_of(is_answering.get(), has_text.get());
    let key_glyph = Signal::derive(move || key_glyph_of(is_answering.get(), has_text.get()));
    let glyph_key = Signal::derive(move || glyph_key_of(key_glyph.get()).to_string());
    let glyph = move || glyph_view_of(key_glyph.get());
    let is_key_disabled = Signal::derive(move || {
        let is_enabled = is_answering.get() || has_text.get();
        !is_enabled
    });
    let message = Signal::derive(move || {
        let is_quiet = !has_acted.get();
        let text = announcement.get();
        spoken_unless(is_quiet, &text).to_string()
    });
    let thread_row = move |item: Message| {
        if item.role == Role::User {
            return view! { <UserBubble message=item group=group /> }.into_any();
        }
        view! {
            <AssistantText
                id=item.id
                messages=messages
                is_active=is_streaming
                on_progress=follow_answer
                on_complete=complete_answer
            />
        }
        .into_any()
    };
    view! {
        <div
            node_ref=autoplay.node_ref
            on:pointerdown=move |_| note_action()
            on:keydown=move |_| note_action()
            class="flex w-full max-w-[28rem] flex-col gap-2"
        >
            <div class="bg-card hairline-ring ring-border flex flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <div
                    node_ref=thread_ref
                    on:scroll=track_scroll
                    class="flex h-64 flex-col gap-3 overflow-y-auto p-3"
                >
                    <For each=move || messages.get() key=|item| item.id.clone() children=thread_row />
                </div>
                <div class="flex flex-col px-2 pt-1 pb-2">
                    <PromptQueue
                        queue=queue
                        is_paused=is_paused
                        slide=slide
                        group=group
                        on_reorder=reorder
                        on_edit=edit_queued
                        on_remove=remove_queued
                        on_send_next=send_next
                    />
                    <div node_ref=composer_ref on:keydown=handle_escape class=COMPOSER>
                        <Textarea
                            value=draft_text
                            on_value_change=move |text: String| draft.set(text)
                            on:keydown=handle_field_keys
                            attr:rows="1"
                            attr:aria-label="Message"
                            attr:placeholder=move || placeholder_of(is_answering.get())
                            class=FIELD
                        />
                        <Button
                            size=ButtonSize::Icon
                            attr:aria-label=key_label
                            disabled=is_key_disabled
                            focusable_when_disabled=true
                            on_click=press_key
                        >
                            <Swap swap_key=glyph_key>{glyph}</Swap>
                        </Button>
                    </div>
                </div>
            </div>
            <div class="flex h-7 items-center justify-between gap-2 px-1">
                <p class="text-muted-foreground text-xs">{move || hint_of(is_answering.get())}</p>
                <ReplayButton is_shown=is_finished on_replay=replay label="Start over" />
            </div>
            <LiveRegion message=message />
        </div>
    }
}
