use leptos::ev;
use leptos::prelude::*;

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

fn press_key(store: Store, id: u32, event: &ev::KeyboardEvent) {
    if !event.alt_key() {
        return;
    }
    let step = i32::from(SNAP);
    let (minutes, days) = match event.key().as_str() {
        "ArrowUp" => (-step, 0),
        "ArrowDown" => (step, 0),
        "ArrowLeft" => (0, -1),
        "ArrowRight" => (0, 1),
        _ => return,
    };
    event.prevent_default();
    event.stop_propagation();
    act(store, |agenda| agenda.nudge(id, minutes, days));
    focus_later(format!("[data-event=\"{id}\"] button"));
}

pub fn event_face(event: &Event) -> impl IntoView + use<> {
    let is_long = event.end - event.start > SHORT;
    let span = time_span_of(event);
    let time = is_long.then(|| {
        view! { <span class="text-muted-foreground truncate tabular-nums">{span}</span> }
    });
    view! {
        <span class="truncate font-medium">{event.title.clone()}</span>
        {time}
    }
}

#[component]
pub fn EventBlock(
    store: Store,
    id: u32,
    #[prop(into)] placed: Signal<Option<Placed>>,
) -> impl IntoView {
    let is_open = Memo::new(move |_| store.with(|agenda| agenda.open == Some(id)));
    let is_held = Memo::new(move |_| store.with(|agenda| agenda.is_dragged(id)));
    let style = move || {
        let style = placed.with(|placed| placed.as_ref().map(place_style_of));
        style.unwrap_or_default()
    };
    let label = move || {
        placed.with(|placed| {
            let event = &placed.as_ref()?.event;
            let span = time_span_of(event);
            Some(format!("{}, {span}", event.title))
        })
    };
    let face =
        move || placed.with(|placed| placed.as_ref().map(|placed| event_face(&placed.event)));
    let press = move |event: ev::PointerEvent, grip: Grip| {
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
    view! {
        <div
            data-event=id.to_string()
            class=BLOCK
            style=style
            data-held=move || is_held.get().then_some("true")
            on:pointerdown=move |event| press(event, Grip::Move)
            on:keydown=move |event| press_key(store, id, &event)
        >
            <Popover open=is_open on_open_change=change>
                <PopoverTrigger class=FACE attr:aria-label=label>
                    {face}
                </PopoverTrigger>
                <EventDetails store=store id=id />
            </Popover>
            <span
                aria-hidden="true"
                class=RESIZE
                on:pointerdown=move |event| press(event, Grip::Resize)
            ></span>
        </div>
    }
}
