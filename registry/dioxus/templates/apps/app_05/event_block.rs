use dioxus::prelude::*;

use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverTrigger};

use super::data::CALENDARS;
use super::dom::{focus_later, is_main_press, is_mouse, place_of};
use super::event_details::EventDetails;
use super::model::{Event, Grip, Placed, SNAP, time_span_of, y_of};
use super::store::{Store, act};

const BLOCK: &str = "group/event absolute p-px transition-[opacity] duration-150 starting:opacity-0 data-held:z-20 data-held:opacity-80";

const FACE: &str = "absolute inset-px flex cursor-pointer flex-col overflow-hidden rounded-md bg-[color-mix(in_oklab,var(--event)_18%,var(--background))] px-1.5 py-1 text-start text-xs outline-none transition-[background-color] duration-150 select-none hover:bg-[color-mix(in_oklab,var(--event)_26%,var(--background))] focus-visible:ring-[3px] focus-visible:ring-ring/40 data-popup-open:bg-[color-mix(in_oklab,var(--event)_30%,var(--background))]";

const RESIZE: &str = "absolute inset-x-2 bottom-0 z-10 h-2 cursor-ns-resize";

const SHORT: u16 = 30;

pub fn place_style_of(placed: &Placed) -> String {
    let event = &placed.event;
    let top = y_of(event.start);
    let height = y_of(event.end) - top;
    let width = 100.0 / placed.columns as f64;
    let left = width * placed.column as f64;
    let color = CALENDARS[event.calendar].color;
    format!("--event:{color};top:{top:.1}px;height:{height:.1}px;left:{left:.2}%;width:{width:.2}%")
}

fn press_key(store: Store, id: u32, event: &KeyboardEvent) {
    if !event.modifiers().alt() {
        return;
    }
    let step = i32::from(SNAP);
    let (minutes, days) = match event.key() {
        Key::ArrowUp => (-step, 0),
        Key::ArrowDown => (step, 0),
        Key::ArrowLeft => (0, -1),
        Key::ArrowRight => (0, 1),
        _ => return,
    };
    event.prevent_default();
    event.stop_propagation();
    act(store, |agenda| agenda.nudge(id, minutes, days));
    focus_later(format!("[data-event=\"{id}\"] button"));
}

#[component]
pub fn EventFace(event: Event) -> Element {
    let is_long = event.end - event.start > SHORT;
    rsx! {
        span { class: "truncate font-medium", "{event.title}" }
        if is_long {
            span { class: "text-muted-foreground truncate tabular-nums", {time_span_of(&event)} }
        }
    }
}

#[component]
pub fn EventBlock(store: Store, placed: Placed) -> Element {
    let event = placed.event.clone();
    let id = event.id;
    let is_open = store.read().open == Some(id);
    let is_held = store.read().is_dragged(id);
    let label = format!("{}, {}", event.title, time_span_of(&event));
    let press = move |event: PointerEvent, grip: Grip| {
        event.stop_propagation();
        let can_drag = is_main_press(&event) && is_mouse(&event);
        if can_drag {
            let (x, y) = place_of(&event);
            act(store, |agenda| agenda.press_event(id, grip, x, y));
        }
    };
    let change = move |(is_open, _): (bool, OpenChangeReason)| {
        act(store, |agenda| agenda.set_open(id, is_open));
    };
    rsx! {
        div {
            "data-event": "{id}",
            class: BLOCK,
            style: place_style_of(&placed),
            "data-held": is_held.then_some("true"),
            onpointerdown: move |event| press(event, Grip::Move),
            onkeydown: move |event| press_key(store, id, &event),
            Popover { open: is_open, on_open_change: change,
                PopoverTrigger { class: FACE, aria_label: label,
                    EventFace { event: event.clone() }
                }
                EventDetails { store, event }
            }
            span {
                "aria-hidden": "true",
                class: RESIZE,
                onpointerdown: move |event| press(event, Grip::Resize),
            }
        }
    }
}
