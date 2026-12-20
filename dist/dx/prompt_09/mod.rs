use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{
    ArrowDownIcon, ArrowUpIcon, EllipsisIcon, GripVerticalIcon, ListChecksIcon, PencilIcon,
    PlayIcon, TrashIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, DragArea, DragAxis, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo,
    Point, ReorderKeyAction, ReorderKeyPress, Transition, TravelGroup, reorder_key_action,
    use_drag, use_drag_area, use_layout_slide, use_travel, use_travel_group,
};
use ndekoui_dioxus::visibility::use_document_visible;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::use_autosize::{is_send_key, use_autosize};
use crate::components::motion_number::MotionNumber;
use crate::components::use_autoplay::{AutoplayOptions, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::spoken_unless;
use crate::components::motion_presets::spring_of;
use crate::components::words::{noun_of, words_of};
use crate::components::animated_size::AnimatedSize;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::chat_motion::Swap;
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;
use crate::components::textarea::Textarea;

const WORD_MS: u64 = 85;

const END_PAUSE_MS: u64 = 650;

const STICK_DISTANCE: f64 = 48.0;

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

/// The bubble lands once its 450ms flight is over, as
/// `onLayoutAnimationComplete` calls it: `scale: [1.04, 1]` over 0.32
/// seconds.
const LANDING: &str = r#"
const selector = await dioxus.recv();
const bubble = document.querySelector(selector);
if (!bubble || !bubble.animate) {
  return;
}
const easing = "cubic-bezier(0.23, 1, 0.32, 1)";
bubble.animate([{ transform: "scale(1.04)", easing }, { transform: "scale(1)" }], { duration: 320, delay: 450 });
"#;

/// Keeps the thread scrolled to its end.
const STICK_TO_BOTTOM: &str = r#"
const selector = await dioxus.recv();
const thread = document.querySelector(selector);
if (!thread) {
  return;
}
thread.scrollTop = thread.scrollHeight;
"#;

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

fn text_of(items: &[QueuedPrompt], id: &str) -> String {
    let found = items.iter().find(|item| item.id == id);
    let text = found.map(|item| item.text.clone());
    text.unwrap_or_default()
}

/// The order of the cards, which the slide follows.
fn order_of(items: &[QueuedPrompt]) -> String {
    let ids: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
    ids.join(",")
}

/// The prompt the queue sends on its own once the answer is over.
fn continuing_of(first: Option<QueuedPrompt>, is_paused: bool) -> Option<QueuedPrompt> {
    if is_paused {
        return None;
    }
    first
}

fn next_id(mut counter: CopyValue<usize>) -> String {
    let count = *counter.peek() + 1;
    counter.set(count);
    format!("typed-{count}")
}

fn place_word_of(index: usize) -> &'static str {
    if index == 0 {
        return "Next";
    }
    "Then"
}

fn move_step_of(event: &KeyboardEvent) -> isize {
    let modifiers = event.modifiers();
    if !modifiers.alt() {
        return 0;
    }
    match event.key() {
        Key::ArrowUp => -1,
        Key::ArrowDown => 1,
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

/// The card's `transition`, once it has been lifted. Before that it has
/// none at all: the server would write an empty one.
fn lift_settle_of(has_lifted: bool) -> Vec<Attribute> {
    if !has_lifted {
        return Vec::new();
    }
    let settle = Attribute::new("transition", LIFT_SETTLE, Some("style"), false);
    vec![settle]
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

fn glyph_view_of(glyph: KeyGlyph) -> Element {
    if glyph == KeyGlyph::Stop {
        return rsx! {
            span {
                aria_hidden: "true",
                class: "size-2.5 rounded-[2px] bg-current",
            }
        };
    }
    rsx! {
        ArrowUpIcon {}
    }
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

/// Opens the card's field on its text.
fn open_edit(mut draft: Signal<String>, mut is_editing: Signal<bool>, text: &str) {
    draft.set(text.to_string());
    is_editing.set(true);
}

/// A queued prompt: its grip drags it, Alt and the arrows move it, a press
/// on its text edits it in place, and its menu moves or removes it.
#[component]
fn QueuedCard(
    item: QueuedPrompt,
    index: usize,
    count: usize,
    queue: Signal<Vec<QueuedPrompt>>,
    group: TravelGroup,
    area: DragArea,
    tab_stop: Option<String>,
    mut active: Signal<Option<String>>,
    mut row_focus: Signal<Option<String>>,
    on_reorder: Callback<(usize, usize)>,
    on_edit: Callback<(String, String)>,
    on_remove: Callback<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let item_id = use_hook(|| CopyValue::new(item.id.clone()));
    let is_editing = use_signal(|| false);
    let mut draft = use_signal(|| item.text.clone());
    let mut has_lifted = use_signal(|| false);
    let mut row = use_signal(|| None::<Rc<MountedData>>);
    // The text button takes the focus back when it shows again after an
    // edit, as the frame after the edit focuses it.
    let mut wants_focus = use_hook(|| CopyValue::new(false));
    // Whether the card itself has the focus: its own keys answer only then.
    let mut is_row_focused = use_hook(|| CopyValue::new(false));
    // Where the card stood when Space grabbed it, for Escape to put it back.
    let mut grabbed_at = use_hook(|| CopyValue::new(None::<usize>));
    // A card moved by its keys leaves the page for a moment: that blur
    // keeps it grabbed.
    let mut is_moving = use_hook(|| CopyValue::new(false));
    let travel_key = format!("prompt-{}", item.id);
    let card_group = group.part(&travel_key);
    let settle = spring_of(reduce);
    let travel = use_travel(card_group, settle);
    let lift = use_callback(move |_: PanInfo| has_lifted.set(true));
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
    let focused_id = item.id.clone();
    // Focuses the card itself when its keys asked for it.
    use_effect(move || {
        let Some(wanted) = row_focus() else {
            return;
        };
        let is_this_row = wanted == focused_id;
        if !is_this_row {
            return;
        }
        let Some(element) = row.peek().clone() else {
            return;
        };
        spawn(async move {
            let _ = element.set_focus(true).await;
            is_moving.set(false);
        });
    });
    let mut end_edit = move |should_save: bool| {
        // The field's blur, as it leaves the page, finds the edit over.
        let mut editing = is_editing;
        let is_open = *editing.peek();
        if !is_open {
            return;
        }
        wants_focus.set(true);
        editing.set(false);
        let trimmed = draft.peek().trim().to_string();
        let can_save = should_save && !trimmed.is_empty();
        if can_save {
            on_edit.call((item_id.cloned(), trimmed));
        }
    };
    let handle_field_keys = move |event: KeyboardEvent| match event.key() {
        Key::Enter => {
            event.prevent_default();
            end_edit(true);
        }
        Key::Escape => {
            event.prevent_default();
            event.stop_propagation();
            end_edit(false);
        }
        _ => {}
    };
    let move_from_keys = move |event: KeyboardEvent| {
        let step = move_step_of(&event);
        if step == 0 {
            return;
        }
        event.prevent_default();
        let Some(target) = target_of(index, step, count) else {
            return;
        };
        on_reorder.call((index, target));
    };
    let move_by = move |step: isize| {
        let Some(target) = target_of(index, step, count) else {
            return;
        };
        on_reorder.call((index, target));
    };
    let key_id = item.id.clone();
    let handle_row_key_down = move |event: KeyboardEvent| {
        let is_on_row = *is_row_focused.peek();
        if !is_on_row {
            return;
        }
        let key = event.key().to_string();
        let modifiers = event.modifiers();
        let is_alt = modifiers.alt();
        let is_control = modifiers.ctrl();
        let is_meta = modifiers.meta();
        let has_modifier = is_alt || is_control || is_meta;
        let grabbed = *grabbed_at.peek();
        let press = ReorderKeyPress {
            key: &key,
            has_modifier,
            is_repeat: event.is_auto_repeating(),
            is_grabbed: grabbed.is_some(),
            is_right_to_left: IS_RIGHT_TO_LEFT,
        };
        let action = reorder_key_action(press, DragAxis::Y, index, count);
        let mut move_row = |target: usize| {
            is_moving.set(true);
            on_reorder.call((index, target));
            row_focus.set(Some(key_id.clone()));
        };
        match action {
            ReorderKeyAction::Pass => return,
            ReorderKeyAction::Hold => {}
            ReorderKeyAction::Grab => grabbed_at.set(Some(index)),
            ReorderKeyAction::Drop => grabbed_at.set(None),
            ReorderKeyAction::Restore => {
                grabbed_at.set(None);
                let from = grabbed.unwrap_or(index);
                let has_moved = from != index;
                if has_moved {
                    move_row(from);
                }
            }
            ReorderKeyAction::Move(target) => move_row(target),
            ReorderKeyAction::Focus(target) => {
                let all = queue.peek();
                let neighbour = all.get(target);
                let neighbour_id = neighbour.map(|item| item.id.clone());
                row_focus.set(neighbour_id);
            }
        }
        event.prevent_default();
    };
    let focus_id = item.id.clone();
    let is_tab_stop = tab_stop.as_deref() == Some(item.id.as_str());
    let place_word = place_word_of(index);
    let is_first = index == 0;
    let is_last = index + 1 == count;
    let text = item.text.clone();
    let text_label = format!("{place_word}: {text}. Edit it, or move it with Alt and the arrows");
    let more_label = format!("More for “{text}”");
    let remove_label = format!("Remove “{text}” from the queue");
    let ghost = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&ghost, "text-muted-foreground"]);
    let button_text = item.text.clone();
    let menu_text = item.text.clone();
    let edit_from_button = move |_: MouseEvent| open_edit(draft, is_editing, &button_text);
    let edit_from_menu = move |_: MouseEvent| open_edit(draft, is_editing, &menu_text);
    let remove = move || on_remove.call(item_id.cloned());
    let settle = lift_settle_of(has_lifted());
    rsx! {
        li {
            class: CARD,
            z_index: z_index_of(drag.offset()),
            transform: lift_of(drag.is_dragging(), reduce),
            tabindex: tab_index_of(is_tab_stop),
            "data-ndekoui-drag": drag.mark(),
            "data-ndekoui-travel": travel.mark(),
            onmounted: move |event: MountedEvent| {
                row.set(Some(event.data()));
                travel.on_mounted(event.clone());
                drag.on_mounted(event);
            },
            onkeydown: handle_row_key_down,
            onfocus: move |_| is_row_focused.set(true),
            onblur: move |_| is_row_focused.set(false),
            onfocusin: move |_| active.set(Some(focus_id.clone())),
            onfocusout: move |_| {
                let is_held = *is_moving.peek();
                if is_held {
                    return;
                }
                grabbed_at.set(None);
            },
            ..settle,
            span {
                aria_hidden: "true",
                onpointerdown: move |event: PointerEvent| {
                    let data = event.data();
                    drag.start(&data);
                },
                class: GRIP,
                GripVerticalIcon { class: "size-4" }
            }
            span { class: "text-muted-foreground w-9 shrink-0 text-xs",
                Swap { swap_key: place_word, "{place_word}" }
            }
            if is_editing() {
                input {
                    value: draft(),
                    oninput: move |event: FormEvent| draft.set(event.value()),
                    onkeydown: handle_field_keys,
                    onblur: move |_| end_edit(true),
                    onmounted: move |event: MountedEvent| {
                        spawn(async move {
                            let _ = event.set_focus(true).await;
                        });
                    },
                    aria_label: "Edit the queued prompt",
                    class: EDIT_FIELD,
                }
            } else {
                button {
                    r#type: "button",
                    onclick: edit_from_button,
                    onkeydown: move_from_keys,
                    onmounted: move |event: MountedEvent| {
                        let should_focus = *wants_focus.peek();
                        if !should_focus {
                            return;
                        }
                        wants_focus.set(false);
                        spawn(async move {
                            let _ = event.set_focus(true).await;
                        });
                    },
                    aria_label: text_label,
                    class: TEXT_BUTTON,
                    "{text}"
                }
            }
            DropdownMenu {
                DropdownMenuTrigger { class: trigger_class, aria_label: more_label, EllipsisIcon {} }
                DropdownMenuContent { align: Align::End, class: "min-w-48",
                    DropdownMenuItem { onclick: edit_from_menu,
                        PencilIcon {}
                        "Edit"
                    }
                    DropdownMenuItem { disabled: is_first, onclick: move |_| move_by(-1),
                        ArrowUpIcon {}
                        "Move up"
                        DropdownMenuShortcut { "Alt ↑" }
                    }
                    DropdownMenuItem { disabled: is_last, onclick: move |_| move_by(1),
                        ArrowDownIcon {}
                        "Move down"
                        DropdownMenuShortcut { "Alt ↓" }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem {
                        variant: DropdownMenuItemVariant::Destructive,
                        onclick: move |_| remove(),
                        TrashIcon {}
                        "Remove from the queue"
                    }
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: remove_label,
                onclick: move |_| remove(),
                class: "text-muted-foreground",
                XIcon {}
            }
        }
    }
}

/// The prompts waiting their turn: a count, Send next after a stop, and
/// the cards in order.
#[component]
fn PromptQueue(
    queue: Signal<Vec<QueuedPrompt>>,
    is_paused: bool,
    group: TravelGroup,
    on_reorder: Callback<(usize, usize)>,
    on_edit: Callback<(String, String)>,
    on_remove: Callback<String>,
    on_send_next: Callback<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let area = use_drag_area();
    let active = use_signal(|| None::<String>);
    let row_focus = use_signal(|| None::<String>);
    let items = queue();
    let reduce = should_reduce_motion();
    let transition = spring_of(reduce);
    let order = order_of(&items);
    // Before the render changes the page, the cards measure where they
    // stand.
    slide.follow(&order, &transition, reduce);
    let count = items.len();
    let has_items = count > 0;
    let count_value = count as f64;
    let focused = active();
    let tab_stop = tab_stop_of(&items, focused.as_deref());
    rsx! {
        AnimatedSize {
            if has_items {
                div { class: "flex flex-col gap-1.5 pb-2",
                    div { class: "flex h-6 items-center justify-between gap-2 px-1",
                        p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                            ListChecksIcon { class: "size-3.5" }
                            MotionNumber { value: count_value }
                            " queued"
                            if is_paused {
                                span { class: "text-warning-foreground", ", paused" }
                            }
                        }
                        if is_paused {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: move |_| on_send_next.call(()),
                                class: "h-6 px-2",
                                PlayIcon {}
                                "Send next"
                            }
                        }
                    }
                    ul {
                        aria_label: "Queued prompts",
                        class: "flex flex-col gap-1.5",
                        style: "overflow-anchor:none",
                        "data-ndekoui-slide": slide.mark(),
                        "data-ndekoui-drag-area": area.mark(),
                        onmounted: move |event: MountedEvent| {
                            slide.on_mounted(event.clone());
                            area.on_mounted(event);
                        },
                        for (index, item) in items.into_iter().enumerate() {
                            QueuedCard {
                                key: "{item.id}",
                                item,
                                index,
                                count,
                                queue,
                                group,
                                area,
                                tab_stop: tab_stop.clone(),
                                active,
                                row_focus,
                                on_reorder,
                                on_edit,
                                on_remove,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A sent prompt. One that waited in the queue flies in from its card and
/// settles where it lands.
#[component]
fn UserBubble(message: Message, group: TravelGroup) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_key = format!("prompt-{}", message.id);
    let bubble_group = group.part(&travel_key);
    let travel = use_travel(bubble_group, BUBBLE_TRAVEL);
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let shown_mark = is_mounted().then(|| mark.clone());
    let mut has_landed = use_hook(|| CopyValue::new(false));
    let came_from_queue = message.came_from_queue;
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let landed = *has_landed.peek();
        if landed {
            return;
        }
        has_landed.set(true);
        if !came_from_queue {
            return;
        }
        let should_reduce = *should_reduce_motion.peek();
        if should_reduce {
            return;
        }
        let selector = format!("[data-ndekoui-landing=\"{mark}\"]");
        let script = document::eval(LANDING);
        let _ = script.send(selector);
    });
    rsx! {
        div {
            class: BUBBLE,
            "data-ndekoui-travel": travel.mark(),
            "data-ndekoui-landing": shown_mark,
            onmounted: move |event: MountedEvent| {
                is_mounted.set(true);
                travel.on_mounted(event);
            },
            span { class: "block", "{message.text}" }
        }
    }
}

/// The words tick in here, so an answer that streams re-renders its own
/// text and nothing around it.
#[component]
fn StreamingText(
    message: Message,
    /// False off screen and in a hidden tab: the answer holds its place.
    is_active: ReadSignal<bool>,
    /// Called with the number of words written, each time one arrives.
    on_progress: Callback<usize>,
    on_complete: Callback<()>,
) -> Element {
    let words = words_of(&message.text);
    let total = words.len();
    let mut shown = use_signal(|| message.starts_at);
    use_cleanup_effect(move || {
        let is_on = is_active();
        let count = shown();
        if !is_on {
            return;
        }
        let is_complete = count >= total;
        let tick = move || {
            if is_complete {
                on_complete.call(());
                return;
            }
            shown.with_mut(|current| *current += 1);
        };
        let delay = delay_of(is_complete);
        let timer = start_timeout(tick, delay);
        on_cleanup(move || timer.clear());
    });
    use_effect(move || {
        let count = shown();
        on_progress.call(count);
    });
    let count = shown();
    let end = count.min(total);
    let cursor_class = cursor_class_of(is_active());
    rsx! {
        div { class: ANSWER_TEXT,
            for index in 0..end {
                span { key: "{index}", class: WORD, {word_text_of(&words, index)} }
            }
            span { aria_hidden: "true", class: cursor_class }
        }
    }
}

/// An answer: it streams while it is the one under way, then rests as text,
/// marked when it was stopped.
#[component]
fn AssistantText(
    message: Message,
    is_active: ReadSignal<bool>,
    on_progress: Callback<usize>,
    on_complete: Callback<()>,
) -> Element {
    if message.status == MessageStatus::Streaming {
        return rsx! {
            StreamingText {
                message,
                is_active,
                on_progress,
                on_complete,
            }
        };
    }
    let is_stopped = message.status == MessageStatus::Stopped;
    let words = words_of(&message.text);
    let text = words.join(" ");
    rsx! {
        div { class: ANSWER_TEXT,
            "{text}"
            if is_stopped {
                Badge {
                    variant: BadgeVariant::Secondary,
                    class: "ms-1.5 align-[1px]",
                    "Stopped"
                }
            }
        }
    }
}

/// One message of the thread, keyed by its id.
#[component]
fn ThreadRow(
    message: Message,
    group: TravelGroup,
    is_active: ReadSignal<bool>,
    on_progress: Callback<usize>,
    on_complete: Callback<()>,
) -> Element {
    if message.role == Role::User {
        return rsx! {
            UserBubble { message, group }
        };
    }
    rsx! {
        AssistantText {
            message,
            is_active,
            on_progress,
            on_complete,
        }
    }
}

/// A chat whose next prompts wait in a queue while the answer streams:
/// typing during an answer queues the prompt, the cards reorder by drag,
/// keys or menu and edit in place, the next one leaves on its own when
/// the answer ends and flies into the thread. Escape stops the answer and
/// pauses the queue until Send next.
#[component]
pub fn Prompt09() -> Element {
    let mut messages = use_signal(seed_messages);
    let mut queue = use_signal(seed_queue);
    let mut is_paused = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let mut announcement = use_signal(String::new);
    let mut has_acted = use_signal(|| false);
    let mut sticks_to_bottom = use_hook(|| CopyValue::new(true));
    let mut shown_words = use_hook(|| CopyValue::new(SEED_WORDS));
    let id_counter = use_hook(|| CopyValue::new(0_usize));
    let group = use_travel_group();
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let thread_mark = use_id();
    let mut is_thread_mounted = use_signal(|| false);
    let thread_shown_mark = is_thread_mounted().then(|| thread_mark.clone());
    let thread_selector = format!("[data-ndekoui-thread=\"{thread_mark}\"]");
    let current_draft = draft();
    let autosize = use_autosize(&current_draft, MAX_FIELD_HEIGHT);
    let streaming = streaming_of(&messages.read());
    let is_answering = streaming.is_some();
    let has_text = has_text_of(&current_draft);
    let is_queue_empty = queue.read().is_empty();
    let is_finished = !is_answering && is_queue_empty;
    let stick_to_bottom = use_callback(move |()| {
        let sticks = *sticks_to_bottom.peek();
        if !sticks {
            return;
        }
        let script = document::eval(STICK_TO_BOTTOM);
        let _ = script.send(thread_selector.clone());
    });
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let has_mounted = is_thread_mounted();
        let has_messages = !messages.read().is_empty();
        let can_stick = has_mounted && has_messages;
        if !can_stick {
            return;
        }
        stick_to_bottom.call(());
    });
    let follow_answer = use_callback(move |count: usize| {
        shown_words.set(count);
        stick_to_bottom.call(());
    });
    let send_now = use_callback(move |(item, came_from_queue): (QueuedPrompt, bool)| {
        sticks_to_bottom.set(true);
        let sent = prompt_messages_of(&item, came_from_queue);
        messages.with_mut(|current| current.extend(sent));
    });
    let complete_answer = use_callback(move |()| {
        let finished = finished_of(&messages.peek(), MessageStatus::Done, None);
        let first = queue.peek().first().cloned();
        let paused = *is_paused.peek();
        let Some(next) = continuing_of(first, paused) else {
            messages.set(finished);
            announcement.set(String::from("Answer finished"));
            return;
        };
        let rest = rest_of(&queue.peek());
        // The card leaves first, so its bubble flies in from where it stood.
        queue.set(rest);
        let sent = prompt_messages_of(&next, true);
        let mut thread = finished;
        thread.extend(sent);
        messages.set(thread);
        announcement.set(format!(
            "Answer finished. Sent the next prompt: {}",
            next.text
        ));
    });
    let submit = use_callback(move |()| {
        let text = draft.peek().trim().to_string();
        if text.is_empty() {
            return;
        }
        let item = QueuedPrompt {
            id: next_id(id_counter),
            text: text.clone(),
        };
        draft.set(String::new());
        let is_under_way = streaming_of(&messages.peek()).is_some();
        if is_under_way {
            queue.with_mut(|current| current.push(item));
            announcement.set(format!("Queued: {text}"));
            return;
        }
        send_now.call((item, false));
        announcement.set(format!("Sent: {text}"));
    });
    let stop = use_callback(move |()| {
        let current = streaming_of(&messages.peek());
        let Some(current) = current else {
            return;
        };
        let words = words_of(&current.text);
        let count = *shown_words.peek();
        let shown_text = shown_text_of(&words, count);
        let stopped = finished_of(&messages.peek(), MessageStatus::Stopped, Some(&shown_text));
        messages.set(stopped);
        let queued = queue.peek().len();
        is_paused.set(queued > 0);
        announcement.set(stop_message_of(queued));
    });
    let send_next = use_callback(move |()| {
        let first = queue.peek().first().cloned();
        let Some(first) = first else {
            return;
        };
        is_paused.set(false);
        let rest = rest_of(&queue.peek());
        queue.set(rest);
        let text = first.text.clone();
        send_now.call((first, true));
        announcement.set(format!("Sent the next prompt: {text}"));
    });
    let press_key = use_callback(move |()| {
        let is_under_way = streaming_of(&messages.peek()).is_some();
        let has_draft = has_text_of(&draft.peek());
        let is_stop = is_under_way && !has_draft;
        if is_stop {
            stop.call(());
            return;
        }
        submit.call(());
    });
    let edit_queued = use_callback(move |(id, text): (String, String)| {
        queue.with_mut(|items| with_text(items, &id, &text));
        announcement.set(String::from("Queued prompt saved"));
    });
    let remove_queued = use_callback(move |id: String| {
        let removed = text_of(&queue.peek(), &id);
        let rest = without(&queue.peek(), &id);
        let is_empty = rest.is_empty();
        queue.set(rest);
        if is_empty {
            is_paused.set(false);
        }
        announcement.set(format!("Removed from the queue: {removed}"));
    });
    let reorder = use_callback(move |(from, to): (usize, usize)| {
        let next = moved(&queue.peek(), from, to);
        let first = next.first().map(|item| item.text.clone());
        queue.set(next);
        let Some(text) = first else {
            return;
        };
        announcement.set(format!("Next up: {text}"));
    });
    let handle_field_keys = move |event: KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        submit.call(());
    };
    let handle_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let is_under_way = streaming_of(&messages.peek()).is_some();
        let is_stoppable = is_escape && is_under_way;
        if !is_stoppable {
            return;
        }
        event.prevent_default();
        stop.call(());
    };
    let restart = use_callback(move |()| {
        messages.set(seed_messages());
        queue.set(seed_queue());
        is_paused.set(false);
        announcement.set(String::new());
        sticks_to_bottom.set(true);
    });
    let replay = use_callback(move |()| {
        restart.call(());
        announcement.set(String::from("The demo starts again"));
    });
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || restart.call(()))
        .enabled(is_finished);
    let autoplay = use_autoplay(Vec::new(), options);
    let kept = use_kept_height();
    // Under reduced motion the piece does not play by itself: the answer
    // holds until a person acts on it.
    let is_streaming = use_memo(move || {
        let plays_alone = !should_reduce_motion();
        let can_stream = plays_alone || has_acted();
        let is_in_view = autoplay.is_in_view();
        let is_on_screen = is_in_view && is_visible();
        is_on_screen && can_stream
    });
    let is_active: ReadSignal<bool> = is_streaming.into();
    let key_label = send_label_of(is_answering, has_text);
    let key_glyph = key_glyph_of(is_answering, has_text);
    let is_key_enabled = is_answering || has_text;
    let is_key_disabled = !is_key_enabled;
    let is_quiet = !has_acted();
    let spoken = announcement();
    let message = spoken_unless(is_quiet, &spoken).to_string();
    let thread = messages();
    let paused = is_paused();
    rsx! {
        div {
            class: "flex w-full max-w-[28rem] flex-col gap-2",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            onpointerdown: move |_| has_acted.set(true),
            onkeydown: move |_| has_acted.set(true),
            div { class: "bg-card hairline-ring ring-border flex flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                div {
                    class: "flex h-64 flex-col gap-3 overflow-y-auto p-3",
                    "data-ndekoui-thread": thread_shown_mark,
                    onmounted: move |_| is_thread_mounted.set(true),
                    onscroll: move |event: ScrollEvent| {
                        let client_height = f64::from(event.client_height());
                        let scroll_height = f64::from(event.scroll_height());
                        let bottom = event.scroll_top() + client_height;
                        let distance = scroll_height - bottom;
                        sticks_to_bottom.set(distance < STICK_DISTANCE);
                    },
                    for item in thread {
                        ThreadRow {
                            key: "{item.id}",
                            message: item,
                            group,
                            is_active,
                            on_progress: follow_answer,
                            on_complete: complete_answer,
                        }
                    }
                }
                div { class: "flex flex-col px-2 pt-1 pb-2",
                    PromptQueue {
                        queue,
                        is_paused: paused,
                        group,
                        on_reorder: reorder,
                        on_edit: edit_queued,
                        on_remove: remove_queued,
                        on_send_next: send_next,
                    }
                    div { class: COMPOSER, onkeydown: handle_escape,
                        Textarea {
                            value: current_draft,
                            on_value_change: move |text: String| draft.set(text),
                            class: FIELD,
                            rows: "1",
                            aria_label: "Message",
                            placeholder: placeholder_of(is_answering),
                            "data-ndekoui-autosize": autosize.mark(),
                            onkeydown: handle_field_keys,
                            onmounted: move |_| autosize.on_mounted(),
                        }
                        Button {
                            size: ButtonSize::Icon,
                            aria_label: key_label,
                            disabled: is_key_disabled,
                            focusable_when_disabled: true,
                            onclick: move |_| press_key.call(()),
                            Swap { swap_key: glyph_key_of(key_glyph), {glyph_view_of(key_glyph)} }
                        }
                    }
                }
            }
            div { class: "flex h-7 items-center justify-between gap-2 px-1",
                p { class: "text-muted-foreground text-xs", {hint_of(is_answering)} }
                ReplayButton {
                    is_shown: is_finished,
                    on_replay: move |()| replay.call(()),
                    label: "Start over",
                }
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
