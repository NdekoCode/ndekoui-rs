use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, HtmlInputElement};
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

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

#[derive(Clone, Copy)]
struct DragStart {
    x: f64,
    position: f64,
}

fn described_by_of(is_over_limit: bool, hint_id: String) -> Option<String> {
    if is_over_limit {
        return Some(hint_id);
    }
    None
}

fn scrubbing_of(is_scrubbing: bool) -> Option<&'static str> {
    if is_scrubbing {
        return Some("true");
    }
    None
}

fn input_of(event: &Event) -> Option<HtmlInputElement> {
    let target = event.current_target()?;
    target.dyn_into::<HtmlInputElement>().ok()
}

fn is_primary_press(event: &ev::PointerEvent) -> bool {
    event.button() == 0
}

/// A press let go outside the number never reaches its pointerup: the next
/// move finds no button down.
fn is_released(event: &ev::PointerEvent) -> bool {
    event.buttons() == 0
}

fn is_focused(input: &HtmlInputElement) -> bool {
    let active = document().active_element();
    let element: &Element = input;
    active.as_ref() == Some(element)
}

/// A press on the number while it is not being typed in may become a drag:
/// no caret, no focus yet.
fn keep_focus_away(event: ev::MouseEvent) {
    let Some(input) = input_of(&event) else {
        return;
    };
    if is_focused(&input) {
        return;
    }
    event.prevent_default();
}

/// "I expect 12,000 requests a month". The number is a field: drag it
/// sideways to scrub through the stops, click it to type, Up and Down step
/// from stop to stop, Escape puts back what was there. The field takes the
/// width of a hidden copy of its text, so it is given no width of its own.
#[component]
pub fn VolumeSentence(
    #[prop(into)] volume: Signal<f64>,
    /// What is typed in the number, while a person or the demonstration
    /// types; `None` shows the volume.
    #[prop(into)]
    draft: Signal<Option<String>>,
    #[prop(into)] is_over_limit: Signal<bool>,
    /// The demonstration drags the number: it wears the look of a hand on
    /// it.
    #[prop(into)]
    is_demo_scrubbing: Signal<bool>,
    hint_id: String,
    on_type: Callback<String>,
    on_commit: Callback<()>,
    on_scrub: Callback<f64>,
) -> impl IntoView {
    let is_scrubbing = RwSignal::new(false);
    let drag_start = StoredValue::new(None::<DragStart>);
    let has_dragged = StoredValue::new(false);
    let volume_at_focus = StoredValue::new(volume.get_untracked());
    let hint = StoredValue::new(hint_id);
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let over_presence = use_presence(is_over_limit, presence_motion);
    let shown_text = move || {
        let typed = draft.get();
        typed.unwrap_or_else(|| format_volume(volume.get()))
    };
    let is_hand_on_number = move || {
        let is_person_scrubbing = is_scrubbing.get();
        is_person_scrubbing || is_demo_scrubbing.get()
    };
    let described_by = move || described_by_of(is_over_limit.get(), hint.get_value());
    let scrubbing = move || scrubbing_of(is_hand_on_number());
    let start_drag = move |event: ev::PointerEvent| {
        if !is_primary_press(&event) {
            return;
        }
        let Some(input) = input_of(&event) else {
            return;
        };
        if is_focused(&input) {
            return;
        }
        let position = position_of(volume.get_untracked());
        let x = f64::from(event.client_x());
        drag_start.set_value(Some(DragStart { x, position }));
        has_dragged.set_value(false);
    };
    let cancel_drag = move || {
        drag_start.set_value(None);
        is_scrubbing.set(false);
    };
    let drag = move |event: ev::PointerEvent| {
        let Some(start) = drag_start.get_value() else {
            return;
        };
        if is_released(&event) {
            cancel_drag();
            return;
        }
        let x = f64::from(event.client_x());
        let travelled = x - start.x;
        let distance = travelled.abs();
        let was_dragged = has_dragged.get_value();
        let is_still_a_click = !was_dragged && distance < DRAG_THRESHOLD_PX;
        if is_still_a_click {
            return;
        }
        if !was_dragged {
            has_dragged.set_value(true);
            if let Some(input) = input_of(&event) {
                let _ = input.set_pointer_capture(event.pointer_id());
            }
            is_scrubbing.set(true);
        }
        let stops = travelled / PX_PER_STOP;
        let position = start.position + stops;
        let next = volume_at(position);
        if next != volume.get_untracked() {
            on_scrub.run(next);
        }
    };
    let end_drag = move |event: ev::PointerEvent| {
        let start = drag_start.get_value();
        drag_start.set_value(None);
        if start.is_none() {
            return;
        }
        if has_dragged.get_value() {
            is_scrubbing.set(false);
            return;
        }
        let Some(input) = input_of(&event) else {
            return;
        };
        let _ = input.focus();
        input.select();
    };
    let remember_volume = move |event: ev::FocusEvent| {
        volume_at_focus.set_value(volume.get_untracked());
        let Some(input) = input_of(&event) else {
            return;
        };
        input.select();
    };
    let type_text = move |event: ev::Event| on_type.run(event_target_value(&event));
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let current = volume.get_untracked();
        if key == "ArrowUp" {
            event.prevent_default();
            on_scrub.run(stop_above(current));
            return;
        }
        if key == "ArrowDown" {
            event.prevent_default();
            on_scrub.run(stop_below(current));
            return;
        }
        if key == "Enter" {
            event.prevent_default();
            on_commit.run(());
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            on_scrub.run(volume_at_focus.get_value());
            on_commit.run(());
        }
    };
    view! {
        <div class="flex flex-col">
            <p class="text-3xl leading-tight font-semibold text-balance @2xl:text-4xl @4xl:text-5xl">
                "I expect "
                <span class="relative inline-grid align-baseline">
                    <span
                        aria-hidden="true"
                        class="invisible col-start-1 row-start-1 px-2 whitespace-pre tabular-nums"
                    >
                        {shown_text}
                    </span>
                    <input
                        type="text"
                        size="1"
                        maxlength=MAX_TYPED_CHARACTERS
                        inputmode="numeric"
                        autocomplete="off"
                        spellcheck="false"
                        aria-label="Requests you expect each month"
                        aria-describedby=described_by
                        data-scrubbing=scrubbing
                        value=shown_text
                        prop:value=shown_text
                        on:input=type_text
                        on:focus=remember_volume
                        on:blur=move |_| on_commit.run(())
                        on:keydown=press_key
                        on:mousedown=keep_focus_away
                        on:pointerdown=start_drag
                        on:pointermove=drag
                        on:pointerup=end_drag
                        on:pointercancel=move |_| cancel_drag()
                        class=NUMBER
                    />
                </span>
                " requests a month"
            </p>
            <Show when=move || over_presence.is_mounted()>
                <p
                    id=hint.get_value()
                    class="text-warning-foreground overflow-hidden text-[13px] text-pretty"
                    style=move || over_presence.style()
                    node_ref=over_presence.node()
                >
                    <span class="block pt-3">{SECTION.over}</span>
                </p>
            </Show>
        </div>
    }
}
