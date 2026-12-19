use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::row_presence_of;

use super::data::SECTION;
use super::volume_model::{format_volume, position_of, stop_above, stop_below, volume_at};

/// How far the pointer travels to reach the next stop when it drags the
/// number.
const PX_PER_STOP: f64 = 8.0;

/// Under this distance a press on the number is a click, and the click
/// opens it for typing.
const DRAG_THRESHOLD_PX: f64 = 4.0;

/// Room for "10,000,000" and one key more: a longer entry would push the
/// sentence past the width of a phone.
const MAX_TYPED_CHARACTERS: &str = "11";

const NUMBER: &str = "bg-primary/10 text-primary-ink hover:bg-primary/15 focus-visible:ring-ring/25 data-scrubbing:bg-primary/20 col-start-1 row-start-1 w-full min-w-0 cursor-ew-resize touch-pan-y rounded-xl px-2 tabular-nums transition-[background-color,box-shadow] duration-150 outline-none focus:cursor-text focus-visible:ring-[3px]";

/// Where the scripts take the mark of the number.
const MARK_SLOT: &str = "__MARK__";

const POINTER_SLOT: &str = "__POINTER__";

/// Keeps the pointer on the number while it drags, even off its edges.
const CAPTURE: &str = r#"
const input = document.querySelector(`[data-ndekoui-volume="__MARK__"]`);
input?.setPointerCapture(__POINTER__);
"#;

/// A click on the number opens it for typing, its text selected.
const FOCUS: &str = r#"
const input = document.querySelector(`[data-ndekoui-volume="__MARK__"]`);
input?.focus();
input?.select();
"#;

const SELECT: &str = r#"
const input = document.querySelector(`[data-ndekoui-volume="__MARK__"]`);
input?.select();
"#;

#[derive(Clone, Copy)]
struct DragStart {
    x: f64,
    position: f64,
}

fn described_by_of(is_over_limit: bool, hint_id: &str) -> Option<String> {
    if is_over_limit {
        return Some(hint_id.to_string());
    }
    None
}

fn scrubbing_of(is_scrubbing: bool) -> Option<&'static str> {
    if is_scrubbing {
        return Some("true");
    }
    None
}

fn mark_once_mounted(mark: &str, is_mounted: bool) -> Option<String> {
    if !is_mounted {
        return None;
    }
    Some(mark.to_string())
}

fn is_primary_press(event: &PointerEvent) -> bool {
    event.trigger_button() == Some(MouseButton::Primary)
}

/// A press let go outside the number never reaches its pointerup: the next
/// move finds no button down.
fn is_released(event: &PointerEvent) -> bool {
    event.held_buttons().is_empty()
}

fn run_on_number(script: &str, mark: &str) {
    let source = script.replace(MARK_SLOT, mark);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&source);
}

fn capture_pointer(mark: &str, pointer_id: i32) {
    let pointer = pointer_id.to_string();
    let source = CAPTURE.replace(POINTER_SLOT, &pointer);
    run_on_number(&source, mark);
}

/// "I expect 12,000 requests a month". The number is a field: drag it
/// sideways to scrub through the stops, click it to type, Up and Down step
/// from stop to stop, Escape puts back what was there. The field takes the
/// width of a hidden copy of its text, so it is given no width of its own.
#[component]
pub fn VolumeSentence(
    volume: f64,
    /// What is typed in the number, while a person or the demonstration
    /// types; `None` shows the volume.
    draft: Option<String>,
    is_over_limit: bool,
    /// The demonstration drags the number: it wears the look of a hand on
    /// it.
    is_demo_scrubbing: bool,
    hint_id: String,
    on_type: EventHandler<String>,
    on_commit: EventHandler<()>,
    on_scrub: EventHandler<f64>,
) -> Element {
    let mut is_scrubbing = use_signal(|| false);
    let mut drag_start = use_hook(|| CopyValue::new(None::<DragStart>));
    let mut has_dragged = use_hook(|| CopyValue::new(false));
    let mut volume_at_focus = use_hook(|| CopyValue::new(volume));
    let mut has_focus = use_hook(|| CopyValue::new(false));
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence_motion = row_presence_of(should_reduce_motion());
    let over_presence = use_presence(is_over_limit, presence_motion);
    let shown_text = draft.unwrap_or_else(|| format_volume(volume));
    let is_hand_on_number = is_scrubbing() || is_demo_scrubbing;
    let described_by = described_by_of(is_over_limit, &hint_id);
    let scrubbing = scrubbing_of(is_hand_on_number);
    let number_mark = mark_once_mounted(&mark, is_mounted());
    let drag_mark = mark.clone();
    let end_mark = mark.clone();
    let focus_mark = mark;
    let mut cancel_drag = move || {
        drag_start.set(None);
        is_scrubbing.set(false);
    };
    let start_drag = move |event: PointerEvent| {
        if !is_primary_press(&event) {
            return;
        }
        if *has_focus.peek() {
            return;
        }
        let position = position_of(volume);
        let x = event.client_coordinates().x;
        drag_start.set(Some(DragStart { x, position }));
        has_dragged.set(false);
    };
    let drag = move |event: PointerEvent| {
        let Some(start) = *drag_start.peek() else {
            return;
        };
        if is_released(&event) {
            cancel_drag();
            return;
        }
        let x = event.client_coordinates().x;
        let travelled = x - start.x;
        let distance = travelled.abs();
        let was_dragged = *has_dragged.peek();
        let is_still_a_click = !was_dragged && distance < DRAG_THRESHOLD_PX;
        if is_still_a_click {
            return;
        }
        if !was_dragged {
            has_dragged.set(true);
            capture_pointer(&drag_mark, event.pointer_id());
            is_scrubbing.set(true);
        }
        let stops = travelled / PX_PER_STOP;
        let position = start.position + stops;
        let next = volume_at(position);
        if next != volume {
            on_scrub.call(next);
        }
    };
    let end_drag = move |_: PointerEvent| {
        let start = *drag_start.peek();
        drag_start.set(None);
        if start.is_none() {
            return;
        }
        if *has_dragged.peek() {
            is_scrubbing.set(false);
            return;
        }
        run_on_number(FOCUS, &end_mark);
    };
    let keep_focus_away = move |event: MouseEvent| {
        if *has_focus.peek() {
            return;
        }
        event.prevent_default();
    };
    let remember_volume = move |_: FocusEvent| {
        has_focus.set(true);
        volume_at_focus.set(volume);
        run_on_number(SELECT, &focus_mark);
    };
    let leave = move |_: FocusEvent| {
        has_focus.set(false);
        on_commit.call(());
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::ArrowUp {
            event.prevent_default();
            on_scrub.call(stop_above(volume));
            return;
        }
        if key == Key::ArrowDown {
            event.prevent_default();
            on_scrub.call(stop_below(volume));
            return;
        }
        if key == Key::Enter {
            event.prevent_default();
            on_commit.call(());
            return;
        }
        if key == Key::Escape {
            event.prevent_default();
            on_scrub.call(*volume_at_focus.peek());
            on_commit.call(());
        }
    };
    rsx! {
        div { class: "flex flex-col",
            p { class: "text-3xl leading-tight font-semibold text-balance @2xl:text-4xl @4xl:text-5xl",
                "I expect "
                span { class: "relative inline-grid align-baseline",
                    span {
                        aria_hidden: "true",
                        class: "invisible col-start-1 row-start-1 px-2 whitespace-pre tabular-nums",
                        "{shown_text}"
                    }
                    input {
                        r#type: "text",
                        size: "1",
                        maxlength: MAX_TYPED_CHARACTERS,
                        inputmode: "numeric",
                        autocomplete: "off",
                        spellcheck: "false",
                        aria_label: "Requests you expect each month",
                        aria_describedby: described_by,
                        "data-scrubbing": scrubbing,
                        "data-ndekoui-volume": number_mark,
                        value: "{shown_text}",
                        oninput: move |event| on_type.call(event.value()),
                        onfocus: remember_volume,
                        onblur: leave,
                        onkeydown: press_key,
                        onmousedown: keep_focus_away,
                        onpointerdown: start_drag,
                        onpointermove: drag,
                        onpointerup: end_drag,
                        onpointercancel: move |_| cancel_drag(),
                        onmounted: move |_| is_mounted.set(true),
                        class: NUMBER,
                    }
                }
                " requests a month"
            }
            if over_presence.is_mounted() {
                p {
                    id: "{hint_id}",
                    class: "text-warning-foreground overflow-hidden text-[13px] text-pretty",
                    style: over_presence.style(),
                    "data-ndekoui-presence": over_presence.mark(),
                    onmounted: move |event| over_presence.on_mounted(event),
                    span { class: "block pt-3", "{SECTION.over}" }
                }
            }
        }
    }
}
