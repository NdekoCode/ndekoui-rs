use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::motion::use_measured_size;
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use super::data::{CALENDARS, NOW, TODAY};
use super::dates::{clock_of, date_of, long_date_of, short_weekday_of};
use super::dom::{capture_pointer, focus_later, is_main_press, is_mouse, place_of};
use super::event_block::{EventBlock, place_style_of};
use super::model::{
    Event, FIRST_HOUR, HOUR_PX, LAST_HOUR, Placed, View, lay_out, minute_at, time_span_of, y_of,
};
use super::store::{Store, act};

const DAY_BUTTON: &str = "group/day flex h-12 min-w-0 cursor-pointer flex-col items-center justify-center gap-0.5 rounded-lg text-xs outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25";

const DATE: &str =
    "grid h-6 min-w-6 place-items-center rounded-full px-1.5 text-[13px] font-medium tabular-nums";

const GHOST: &str = "border-primary bg-primary/10 text-primary-ink pointer-events-none absolute rounded-md border border-dashed px-1.5 py-1 text-xs font-medium tabular-nums";

fn date_tone_of(is_today: bool) -> &'static str {
    if is_today {
        return "bg-primary text-primary-foreground";
    }
    "text-foreground"
}

fn column_tone_of(day: i32) -> &'static str {
    if day == TODAY {
        return "bg-primary/[0.03]";
    }
    ""
}

fn columns_style_of(days: usize) -> String {
    format!("grid-template-columns:repeat({days},minmax(0,1fr))")
}

fn grid_height() -> f64 {
    f64::from(LAST_HOUR - FIRST_HOUR) * HOUR_PX
}

fn finish_drag(store: Store) {
    let mut origin = None;
    act(store, |agenda| origin = agenda.release());
    let is_writing = store.with_untracked(|agenda| agenda.is_writing);
    if is_writing {
        focus_later("[data-event-title]");
    }
    let Some(origin) = origin else {
        return;
    };
    let restore = move |_: &ev::MouseEvent| act(store, |agenda| agenda.restore(origin.clone()));
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message(
        store.with_untracked(|agenda| agenda.message.clone()),
        options,
    );
}

fn day_head(store: Store, day: i32) -> impl IntoView {
    let show_day = move |_| {
        act(store, |agenda| {
            agenda.go_to(day);
            agenda.view = View::Day;
        });
    };
    let is_today = day == TODAY;
    view! {
        <button
            type="button"
            class=DAY_BUTTON
            aria-label=format!("Show {}", long_date_of(day))
            aria-current=is_today.then_some("date")
            on:click=show_day
        >
            <span class="text-muted-foreground">{short_weekday_of(day)}</span>
            <span class=cn(&[DATE, date_tone_of(is_today)])>{date_of(day).day}</span>
        </button>
    }
}

#[component]
fn DayHeads(store: Store, days: Memo<Vec<i32>>) -> impl IntoView {
    view! {
        <div class="flex shrink-0 pe-2 pb-1">
            <span class="w-14 shrink-0"></span>
            <div
                class="grid min-w-0 flex-1"
                style=move || columns_style_of(days.with(Vec::len))
            >
                <For
                    each=move || days.get()
                    key=|day| *day
                    children=move |day| day_head(store, day)
                />
            </div>
        </div>
    }
}

#[component]
fn Hours() -> impl IntoView {
    let hours = FIRST_HOUR + 1..LAST_HOUR;
    let hours = hours.map(|hour| {
        let top = y_of(hour * 60);
        view! {
            <span
                class="text-muted-foreground absolute end-2.5 -translate-y-1/2 text-xs tabular-nums"
                style=format!("top:{top}px")
            >
                {clock_of(hour * 60)}
            </span>
        }
    });
    let hours = hours.collect_view();
    view! {
        <div aria-hidden="true" class="relative w-14 shrink-0">
            {hours}
        </div>
    }
}

fn now_line() -> impl IntoView {
    let top = y_of(NOW);
    view! {
        <div
            class="pointer-events-none absolute inset-x-0 z-10 flex -translate-y-1/2 items-center"
            style=format!("top:{top:.1}px")
        >
            <span class="bg-primary -ms-1 size-2 rounded-full"></span>
            <span class="bg-primary h-px flex-1"></span>
            <span class="sr-only">{format!("Now, {}", clock_of(NOW))}</span>
        </div>
    }
}

fn ghost(event: Event) -> impl IntoView {
    let span = time_span_of(&event);
    let placed = Placed {
        event,
        column: 0,
        columns: 1,
    };
    view! {
        <div class=GHOST style=place_style_of(&placed)>
            {span}
        </div>
    }
}

#[component]
fn DayColumn(store: Store, day: i32) -> impl IntoView {
    let placed = Memo::new(move |_| {
        let events = store.with(|agenda| agenda.events_on(day));
        lay_out(&events)
    });
    let ids = move || {
        placed.with(|placed| {
            let ids = placed.iter().map(|placed| placed.event.id);
            ids.collect::<Vec<u32>>()
        })
    };
    let creating = move || store.with(|agenda| agenda.creating_on(day)).map(ghost);
    let press = move |event: ev::PointerEvent| {
        let can_create = is_main_press(&event) && is_mouse(&event);
        if !can_create {
            return;
        }
        let minute = minute_at(f64::from(event.offset_y()));
        let (x, y) = place_of(&event);
        act(store, |agenda| agenda.press_empty(day, minute, x, y));
    };
    let block = move |id: u32| {
        let own = Signal::derive(move || {
            placed.with(|placed| placed.iter().find(|placed| placed.event.id == id).cloned())
        });
        view! { <EventBlock store=store id=id placed=own /> }
    };
    let is_today = day == TODAY;
    view! {
        <div
            role="group"
            aria-label=long_date_of(day)
            class=cn(
                &[
                    "relative h-full min-w-0 shadow-[-1px_0_0_var(--border)]",
                    column_tone_of(day),
                ],
            )
            on:pointerdown=press
        >
            {is_today.then(now_line)}
            <For each=ids key=|id| *id children=block />
            {creating}
        </div>
    }
}

#[component]
pub fn TimeGrid(store: Store) -> impl IntoView {
    let measured = use_measured_size();
    let days = Memo::new(move |_| store.with(|agenda| agenda.days()));
    let is_dragging = Memo::new(move |_| store.with(|agenda| agenda.drag.is_some()));
    let move_pointer = move |event: ev::PointerEvent| {
        if !is_dragging.get_untracked() {
            return;
        }
        let (x, y) = place_of(&event);
        let size = untrack(|| measured.size());
        let width = size.map_or(0.0, |size| size.width);
        let day_width = width / days.with_untracked(Vec::len) as f64;
        let mut begins = false;
        act(store, |agenda| begins = agenda.drag_to(x, y, day_width));
        if begins {
            capture_pointer(&event);
            focus_later("[data-time-panel]");
        }
    };
    let lift_pointer = move |_: ev::PointerEvent| {
        if store.with_untracked(|agenda| agenda.is_creating()) {
            start_timeout(move || finish_drag(store), 0);
            return;
        }
        finish_drag(store);
    };
    let press = move |event: ev::KeyboardEvent| {
        let drops_drag = event.key() == "Escape" && is_dragging.get_untracked();
        if drops_drag {
            act(store, |agenda| agenda.cancel_drag());
        }
    };
    let lines = (FIRST_HOUR..LAST_HOUR).map(|hour| {
        let top = y_of(hour * 60);
        view! {
            <span class="bg-border/70 absolute inset-x-0 h-px" style=format!("top:{top}px")></span>
        }
    });
    let lines = lines.collect_view();
    let height = grid_height() + 16.0;
    view! {
        <div
            data-time-panel="true"
            tabindex="-1"
            class="flex min-h-0 min-w-0 flex-1 flex-col outline-none"
            on:keydown=press
        >
            <DayHeads store=store days=days />
            <div class="min-h-0 flex-1 overflow-y-auto pe-2">
                <div class="flex pb-4" style=format!("height:{height}px")>
                    <Hours />
                    <div
                        node_ref=measured.node()
                        data-time-grid="true"
                        data-dragging=move || is_dragging.get().then_some("true")
                        class="relative grid min-w-0 flex-1 select-none data-dragging:cursor-grabbing"
                        style=move || columns_style_of(days.with(Vec::len))
                        on:pointermove=move_pointer
                        on:pointerup=lift_pointer
                        on:pointercancel=move |_| act(store, |agenda| agenda.cancel_drag())
                    >
                        <div aria-hidden="true" class="pointer-events-none absolute inset-0">
                            {lines}
                        </div>
                        <For
                            each=move || days.get()
                            key=|day| *day
                            children=move |day| view! { <DayColumn store=store day=day /> }
                        />
                    </div>
                </div>
            </div>
        </div>
    }
}

pub fn calendar_dot_of(calendar: usize) -> String {
    format!("background-color:{}", CALENDARS[calendar].color)
}
