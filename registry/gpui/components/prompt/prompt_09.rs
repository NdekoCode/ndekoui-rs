use gpui::{ClickEvent, FocusHandle, KeyDownEvent, MouseDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::drawing::use_latest;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html::{PointerEvent, ScrollEvent, WebKey};
use ndekoui_gpui::icons::{
    ArrowDownIcon, ArrowUpIcon, EllipsisIcon, GripVerticalIcon, ListChecksIcon, PencilIcon,
    PlayIcon, TrashIcon, XIcon,
};
use ndekoui_gpui::motion::{
    CubicBezier, DragArea, DragAxis, DragDirection, DragElastic, DragLimits, DragOptions, Point,
    ReorderKeyAction, ReorderKeyPress, Target, Transition, TravelGroup, reorder_key_action,
    use_drag, use_drag_area, use_entrance, use_layout_slide, use_moving_look, use_travel,
    use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::visibility::use_document_visible;
use ndekoui_gpui::{control, html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::recipes::control_recipe;
use crate::components::lib::words::{noun_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::use_autosize::{is_send_key, use_autosize};

const WORD_MS: u64 = 85;

const END_PAUSE_MS: u64 = 650;

const STICK_DISTANCE: f64 = 48.0;

const LOOP_AFTER_MS: f64 = 2800.0;

const SEED_WORDS: usize = 16;

const MAX_FIELD_HEIGHT: f64 = 120.0;

const DRAG_ELASTIC: f64 = 0.08;

const BUBBLE_TRAVEL: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const LIFTED_SCALE: f64 = 1.02;

const LIFT_SETTLE: Transition = Transition::tween(0.3, EASE_OUT);

const LANDING: Transition = Transition::tween(0.32, EASE_OUT);

const LANDING_DELAY: f64 = 0.45;

const LANDING_SCALE: f64 = 1.04;

const IS_RIGHT_TO_LEFT: bool = false;

const FIRST_PROMPT: &str = "Compare the shipping terms of Brightmoor and Ostrava";

const REFUNDS_PROMPT: &str = "Also compare the refund policies";

const FINANCE_PROMPT: &str = "Then draft a short note for finance";

const FIRST_ANSWER: &str = "Brightmoor ships within 3 working days and charges a flat $18 per order, free above $500. Ostrava takes 5 to 7 days, bills freight by weight and only covers damage when the box is opened in front of the driver. For your usual orders Brightmoor is faster and about $40 cheaper a month.";

const REFUNDS_ANSWER: &str = "Brightmoor refunds within 30 days and pays the return shipping when the item is faulty. Ostrava gives store credit only, within 14 days, and keeps a 10% restocking fee.";

const FINANCE_ANSWER: &str = "Here is a note you can send: We compared Brightmoor and Ostrava on shipping and refunds. Brightmoor is faster, cheaper for our order sizes and refunds in cash, so we suggest moving the October orders there.";

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .items_center()
        .gap_1()
        .rounded(theme().radius_lg)
        .py_1()
        .pl_1()
        .pr_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn grip_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_7()
        .flex_shrink_0()
        .cursor_grab()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .active(|look| look.cursor_grabbing())
}

fn edit_field_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .h_7()
        .min_w_0()
        .flex_1()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn text_button_look() -> Look {
    Look::new()
        .h_7()
        .min_w_0()
        .flex_1()
        .cursor_text()
        .truncate()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .line_height(rems(1.75))
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .ml_auto()
        .max_w(relative(0.85))
        .rounded(theme().radius_2xl)
        .rounded_br(theme().radius_md)
        .px_3()
        .py_2()
        .text_size(px(13.0))
        .line_height(rems(1.25))
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

fn answer_text_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_baseline()
        .text_size(px(13.0))
        .line_height(rems(1.5))
}

fn word_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn cursor_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .h_3p5()
        .w_1p5()
        .rounded(px(2.0))
}

fn composer_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .items_end()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .p_1p5()
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn field_look() -> Look {
    Look::new()
        .max_h_auto()
        .min_h_8()
        .border_0()
        .bg(transparent_black())
        .px_1p5()
        .py_1p5()
        .shadow_none()
        .ring_width(px(0.0))
        .focus_visible(|look| look.ring_width(px(0.0)))
        .dark(|look| look.bg(transparent_black()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct QueuedPrompt {
    id: String,
    text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoleName {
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
    role: RoleName,
    text: String,
    status: MessageStatus,
    came_from_queue: bool,
    starts_at: usize,
}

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
        role: RoleName::User,
        text: FIRST_PROMPT.to_string(),
        status: MessageStatus::Done,
        came_from_queue: false,
        starts_at: 0,
    };
    let answer = Message {
        id: String::from("first-answer"),
        role: RoleName::Assistant,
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
        _ => {
            format!(
                "Looked into “{prompt}”. The two vendors differ less here: both answer within a day and both keep the details in their terms page, which I linked in the notes."
            )
        }
    }
}

fn prompt_messages_of(item: &QueuedPrompt, came_from_queue: bool) -> Vec<Message> {
    let prompt = Message {
        id: item.id.clone(),
        role: RoleName::User,
        text: item.text.clone(),
        status: MessageStatus::Done,
        came_from_queue,
        starts_at: 0,
    };
    let answer = Message {
        id: format!("{}-answer", item.id),
        role: RoleName::Assistant,
        text: answer_for(&item.text),
        status: MessageStatus::Streaming,
        came_from_queue: false,
        starts_at: 0,
    };
    vec![prompt, answer]
}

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

fn order_of(items: &[QueuedPrompt]) -> String {
    let ids: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
    ids.join(",")
}

fn continuing_of(first: Option<QueuedPrompt>, is_paused: bool) -> Option<QueuedPrompt> {
    if is_paused {
        return None;
    }
    first
}

fn next_id(counter: CopyValue<usize>) -> String {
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

fn move_step_of(event: &KeyDownEvent) -> isize {
    let modifiers = event.keystroke.modifiers;
    if !modifiers.alt {
        return 0;
    }
    match html::key_of(&event) {
        WebKey::ArrowUp => -1,
        WebKey::ArrowDown => 1,
        _ => 0,
    }
}

fn mouse_down_of(event: &PointerEvent) -> MouseDownEvent {
    let spot = event.client_coordinates();
    MouseDownEvent {
        position: gpui::point(px(spot.x as f32), px(spot.y as f32)),
        click_count: 1,
        ..MouseDownEvent::default()
    }
}

fn target_of(index: usize, step: isize, count: usize) -> Option<usize> {
    let target = index.checked_add_signed(step)?;
    let is_inside = target < count;
    is_inside.then_some(target)
}

fn scaled_to(scale: f64) -> Target {
    Target {
        scale: Some(scale),
        ..Target::NONE
    }
}

fn lift_of(is_dragging: bool) -> Target {
    if is_dragging {
        return scaled_to(LIFTED_SCALE);
    }
    scaled_to(1.0)
}

fn layer_look_of(offset: Point) -> Look {
    let is_away = offset != Point { x: 0.0, y: 0.0 };
    if is_away {
        return Look::new().z(1);
    }
    Look::new()
}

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

fn glyph_view_of(glyph: KeyGlyph) -> AnyElement {
    if glyph == KeyGlyph::Stop {
        return div()
            .look(
                Look::new()
                    .size_2p5()
                    .rounded(px(2.0))
                    .using(|look, vars| look.bg(vars.current())),
            )
            .data("aria-hidden", true)
            .into_any_element();
    }
    ArrowUpIcon::new().into_any_element()
}

fn cursor_look_of(is_active: bool) -> Look {
    let mut pulse = Look::new();
    if is_active {
        pulse = Look::new().animate(Animation::Pulse);
    }
    cn([cursor_look(), pulse])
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

fn open_edit(draft: Signal<String>, is_editing: Signal<bool>, text: &str) {
    draft.set(text.to_string());
    is_editing.set(true);
}

struct QueuedCard {
    key: Key,
    item: QueuedPrompt,
    index: usize,
    count: usize,
    queue: Signal<Vec<QueuedPrompt>>,
    group: TravelGroup,
    area: DragArea,
    tab_stop: Option<String>,
    active: Signal<Option<String>>,
    row_focus: Signal<Option<String>>,
    on_reorder: Callback<(usize, usize)>,
    on_edit: Callback<(String, String)>,
    on_remove: Callback<String>,
}

component!(QueuedCard);

impl QueuedCard {
    #[track_caller]
    pub fn new(
        item: QueuedPrompt,
        queue: Signal<Vec<QueuedPrompt>>,
        group: TravelGroup,
        area: DragArea,
        active: Signal<Option<String>>,
        row_focus: Signal<Option<String>>,
    ) -> Self {
        Self {
            key: Key::here(),
            item,
            index: 0,
            count: 0,
            queue,
            group,
            area,
            tab_stop: None,
            active,
            row_focus,
            on_reorder: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn tab_stop(mut self, tab_stop: impl Into<String>) -> Self {
        self.tab_stop = Some(tab_stop.into());
        self
    }

    pub fn on_reorder(mut self, on_reorder: impl Fn((usize, usize)) + 'static) -> Self {
        self.on_reorder = Callback::new(on_reorder);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((String, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for QueuedCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            index,
            count,
            queue,
            group,
            area,
            tab_stop,
            active,
            row_focus,
            on_reorder,
            on_edit,
            on_remove,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let item_id = use_hook(window, cx, || CopyValue::new(item.id.clone()));
        let is_editing = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, || item.text.clone());
        let row = use_signal(window, cx, || None::<FocusHandle>);
        let wants_focus = use_hook(window, cx, || CopyValue::new(false));
        let is_row_focused = use_hook(window, cx, || CopyValue::new(false));
        let grabbed_at = use_hook(window, cx, || CopyValue::new(None::<usize>));
        let is_moving = use_hook(window, cx, || CopyValue::new(false));
        let travel_key = format!("prompt-{}", item.id);
        let card_group = group.part(&travel_key);
        let settle = spring_of(reduce);
        let travel = use_travel(window, cx, card_group, settle);
        let drag = use_drag(
            window,
            cx,
            DragOptions {
                limits: DragLimits::Inside(area),
                elastic: DragElastic::Uniform(DRAG_ELASTIC),
                snaps_to_origin: true,
                listens: false,
                reorders: Some((area, index)),
                on_reorder: Some(on_reorder.clone()),
                ..DragOptions::new(Some(DragDirection::Y))
            },
        );
        let lifted = lift_of(drag.is_dragging());
        let lift = use_moving_look(window, cx, &lifted, &LIFT_SETTLE, 0.0, reduce);
        let focused_id = item.id.clone();
        use_effect(window, cx, {
            let is_moving = is_moving.clone();
            let row = row.clone();
            let row_focus = row_focus.clone();
            move || {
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
                spawn({
                    let is_moving = is_moving.clone();
                    async move {
                        control::focus(&element);
                        is_moving.set(false);
                    }
                });
            }
        });
        let end_edit = {
            let draft = draft.clone();
            let is_editing = is_editing.clone();
            let item_id = item_id.clone();
            let wants_focus = wants_focus.clone();
            move |should_save: bool| {
                let editing = is_editing;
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
            }
        };
        let handle_field_keys = {
            let end_edit = end_edit.clone();
            move |event: KeyDownEvent| match html::key_of(&event) {
                WebKey::Enter => {
                    prevent_default();
                    end_edit(true);
                }
                WebKey::Escape => {
                    prevent_default();
                    stop_propagation();
                    end_edit(false);
                }
                _ => {}
            }
        };
        let move_from_keys = {
            let count = count.clone();
            let index = index.clone();
            let on_reorder = on_reorder.clone();
            move |event: KeyDownEvent| {
                let step = move_step_of(&event);
                if step == 0 {
                    return;
                }
                prevent_default();
                let Some(target) = target_of(index, step, count) else {
                    return;
                };
                on_reorder.call((index, target));
            }
        };
        let move_by = {
            let count = count.clone();
            let index = index.clone();
            let on_reorder = on_reorder.clone();
            move |step: isize| {
                let Some(target) = target_of(index, step, count) else {
                    return;
                };
                on_reorder.call((index, target));
            }
        };
        let key_id = item.id.clone();
        let handle_row_key_down = {
            let count = count.clone();
            let grabbed_at = grabbed_at.clone();
            let index = index.clone();
            let is_moving = is_moving.clone();
            let is_row_focused = is_row_focused.clone();
            move |event: KeyDownEvent| {
                let is_on_row = *is_row_focused.peek();
                if !is_on_row {
                    return;
                }
                let key = html::key_of(&event).to_string();
                let modifiers = event.keystroke.modifiers;
                let is_alt = modifiers.alt;
                let is_control = modifiers.control;
                let is_meta = modifiers.platform;
                let has_modifier = is_alt || is_control || is_meta;
                let grabbed = *grabbed_at.peek();
                let press = ReorderKeyPress {
                    key: &key,
                    has_modifier,
                    is_repeat: event.is_held,
                    is_grabbed: grabbed.is_some(),
                    is_right_to_left: IS_RIGHT_TO_LEFT,
                };
                let action = reorder_key_action(press, DragAxis::Y, index, count);
                let move_row = |target: usize| {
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
                prevent_default();
            }
        };
        let focus_id = item.id.clone();
        let is_tab_stop = tab_stop.as_deref() == Some(item.id.as_str());
        let place_word = place_word_of(index);
        let is_first = index == 0;
        let is_last = index + 1 == count;
        let text = item.text.clone();
        let text_label =
            format!("{place_word}: {text}. Edit it, or move it with Alt and the arrows");
        let more_label = format!("More for “{text}”");
        let remove_label = format!("Remove “{text}” from the queue");
        let ghost = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([ghost, Look::new().text_color(theme().muted_foreground)]);
        let button_text = item.text.clone();
        let menu_text = item.text.clone();
        let edit_from_button = {
            let draft = draft.clone();
            let is_editing = is_editing.clone();
            move |_: ClickEvent| open_edit(draft, is_editing, &button_text)
        };
        let edit_from_menu = {
            let draft = draft.clone();
            let is_editing = is_editing.clone();
            move |_: ClickEvent| open_edit(draft, is_editing, &menu_text)
        };
        let remove = move || on_remove.call(item_id.cloned());
        html::tag()
            .look(cn([card_look(), layer_look_of(drag.offset()), lift]))
            .tabindex((html::number(tab_index_of(is_tab_stop))) as i32)
            .on_mounted(move |event: FocusHandle| {
                row.set(Some(event));
            })
            .on_key_down(handle_row_key_down)
            .on_focus({
                let is_row_focused = is_row_focused.clone();
                move |_| is_row_focused.set(true)
            })
            .on_blur(move |_| is_row_focused.set(false))
            .on_focus_in(move |_| active.set(Some(focus_id.clone())))
            .on_focus_out(move |_| {
                let is_held = *is_moving.peek();
                if is_held {
                    return;
                }
                grabbed_at.set(None);
            })
            .child(
                html::tag()
                    .look(grip_look())
                    .data("aria-hidden", true)
                    .on_pointer_down({
                        let drag = drag.clone();
                        move |event: PointerEvent| drag.start(&mouse_down_of(&event))
                    })
                    .child(GripVerticalIcon::new().look(Look::new().size_4())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_9()
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(Swap::new().swap_key(place_word).content(move || place_word)),
            )
            .map(|parent| {
                if is_editing() {
                    return parent.child(
                        html::input()
                            .look(edit_field_look())
                            .value(draft())
                            .on_input(move |event: FormEvent| draft.set(event.value()))
                            .on_key_down(handle_field_keys)
                            .on_blur(move |_| end_edit(true))
                            .on_mounted(move |event: FocusHandle| {
                                spawn(async move {
                                    control::focus(&event);
                                });
                            })
                            .aria_label("Edit the queued prompt"),
                    );
                }
                parent.child(
                    html::button()
                        .look(text_button_look())
                        .on_click(edit_from_button)
                        .on_key_down(move_from_keys)
                        .on_mounted(move |event: FocusHandle| {
                            let should_focus = *wants_focus.peek();
                            if !should_focus {
                                return;
                            }
                            wants_focus.set(false);
                            spawn(async move {
                                control::focus(&event);
                            });
                        })
                        .aria_label(text_label)
                        .child(text),
                )
            })
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(trigger_look)
                            .aria_label(more_label)
                            .child(EllipsisIcon::new()),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().min_w_48())
                            .align(Align::End)
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(edit_from_menu)
                                    .child(PencilIcon::new())
                                    .child("Edit"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .disabled(is_first)
                                    .on_click({
                                        let move_by = move_by.clone();
                                        move |_| move_by(-1)
                                    })
                                    .child(ArrowUpIcon::new())
                                    .child("Move up")
                                    .child(DropdownMenuShortcut::new().child("Alt ↑")),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .disabled(is_last)
                                    .on_click(move |_| move_by(1))
                                    .child(ArrowDownIcon::new())
                                    .child("Move down")
                                    .child(DropdownMenuShortcut::new().child("Alt ↓")),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuItem::new()
                                    .variant(DropdownMenuItemVariant::Destructive)
                                    .on_click({
                                        let remove = remove.clone();
                                        move |_| remove()
                                    })
                                    .child(TrashIcon::new())
                                    .child("Remove from the queue"),
                            ),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(remove_label)
                    .on_click(move |_| remove())
                    .child(XIcon::new()),
            )
            .carried(drag)
            .carried(travel)
    }
}

struct PromptQueue {
    key: Key,
    queue: Signal<Vec<QueuedPrompt>>,
    is_paused: bool,
    group: TravelGroup,
    on_reorder: Callback<(usize, usize)>,
    on_edit: Callback<(String, String)>,
    on_remove: Callback<String>,
    on_send_next: Callback<()>,
}

component!(PromptQueue);

impl PromptQueue {
    #[track_caller]
    pub fn new(queue: Signal<Vec<QueuedPrompt>>, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            queue,
            is_paused: false,
            group,
            on_reorder: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_send_next: Callback::new(|_| {}),
        }
    }

    pub fn is_paused(mut self, is_paused: bool) -> Self {
        self.is_paused = is_paused;
        self
    }

    pub fn on_reorder(mut self, on_reorder: impl Fn((usize, usize)) + 'static) -> Self {
        self.on_reorder = Callback::new(on_reorder);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((String, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_send_next(mut self, on_send_next: impl Fn(()) + 'static) -> Self {
        self.on_send_next = Callback::new(on_send_next);
        self
    }
}

impl RenderOnce for PromptQueue {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            queue,
            is_paused,
            group,
            on_reorder,
            on_edit,
            on_remove,
            on_send_next,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let slide = use_layout_slide(window, cx);
        let area = use_drag_area(window, cx);
        let active = use_signal(window, cx, || None::<String>);
        let row_focus = use_signal(window, cx, || None::<String>);
        let items = queue();
        let reduce = should_reduce_motion();
        let transition = spring_of(reduce);
        let order = order_of(&items);
        slide.follow(&order, &transition, reduce);
        let count = items.len();
        let has_items = count > 0;
        let count_value = count as f64;
        let focused = active();
        let tab_stop = tab_stop_of(&items, focused.as_deref());
        AnimatedSize::new().when(has_items, |parent| {
            parent.child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5().pb_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_6()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .px_1(),
                            )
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
                                    .child(ListChecksIcon::new().look(Look::new().size_3p5()))
                                    .child(MotionNumber::new().value(count_value))
                                    .child(" queued")
                                    .when(is_paused, |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().warning_foreground),
                                                )
                                                .child(", paused"),
                                        )
                                    }),
                            )
                            .when(is_paused, |parent| {
                                parent.child(
                                    Button::new()
                                        .look(Look::new().h_6().px_2())
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| on_send_next.call(()))
                                        .child(PlayIcon::new())
                                        .child("Send next"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(cn([Look::new().flex().flex_col().gap_1p5(), Look::new()]))
                            .role(Role::List)
                            .aria_label("Queued prompts")
                            .children(items.into_iter().enumerate().map(|(index, item)| {
                                QueuedCard::new(item.clone(), queue, group, area, active, row_focus)
                                    .key(item.id.clone())
                                    .index(index)
                                    .count(count)
                                    .when_some(tab_stop.clone(), |parent, tab_stop| {
                                        parent.tab_stop(tab_stop)
                                    })
                                    .on_reorder({
                                        let on_reorder = on_reorder.clone();
                                        move |event| on_reorder.call(event)
                                    })
                                    .on_edit({
                                        let on_edit = on_edit.clone();
                                        move |event| on_edit.call(event)
                                    })
                                    .on_remove({
                                        let on_remove = on_remove.clone();
                                        move |event| on_remove.call(event)
                                    })
                            }))
                            .child(area.probe()),
                    ),
            )
        })
    }
}

struct UserBubble {
    key: Key,
    message: Message,
    group: TravelGroup,
}

component!(UserBubble);

impl UserBubble {
    #[track_caller]
    pub fn new(message: Message, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            message,
            group,
        }
    }
}

impl RenderOnce for UserBubble {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { message, group, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let travel_key = format!("prompt-{}", message.id);
        let bubble_group = group.part(&travel_key);
        let travel = use_travel(window, cx, bubble_group, BUBBLE_TRAVEL);
        let has_entered = use_entrance(window, cx);
        let should_land = message.came_from_queue && !should_reduce_motion();
        let is_above = should_land && !has_entered();
        let mut pose = scaled_to(1.0);
        if is_above {
            pose = scaled_to(LANDING_SCALE);
        }
        let landing = use_moving_look(window, cx, &pose, &LANDING, LANDING_DELAY, false);
        html::tag()
            .look(cn([bubble_look(), landing]))
            .child(div().look(Look::new().block()).child(message.text.clone()))
            .carried(travel)
    }
}

struct StreamingText {
    key: Key,
    message: Message,
    is_active: bool,
    on_progress: Callback<usize>,
    on_complete: Callback<()>,
}

component!(StreamingText);

impl StreamingText {
    #[track_caller]
    pub fn new(message: Message, is_active: bool) -> Self {
        Self {
            key: Key::here(),
            message,
            is_active,
            on_progress: Callback::new(|_| {}),
            on_complete: Callback::new(|_| {}),
        }
    }

    pub fn on_progress(mut self, on_progress: impl Fn(usize) + 'static) -> Self {
        self.on_progress = Callback::new(on_progress);
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(()) + 'static) -> Self {
        self.on_complete = Callback::new(on_complete);
        self
    }
}

impl RenderOnce for StreamingText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            message,
            is_active,
            on_progress,
            on_complete,
            ..
        } = self;

        let is_active = use_latest(window, cx, is_active);
        let words = words_of(&message.text);
        let total = words.len();
        let shown = use_signal(window, cx, || message.starts_at);
        use_cleanup_effect(window, cx, {
            let is_active = is_active.clone();
            let shown = shown.clone();
            let total = total.clone();
            move || {
                let is_on = is_active();
                let count = shown();
                if !is_on {
                    return;
                }
                let is_complete = count >= total;
                let tick = {
                    let is_complete = is_complete.clone();
                    let on_complete = on_complete.clone();
                    let shown = shown.clone();
                    move || {
                        if is_complete {
                            on_complete.call(());
                            return;
                        }
                        shown.with_mut(|current| *current += 1);
                    }
                };
                let delay = delay_of(is_complete);
                let timer = start_timeout(tick, delay);
                on_cleanup(move || timer.clear());
            }
        });
        use_effect(window, cx, {
            let shown = shown.clone();
            move || {
                let count = shown();
                on_progress.call(count);
            }
        });
        let count = shown();
        let end = count.min(total);
        let own_cursor_look = cursor_look_of(is_active());
        div()
            .look(answer_text_look())
            .children((0..end).map(|index| {
                div()
                    .id(index)
                    .look(word_look())
                    .child(word_text_of(&words, index))
            }))
            .child(div().look(own_cursor_look).data("aria-hidden", true))
    }
}

struct AssistantText {
    key: Key,
    message: Message,
    is_active: bool,
    on_progress: Callback<usize>,
    on_complete: Callback<()>,
}

component!(AssistantText);

impl AssistantText {
    #[track_caller]
    pub fn new(message: Message, is_active: bool) -> Self {
        Self {
            key: Key::here(),
            message,
            is_active,
            on_progress: Callback::new(|_| {}),
            on_complete: Callback::new(|_| {}),
        }
    }

    pub fn on_progress(mut self, on_progress: impl Fn(usize) + 'static) -> Self {
        self.on_progress = Callback::new(on_progress);
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(()) + 'static) -> Self {
        self.on_complete = Callback::new(on_complete);
        self
    }
}

impl RenderOnce for AssistantText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            message,
            is_active,
            on_progress,
            on_complete,
            ..
        } = self;

        let is_active = use_latest(window, cx, is_active);
        if message.status == MessageStatus::Streaming {
            return StreamingText::new(message, is_active())
                .on_progress(move |event| on_progress.call(event))
                .on_complete(move |event| on_complete.call(event))
                .into_any_element();
        }
        let is_stopped = message.status == MessageStatus::Stopped;
        let words = words_of(&message.text);
        let spoken = (0..words.len()).map(|index| div().child(word_text_of(&words, index)));
        div()
            .look(answer_text_look())
            .children(spoken)
            .when(is_stopped, |parent| {
                parent.child(
                    Badge::new()
                        .look(Look::new().ml_1p5())
                        .variant(BadgeVariant::Secondary)
                        .child("Stopped"),
                )
            })
            .into_any_element()
    }
}

struct ThreadRow {
    key: Key,
    message: Message,
    group: TravelGroup,
    is_active: bool,
    on_progress: Callback<usize>,
    on_complete: Callback<()>,
}

component!(ThreadRow);

impl ThreadRow {
    #[track_caller]
    pub fn new(message: Message, group: TravelGroup, is_active: bool) -> Self {
        Self {
            key: Key::here(),
            message,
            group,
            is_active,
            on_progress: Callback::new(|_| {}),
            on_complete: Callback::new(|_| {}),
        }
    }

    pub fn on_progress(mut self, on_progress: impl Fn(usize) + 'static) -> Self {
        self.on_progress = Callback::new(on_progress);
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(()) + 'static) -> Self {
        self.on_complete = Callback::new(on_complete);
        self
    }
}

impl RenderOnce for ThreadRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            message,
            group,
            is_active,
            on_progress,
            on_complete,
            ..
        } = self;

        let is_active = use_latest(window, cx, is_active);
        if message.role == RoleName::User {
            return UserBubble::new(message, group).into_any_element();
        }
        AssistantText::new(message, is_active())
            .on_progress(move |event| on_progress.call(event))
            .on_complete(move |event| on_complete.call(event))
            .into_any_element()
    }
}

pub struct Prompt09 {
    key: Key,
}

component!(Prompt09);
ndekoui_gpui::default_new!(Prompt09);

#[allow(dead_code)]
impl Prompt09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let messages = use_signal(window, cx, seed_messages);
        let queue = use_signal(window, cx, seed_queue);
        let is_paused = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, String::new);
        let announcement = use_signal(window, cx, String::new);
        let has_acted = use_signal(window, cx, || false);
        let sticks_to_bottom = use_hook(window, cx, || CopyValue::new(true));
        let shown_words = use_hook(window, cx, || CopyValue::new(SEED_WORDS));
        let id_counter = use_hook(window, cx, || CopyValue::new(0_usize));
        let group = use_travel_group(window, cx);
        let is_visible = use_document_visible(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let thread_mark = use_id(window, cx);
        let is_thread_mounted = use_signal(window, cx, || false);
        let thread_shown_mark = is_thread_mounted().then(|| thread_mark.clone());
        let thread_selector = format!("[data-ndekoui-thread=\"{thread_mark}\"]");
        let current_draft = draft();
        let autosize = use_autosize(window, cx, &current_draft, MAX_FIELD_HEIGHT);
        let streaming = streaming_of(&messages.read());
        let is_answering = streaming.is_some();
        let has_text = has_text_of(&current_draft);
        let is_queue_empty = queue.read().is_empty();
        let is_finished = !is_answering && is_queue_empty;
        let stick_to_bottom = use_callback(window, cx, {
            let sticks_to_bottom = sticks_to_bottom.clone();
            move |()| {
                let sticks = *sticks_to_bottom.peek();
                if !sticks {
                    return;
                }
                page::scroll_to_end_on(&thread_selector, false);
            }
        });
        use_effect(window, cx, {
            let is_thread_mounted = is_thread_mounted.clone();
            let messages = messages.clone();
            let stick_to_bottom = stick_to_bottom.clone();
            move || {
                let has_mounted = is_thread_mounted();
                let has_messages = !messages.read().is_empty();
                let can_stick = has_mounted && has_messages;
                if !can_stick {
                    return;
                }
                stick_to_bottom.call(());
            }
        });
        let follow_answer = use_callback(window, cx, {
            let shown_words = shown_words.clone();
            move |count: usize| {
                shown_words.set(count);
                stick_to_bottom.call(());
            }
        });
        let send_now = use_callback(window, cx, {
            let messages = messages.clone();
            let sticks_to_bottom = sticks_to_bottom.clone();
            move |(item, came_from_queue): (QueuedPrompt, bool)| {
                sticks_to_bottom.set(true);
                let sent = prompt_messages_of(&item, came_from_queue);
                messages.with_mut(|current| current.extend(sent));
            }
        });
        let complete_answer = use_callback(window, cx, {
            let announcement = announcement.clone();
            let is_paused = is_paused.clone();
            let messages = messages.clone();
            let queue = queue.clone();
            move |()| {
                let finished = finished_of(&messages.peek(), MessageStatus::Done, None);
                let first = queue.peek().first().cloned();
                let paused = *is_paused.peek();
                let Some(next) = continuing_of(first, paused) else {
                    messages.set(finished);
                    announcement.set(String::from("Answer finished"));
                    return;
                };
                let rest = rest_of(&queue.peek());
                queue.set(rest);
                let sent = prompt_messages_of(&next, true);
                let mut thread = finished;
                thread.extend(sent);
                messages.set(thread);
                announcement.set(format!(
                    "Answer finished. Sent the next prompt: {}",
                    next.text
                ));
            }
        });
        let submit = use_callback(window, cx, {
            let announcement = announcement.clone();
            let draft = draft.clone();
            let messages = messages.clone();
            let queue = queue.clone();
            let send_now = send_now.clone();
            move |()| {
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
            }
        });
        let stop = use_callback(window, cx, {
            let announcement = announcement.clone();
            let is_paused = is_paused.clone();
            let messages = messages.clone();
            let queue = queue.clone();
            move |()| {
                let current = streaming_of(&messages.peek());
                let Some(current) = current else {
                    return;
                };
                let words = words_of(&current.text);
                let count = *shown_words.peek();
                let shown_text = shown_text_of(&words, count);
                let stopped =
                    finished_of(&messages.peek(), MessageStatus::Stopped, Some(&shown_text));
                messages.set(stopped);
                let queued = queue.peek().len();
                is_paused.set(queued > 0);
                announcement.set(stop_message_of(queued));
            }
        });
        let send_next = use_callback(window, cx, {
            let announcement = announcement.clone();
            let is_paused = is_paused.clone();
            let queue = queue.clone();
            move |()| {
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
            }
        });
        let press_key = use_callback(window, cx, {
            let draft = draft.clone();
            let messages = messages.clone();
            let stop = stop.clone();
            let submit = submit.clone();
            move |()| {
                let is_under_way = streaming_of(&messages.peek()).is_some();
                let has_draft = has_text_of(&draft.peek());
                let is_stop = is_under_way && !has_draft;
                if is_stop {
                    stop.call(());
                    return;
                }
                submit.call(());
            }
        });
        let edit_queued = use_callback(window, cx, {
            let announcement = announcement.clone();
            let queue = queue.clone();
            move |(id, text): (String, String)| {
                queue.with_mut(|items| with_text(items, &id, &text));
                announcement.set(String::from("Queued prompt saved"));
            }
        });
        let remove_queued = use_callback(window, cx, {
            let announcement = announcement.clone();
            let is_paused = is_paused.clone();
            let queue = queue.clone();
            move |id: String| {
                let removed = text_of(&queue.peek(), &id);
                let rest = without(&queue.peek(), &id);
                let is_empty = rest.is_empty();
                queue.set(rest);
                if is_empty {
                    is_paused.set(false);
                }
                announcement.set(format!("Removed from the queue: {removed}"));
            }
        });
        let reorder = use_callback(window, cx, {
            let announcement = announcement.clone();
            let queue = queue.clone();
            move |(from, to): (usize, usize)| {
                let next = moved(&queue.peek(), from, to);
                let first = next.first().map(|item| item.text.clone());
                queue.set(next);
                let Some(text) = first else {
                    return;
                };
                announcement.set(format!("Next up: {text}"));
            }
        });
        let handle_field_keys = move |event: KeyDownEvent| {
            if !is_send_key(&event) {
                return;
            }
            prevent_default();
            submit.call(());
        };
        let handle_escape = {
            let messages = messages.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let is_under_way = streaming_of(&messages.peek()).is_some();
                let is_stoppable = is_escape && is_under_way;
                if !is_stoppable {
                    return;
                }
                prevent_default();
                stop.call(());
            }
        };
        let restart = use_callback(window, cx, {
            let announcement = announcement.clone();
            let is_paused = is_paused.clone();
            let messages = messages.clone();
            let queue = queue.clone();
            let sticks_to_bottom = sticks_to_bottom.clone();
            move |()| {
                messages.set(seed_messages());
                queue.set(seed_queue());
                is_paused.set(false);
                announcement.set(String::new());
                sticks_to_bottom.set(true);
            }
        });
        let replay = use_callback(window, cx, {
            let announcement = announcement.clone();
            let restart = restart.clone();
            move |()| {
                restart.call(());
                announcement.set(String::from("The demo starts again"));
            }
        });
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || restart.call(()))
            .enabled(is_finished);
        let autoplay = use_autoplay(window, cx, Vec::new(), options);
        let kept = use_kept_height(window, cx);
        let is_streaming = use_memo(window, cx, {
            let autoplay = autoplay.clone();
            let has_acted = has_acted.clone();
            move || {
                let plays_alone = !should_reduce_motion();
                let can_stream = plays_alone || has_acted();
                let is_in_view = autoplay.is_in_view();
                let is_on_screen = is_in_view && is_visible();
                is_on_screen && can_stream
            }
        });
        let is_active = is_streaming;
        let key_label = send_label_of(is_answering, has_text);
        let key_glyph = key_glyph_of(is_answering, has_text);
        let is_key_enabled = is_answering || has_text;
        let is_key_disabled = !is_key_enabled;
        let is_quiet = !has_acted();
        let spoken = announcement();
        let message = spoken_unless(is_quiet, &spoken).to_string();
        let thread = messages();
        let paused = is_paused();
        html::tag()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .on_pointer_down({
                let has_acted = has_acted.clone();
                move |_| has_acted.set(true)
            })
            .on_key_down(move |_| has_acted.set(true))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .flex_col()
                            .rounded(theme().radius_xl)
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_64()
                                    .flex_col()
                                    .gap_3()
                                    .overflow_y_scroll()
                                    .p_3(),
                            )
                            .when_some(thread_shown_mark, |parent, mark| {
                                parent.data(format!("ndekoui-thread={}", mark), true)
                            })
                            .on_mounted(move |_| is_thread_mounted.set(true))
                            .on_scroll(move |event: ScrollEvent| {
                                let client_height = f64::from(event.client_height());
                                let scroll_height = f64::from(event.scroll_height());
                                let bottom = event.scroll_top() + client_height;
                                let distance = scroll_height - bottom;
                                sticks_to_bottom.set(distance < STICK_DISTANCE);
                            })
                            .children(thread.into_iter().map(|item| {
                                ThreadRow::new(item.clone(), group, is_active())
                                    .key(item.id.clone())
                                    .on_progress({
                                        let follow_answer = follow_answer.clone();
                                        move |event| follow_answer.call(event)
                                    })
                                    .on_complete({
                                        let complete_answer = complete_answer.clone();
                                        move |event| complete_answer.call(event)
                                    })
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().px_2().pt_1().pb_2())
                            .child(
                                PromptQueue::new(queue, group)
                                    .is_paused(paused)
                                    .on_reorder(move |event| reorder.call(event))
                                    .on_edit(move |event| edit_queued.call(event))
                                    .on_remove(move |event| remove_queued.call(event))
                                    .on_send_next(move |event| send_next.call(event)),
                            )
                            .child(
                                html::tag()
                                    .look(composer_look())
                                    .on_key_down(handle_escape)
                                    .child(
                                        html::textarea()
                                            .look(cn([control_recipe(), field_look()]))
                                            .value(current_draft)
                                            .on_input(move |event: FormEvent| {
                                                draft.set(event.value())
                                            })
                                            .rows(1)
                                            .aria_label("Message")
                                            .placeholder(placeholder_of(is_answering))
                                            .data(autosize.data_name(), true)
                                            .grows_to(autosize.grows_to())
                                            .on_key_down(handle_field_keys),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Icon)
                                            .aria_label(key_label)
                                            .disabled(is_key_disabled)
                                            .focusable_when_disabled(true)
                                            .on_click(move |_| press_key.call(()))
                                            .child(
                                                Swap::new()
                                                    .swap_key(glyph_key_of(key_glyph))
                                                    .content(move || glyph_view_of(key_glyph)),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(hint_of(is_answering)),
                    )
                    .child(
                        ReplayButton::new()
                            .is_shown(is_finished)
                            .on_replay(move |()| replay.call(()))
                            .label("Start over"),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
