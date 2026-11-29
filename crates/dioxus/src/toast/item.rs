//! One toast of a stack: it measures itself and slides in, keeps its place
//! as newer toasts arrive, closes after its time unless the stack is open,
//! follows a swipe and leaves.

use dioxus::core::{Task, spawn_forever};
use dioxus::document::{Eval, EvalError};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::toast::{
    CLOSE_BUTTON_ARIA_LABEL, Swipe, SwipeAmount, SwipeDirections, SwipeEnd, SwipeOut,
    TIME_BEFORE_UNMOUNT_MS, ToastHeight, ToastPlace, ToastPosition, ToastTimer, ToastType,
    add_height, closes_on_its_own, height_index, remove_height, set_height, toast_duration,
    toast_offset, toast_style,
};
use serde::Deserialize;

use super::store::ToastRecord;
use super::toaster::{Stack, StackConfig, ToastEntry};
use super::{ToastCallback, ToastClassNames, ToastIcon, ToastView};
use crate::icons::XIcon;
use crate::time::{now_ms, wait_ms};
use crate::use_id;

/// The script that measures the toast and keeps the pointer on it.
const SCRIPT: &str = include_str!("toast.js");

/// What the toast's script sends.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum ToastEvent {
    /// The toast's height.
    Height { value: f64 },
    /// A press on the toast, and whether its target is a button.
    Press {
        #[serde(rename = "onButton")]
        on_button: bool,
    },
}
/// What asks the script to measure the toast again.
const MEASURE: &str = "measure";
/// What stops the script.
const CLOSE: &str = "close";

fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

/// How many toasts of the stack ask for the same position as this one.
fn count_of(entries: &[ToastEntry], position: Option<ToastPosition>) -> usize {
    let mut count = 0;
    for entry in entries {
        let is_same = entry.record.options.position == position;
        if is_same {
            count += 1;
        }
    }
    count
}

fn heights_of(heights: &[ToastHeight], position: Option<ToastPosition>) -> Vec<ToastHeight> {
    let mut kept = Vec::new();
    for height in heights {
        let is_same = height.position == position;
        if is_same {
            kept.push(height.clone());
        }
    }
    kept
}

/// The offset the style shows: the one saved as the toast left, once it
/// has.
fn shown_offset(is_removed: bool, offset_before_remove: f64, offset: f64) -> f64 {
    if is_removed {
        return offset_before_remove;
    }
    offset
}

/// Class names joined with spaces, the empty and missing ones left out.
fn join_classes(parts: &[Option<&str>]) -> String {
    let mut classes = Vec::new();
    for part in parts.iter().flatten() {
        let is_empty = part.is_empty();
        if !is_empty {
            classes.push(*part);
        }
    }
    classes.join(" ")
}

/// A part's class from the stack's class names and from the toast's own.
fn part_classes(
    config: &StackConfig,
    record: &ToastRecord,
    part: fn(&ToastClassNames) -> Option<&str>,
) -> String {
    let stack_names = config.defaults.class_names.as_ref();
    let own_names = record.options.class_names.as_ref();
    let stack_class = stack_names.and_then(part);
    let own_class = own_names.and_then(part);
    join_classes(&[stack_class, own_class])
}

fn toast_classes(config: &StackConfig, record: &ToastRecord) -> String {
    let stack_names = config.defaults.class_names.as_ref();
    let own_names = record.options.class_names.as_ref();
    let kind = record.kind;
    let parts = [
        config.defaults.class.as_deref(),
        record.options.class.as_deref(),
        stack_names.and_then(|names| names.toast.as_deref()),
        own_names.and_then(|names| names.toast.as_deref()),
        stack_names.and_then(|names| names.of_kind(kind)),
        own_names.and_then(|names| names.of_kind(kind)),
    ];
    join_classes(&parts)
}

fn description_classes(config: &StackConfig, record: &ToastRecord) -> String {
    let stack_names = config.defaults.class_names.as_ref();
    let own_names = record.options.class_names.as_ref();
    let parts = [
        config.defaults.description_class.as_deref(),
        record.options.description_class.as_deref(),
        stack_names.and_then(|names| names.description.as_deref()),
        own_names.and_then(|names| names.description.as_deref()),
    ];
    join_classes(&parts)
}

/// `data-invert`: the toast's own when on, else the stack's.
fn invert_of(own: Option<bool>, stack: Option<bool>) -> Option<bool> {
    let is_own_on = own == Some(true);
    if is_own_on {
        return own;
    }
    stack
}

/// A close timer's delay: the browser's timer holds at most `i32::MAX`.
fn delay_of(delay: f64) -> u64 {
    let longest = f64::from(i32::MAX);
    let clamped = delay.clamp(0.0, longest);
    clamped as u64
}

fn call_back(callback: Option<&ToastCallback>, id: &ndekoui_core::toast::ToastId) {
    if let Some(callback) = callback {
        callback(id);
    }
}

/// What the close timer's effect follows.
#[derive(Clone, Copy, PartialEq)]
struct Timing {
    is_expanded: bool,
    is_interacting: bool,
    is_page_shown: bool,
    revision: u64,
}

/// One toast's state, which its handlers, effects and script share.
#[derive(Clone, Copy)]
struct ToastState {
    stack: Stack,
    latest: CopyValue<ToastRecord>,
    mounted: Signal<bool>,
    removed: Signal<bool>,
    swipe: Signal<Swipe>,
    swipe_amount: Signal<Option<SwipeAmount>>,
    /// Its `data-swiped`, one task behind the swipe, as sonner renders it
    /// after the browser has handled the move: turned on within the move,
    /// its `user-select: none` makes WebKit select the toast's text sooner,
    /// and the selection stops the swipe one move early.
    shown_swiped: Signal<bool>,
    offset_before_remove: Signal<f64>,
    initial_height: Signal<f64>,
    offset: CopyValue<f64>,
    timer: CopyValue<ToastTimer>,
    close_task: CopyValue<Option<Task>>,
    press_on_button: CopyValue<bool>,
    script: CopyValue<Option<Eval>>,
}

impl ToastState {
    /// Starts the script, once the toast is on the page.
    fn open(mut self, mark: String) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let page = document::eval(SCRIPT);
        let _ = page.send(mark);
        self.script.set(Some(page));
        spawn(follow_page(self, page));
    }

    fn send(self, message: &str) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(message);
    }

    /// The script measured the toast: at first it takes its place in the
    /// stack and slides in, then its place follows its height.
    fn measured(mut self, height: f64) {
        self.initial_height.set(height);
        let (id, position) = self
            .latest
            .with(|record| (record.id.clone(), record.options.position));
        let entry = ToastHeight {
            id,
            height,
            position,
        };
        let mut heights = self.stack.heights;
        let was_mounted = *self.mounted.peek();
        if was_mounted {
            set_height(&mut heights.write(), entry);
            return;
        }
        add_height(&mut heights.write(), entry);
        self.mounted.set(true);
    }

    /// The toast leaves: it keeps its offset, gives its place up, and goes
    /// once its exit has played.
    fn delete(mut self) {
        self.removed.set(true);
        let offset = *self.offset.peek();
        self.offset_before_remove.set(offset);
        let id = self.latest.with(|record| record.id.clone());
        let mut heights = self.stack.heights;
        remove_height(&mut heights.write(), &id);
        let stack = self.stack;
        spawn_forever(async move {
            wait_ms(TIME_BEFORE_UNMOUNT_MS).await;
            stack.remove_toast(&id);
        });
    }

    fn call_on_dismiss(self) {
        let record = self.latest.cloned();
        call_back(record.options.on_dismiss.as_ref(), &record.id);
    }

    fn close(self) {
        let is_dismissible = self.is_dismissible();
        if !is_dismissible {
            return;
        }
        self.delete();
        self.call_on_dismiss();
    }

    fn is_dismissible(self) -> bool {
        self.latest
            .with(|record| record.options.dismissible != Some(false))
    }

    fn cancel_close(mut self) {
        let task = self.close_task.try_peek().map(|task| *task);
        let Ok(Some(task)) = task else {
            return;
        };
        task.cancel();
        self.close_task.set(None);
    }

    /// The close timer, paused while the stack is open or pressed, or the
    /// page hidden.
    fn follow_timer(mut self, timing: Timing) {
        self.cancel_close();
        let (kind, own_duration) = self
            .latest
            .with(|record| (record.kind, record.options.duration));
        let closes = closes_on_its_own(kind, own_duration);
        if !closes {
            return;
        }
        let now = now_ms();
        let is_paused = timing.is_expanded || timing.is_interacting || !timing.is_page_shown;
        if is_paused {
            self.timer.write().pause(now);
            return;
        }
        let delay = self.timer.write().start(now);
        let Some(delay) = delay else {
            return;
        };
        let task = spawn(async move {
            wait_ms(delay_of(delay)).await;
            self.close_on_its_own();
        });
        self.close_task.set(Some(task));
    }

    fn close_on_its_own(self) {
        let record = self.latest.cloned();
        call_back(record.options.on_auto_close.as_ref(), &record.id);
        self.delete();
    }

    /// Dismissed through `dismiss`.
    fn follow_delete(self, should_delete: bool) {
        let is_removed = *self.removed.peek();
        if !should_delete || is_removed {
            return;
        }
        self.delete();
        self.call_on_dismiss();
    }

    /// The script saw a press on the toast, and whether its target is a
    /// button: as in sonner, a press on a button starts no swipe, whether
    /// the button is the toast's own or one of a custom toast's. On the
    /// web the toast's handler has already started the swipe, which the
    /// press on a button drops before the next frame. Where Rust runs
    /// outside the webview the word may come first, and the coming press
    /// reads it.
    fn pressed(mut self, on_button: bool) {
        let is_tracking = self.swipe.peek().is_tracking();
        if !is_tracking {
            self.press_on_button.set(on_button);
            return;
        }
        if !on_button {
            return;
        }
        let mut next = *self.swipe.peek();
        next.drag_end();
        self.set_swipe(next);
    }

    fn set_swipe(mut self, next: Swipe) {
        let is_same = *self.swipe.peek() == next;
        if !is_same {
            self.swipe.set(next);
        }
    }

    fn pointer_down(mut self, event: &PointerEvent) {
        let on_button = *self.press_on_button.peek();
        self.press_on_button.set(false);
        let is_right_button = event.trigger_button() == Some(MouseButton::Secondary);
        if is_right_button {
            return;
        }
        let is_loading = self
            .latest
            .with(|record| record.kind == Some(ToastType::Loading));
        if is_loading || !self.is_dismissible() {
            return;
        }
        let offset = *self.offset.peek();
        self.offset_before_remove.set(offset);
        let point = event.client_coordinates();
        let now = now_ms();
        let mut next = *self.swipe.peek();
        next.press(point.x, point.y, now, on_button);
        self.set_swipe(next);
    }

    fn pointer_up(mut self, directions: SwipeDirections) {
        let is_leaving = self.swipe.peek().out().is_some();
        if is_leaving || !self.is_dismissible() {
            return;
        }
        let now = now_ms();
        let mut next = *self.swipe.peek();
        let end = next.release(now, directions);
        self.set_swipe(next);
        self.show_swiped();
        match end {
            SwipeEnd::Dismiss(_) => {
                let offset = *self.offset.peek();
                self.offset_before_remove.set(offset);
                self.call_on_dismiss();
                self.delete();
            }
            SwipeEnd::Reset => self.swipe_amount.set(Some(SwipeAmount::default())),
            SwipeEnd::Ignored => {}
        }
    }

    fn pointer_move(mut self, event: &PointerEvent, directions: SwipeDirections) {
        let is_tracking = self.swipe.peek().is_tracking();
        if !is_tracking || !self.is_dismissible() {
            return;
        }
        let has_selection = *self.stack.has_selection.peek();
        let point = event.client_coordinates();
        let mut next = *self.swipe.peek();
        let moved = next.drag(point.x, point.y, directions, has_selection);
        self.set_swipe(next);
        if let Some(amount) = moved {
            self.swipe_amount.set(Some(amount));
        }
        let is_shown = *self.shown_swiped.peek();
        let turns_on = next.is_swiped() && !is_shown;
        if turns_on {
            spawn(async move {
                wait_ms(0).await;
                self.show_swiped();
            });
        }
    }

    fn show_swiped(mut self) {
        let is_swiped = self.swipe.peek().is_swiped();
        let is_shown = *self.shown_swiped.peek();
        if is_swiped != is_shown {
            self.shown_swiped.set(is_swiped);
        }
    }

    fn drag_end(self) {
        let mut next = *self.swipe.peek();
        next.drag_end();
        self.set_swipe(next);
    }

    /// The toast is gone: its timer, its place and its script go too.
    fn forget(self) {
        self.cancel_close();
        let id = self.latest.try_peek().map(|record| record.id.clone());
        let mut heights = self.stack.heights;
        if let Ok(id) = id {
            let _ = heights
                .try_write()
                .map(|mut heights| remove_height(&mut heights, &id));
        }
        self.send(CLOSE);
    }
}

/// Reads the script's heights and presses for as long as the toast lives.
async fn follow_page(state: ToastState, mut page: Eval) {
    loop {
        let received = page.recv::<ToastEvent>().await;
        match received {
            Ok(ToastEvent::Height { value }) => state.measured(value),
            Ok(ToastEvent::Press { on_button }) => state.pressed(on_button),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// One toast of a stack: sonner's `Toast`.
#[component]
pub(super) fn ToastItem(entry: ToastEntry, index: usize, position: ToastPosition) -> Element {
    let stack = use_context::<Stack>();
    let mark = use_id();
    let ToastEntry { record, delete } = entry;
    let own_position = record.options.position;
    let count = stack
        .filtered
        .with(|entries| count_of(entries, own_position));
    let heights = stack
        .heights
        .with(|heights| heights_of(heights, own_position));
    let height_index = height_index(&heights, &record.id);
    let config = stack.config;
    let gap = config.with(|config| config.gap);
    let offset = toast_offset(&heights, height_index, gap);
    let stack_duration = config.with(|config| config.duration);
    let duration = toast_duration(record.options.duration, stack_duration);
    let own_directions = config.with(|config| config.swipe_directions);
    let swipe_directions = own_directions.unwrap_or_else(|| SwipeDirections::of_position(position));

    let mut latest = use_hook(|| CopyValue::new(record.clone()));
    latest.set(record.clone());
    let mut current_offset = use_hook(|| CopyValue::new(offset));
    current_offset.set(offset);
    let state = ToastState {
        stack,
        latest,
        mounted: use_signal(|| false),
        removed: use_signal(|| false),
        swipe: use_signal(Swipe::default),
        swipe_amount: use_signal(|| None),
        shown_swiped: use_signal(|| false),
        offset_before_remove: use_signal(|| 0.0),
        initial_height: use_signal(|| 0.0),
        offset: current_offset,
        timer: use_hook(|| CopyValue::new(ToastTimer::new(duration))),
        close_task: use_hook(|| CopyValue::new(None)),
        press_on_button: use_hook(|| CopyValue::new(false)),
        script: use_hook(|| CopyValue::new(None)),
    };

    // Effects run once the page has the render, and never on the server.
    let follow_duration = use_reactive((&duration,), move |(duration,)| {
        let mut timer = state.timer;
        timer.write().set_duration(duration);
    });
    use_effect(follow_duration);
    // Measured again when its content changes.
    let is_mounted = (state.mounted)();
    let remeasure = use_reactive((&is_mounted, &record.revision), move |(is_mounted, _)| {
        if is_mounted {
            state.send(MEASURE);
        }
    });
    use_effect(remeasure);
    let timing = Timing {
        is_expanded: (stack.expanded)(),
        is_interacting: (stack.interacting)(),
        is_page_shown: (stack.is_page_shown)(),
        revision: record.revision,
    };
    let follow_timer = use_reactive((&timing,), move |(timing,)| state.follow_timer(timing));
    use_effect(follow_timer);
    let follow_delete = use_reactive((&delete,), move |(should_delete,)| {
        state.follow_delete(should_delete);
    });
    use_effect(follow_delete);
    use_drop(move || state.forget());

    let is_removed = (state.removed)();
    let shown = shown_offset(is_removed, (state.offset_before_remove)(), offset);
    let expands_always = config.with(|config| config.expand);
    let keeps_height = !expands_always;
    let height = (state.initial_height)();
    let place = ToastPlace {
        index,
        count,
        offset: shown,
        initial_height: keeps_height.then_some(height),
    };
    let stack_style = config.with(|config| config.defaults.style.clone());
    let own_style = record.options.style.clone();
    let mut caller_styles = Vec::new();
    if let Some(stack_style) = &stack_style {
        caller_styles.push(stack_style.as_str());
    }
    if let Some(own_style) = &own_style {
        caller_styles.push(own_style.as_str());
    }
    let mut style = toast_style(place, &caller_styles);
    if let Some(amount) = (state.swipe_amount)() {
        let swipe_x = amount.x_value();
        let swipe_y = amount.y_value();
        let swipe_style = format!(";--swipe-amount-x:{swipe_x};--swipe-amount-y:{swipe_y}");
        style.push_str(&swipe_style);
    }

    let swipe = (state.swipe)();
    let swipe_out = swipe.out();
    let is_custom = record.custom.is_some();
    let own_unstyled = record.options.unstyled == Some(true);
    let stack_unstyled = config.with(|config| config.defaults.unstyled == Some(true));
    let is_unstyled = is_custom || own_unstyled || stack_unstyled;
    let stack_colors = config.with(|config| config.rich_colors);
    let rich_colors = record.options.rich_colors.or(stack_colors);
    let stack_invert = config.with(|config| config.invert);
    let invert = invert_of(record.options.invert, stack_invert);
    let is_open = (stack.expanded)();
    let opens_on_mount = expands_always && is_mounted;
    let is_expanded = is_open || opens_on_mount;
    let visible_toasts = config.with(|config| config.visible_toasts);
    let is_visible = index < visible_toasts;
    let is_dismissible = record.options.dismissible != Some(false);

    let (classes, content_class, title_class) = config.with(|config| {
        let classes = toast_classes(config, &record);
        let content = part_classes(config, &record, |names| names.content.as_deref());
        let title = part_classes(config, &record, |names| names.title.as_deref());
        (classes, content, title)
    });
    let close_button = config.with(|config| close_button_view(config, &record, state));
    let icon = config.with(|config| icon_view(config, &record));
    let title = title_view(&record);
    let description = config.with(|config| description_view(config, &record));
    let cancel = config.with(|config| cancel_view(config, &record, state));
    let action = config.with(|config| action_view(config, &record, state));
    let script_mark = mark.clone();

    rsx! {
        li {
            tabindex: "0",
            class: classes,
            "data-sonner-toast": "",
            "data-rich-colors": rich_colors.map(bool_text),
            "data-styled": bool_text(!is_unstyled),
            "data-mounted": bool_text(is_mounted),
            "data-promise": bool_text(record.is_promise),
            "data-swiped": bool_text((state.shown_swiped)()),
            "data-removed": bool_text(is_removed),
            "data-visible": bool_text(is_visible),
            "data-y-position": position.y(),
            "data-x-position": position.x(),
            "data-index": "{index}",
            "data-front": bool_text(index == 0),
            "data-swiping": bool_text(swipe.is_swiping()),
            "data-dismissible": bool_text(is_dismissible),
            "data-type": record.kind.map(ToastType::as_str),
            "data-invert": invert.map(bool_text),
            "data-swipe-out": bool_text(swipe_out.is_some()),
            "data-swipe-direction": swipe_out.map(SwipeOut::as_str),
            "data-expanded": bool_text(is_expanded),
            "data-testid": record.options.test_id.clone(),
            "data-ndekoui-toast": mark,
            style,
            onmounted: move |_| state.open(script_mark.clone()),
            ondragend: move |_| state.drag_end(),
            onpointerdown: move |event| state.pointer_down(&event),
            onpointerup: move |_| state.pointer_up(swipe_directions),
            onpointermove: move |event| state.pointer_move(&event, swipe_directions),
            {close_button}
            {icon}
            div { "data-content": "", class: content_class,
                div { "data-title": "", class: title_class, {title} }
                {description}
            }
            {cancel}
            {action}
        }
    }
}

fn close_button_view(config: &StackConfig, record: &ToastRecord, state: ToastState) -> Element {
    let has_close_button = record.options.close_button.unwrap_or(config.close_button);
    let is_custom = record.custom.is_some();
    let is_loading = record.kind == Some(ToastType::Loading);
    let shows = has_close_button && !is_custom && !is_loading;
    if !shows {
        return VNode::empty();
    }
    let label = config.defaults.close_button_aria_label.clone();
    let label = label.unwrap_or_else(|| CLOSE_BUTTON_ARIA_LABEL.into());
    let class = part_classes(config, record, |names| names.close_button.as_deref());
    let glyph = match &config.icons.close {
        Some(glyph) => glyph(),
        None => rsx! {
            XIcon { size: 12.0, stroke_width: 1.5 }
        },
    };
    rsx! {
        button {
            "aria-label": label,
            "data-disabled": "false",
            "data-close-button": "true",
            class,
            onclick: move |_| state.close(),
            {glyph}
        }
    }
}

/// The toast's icon: a loader while it waits, then its own icon or its
/// kind's. A promise's toast keeps the loader, hidden, once it settles.
fn icon_view(config: &StackConfig, record: &ToastRecord) -> Element {
    let own_icon = record.options.icon.clone().unwrap_or_default();
    let is_hidden = matches!(own_icon, ToastIcon::Hidden);
    let own_view = match own_icon {
        ToastIcon::View(view) => Some(view),
        ToastIcon::Kind | ToastIcon::Hidden => None,
    };
    let has_kind = record.kind.is_some();
    let has_own = own_view.is_some();
    let has_slot = has_kind || has_own || record.is_promise;
    if !has_slot || is_hidden {
        return VNode::empty();
    }
    let is_loading = record.kind == Some(ToastType::Loading);
    let loader = loader_view(config, record, is_loading, own_view.as_ref());
    let mut icon = VNode::empty();
    if !is_loading {
        let kind_icon = config.icons.of_kind(record.kind).cloned();
        let shown = own_view.or(kind_icon);
        if let Some(view) = shown {
            icon = view();
        }
    }
    let class = part_classes(config, record, |names| names.icon.as_deref());
    rsx! {
        div { "data-icon": "", class,
            {loader}
            {icon}
        }
    }
}

fn loader_view(
    config: &StackConfig,
    record: &ToastRecord,
    is_loading: bool,
    own_view: Option<&ToastView>,
) -> Element {
    if is_loading && let Some(own_view) = own_view {
        return own_view();
    }
    let shows_loader = is_loading || record.is_promise;
    if !shows_loader {
        return VNode::empty();
    }
    let Some(loading_icon) = config.icons.loading.as_ref() else {
        return VNode::empty();
    };
    let loader_class = part_classes(config, record, |names| names.loader.as_deref());
    let class = join_classes(&[Some(loader_class.as_str()), Some("sonner-loader")]);
    let glyph = loading_icon();
    rsx! {
        div { class, "data-visible": bool_text(is_loading), {glyph} }
    }
}

/// A custom toast's view, else its title.
fn title_view(record: &ToastRecord) -> Element {
    if let Some(custom) = &record.custom {
        return custom();
    }
    let Some(title) = &record.title else {
        return VNode::empty();
    };
    title.render()
}

fn description_view(config: &StackConfig, record: &ToastRecord) -> Element {
    let Some(content) = &record.options.description else {
        return VNode::empty();
    };
    let class = description_classes(config, record);
    let content = content.render();
    rsx! {
        div { "data-description": "", class, {content} }
    }
}

fn cancel_view(config: &StackConfig, record: &ToastRecord, state: ToastState) -> Element {
    let Some(cancel) = record.options.cancel.clone() else {
        return VNode::empty();
    };
    let own_style = record.options.cancel_button_style.clone();
    let stack_style = config.defaults.cancel_button_style.clone();
    let style = own_style.or(stack_style);
    let class = part_classes(config, record, |names| names.cancel_button.as_deref());
    let label = cancel.label.render();
    let on_click = cancel.on_click;
    rsx! {
        button {
            "data-button": "true",
            "data-cancel": "true",
            style,
            class,
            onclick: move |event| {
                let is_dismissible = state.is_dismissible();
                if !is_dismissible {
                    return;
                }
                on_click(&event);
                state.delete();
            },
            {label}
        }
    }
}

fn action_view(config: &StackConfig, record: &ToastRecord, state: ToastState) -> Element {
    let Some(action) = record.options.action.clone() else {
        return VNode::empty();
    };
    let own_style = record.options.action_button_style.clone();
    let stack_style = config.defaults.action_button_style.clone();
    let style = own_style.or(stack_style);
    let class = part_classes(config, record, |names| names.action_button.as_deref());
    let label = action.label.render();
    let on_click = action.on_click;
    rsx! {
        button {
            "data-button": "true",
            "data-action": "true",
            style,
            class,
            onclick: move |event| {
                on_click(&event);
                let is_kept = !event.default_action_enabled();
                if is_kept {
                    return;
                }
                state.delete();
            },
            {label}
        }
    }
}
