use leptos::ev::{FocusEvent, KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

use crate::components::core::word_roll::WordRoll;

use super::data::{
    DAY_COUNT, DayEvent, DayStatus, FAULT_MINUTES, Reading, SERVICES, Service, ServiceId, TODAY,
    date_label_of, day_event_of, uptime_of,
};

/// Phones show the last 45 days: 90 cells in 343 pixels are too thin to
/// read or to touch.
const PHONE_DAYS: usize = 45;

const FIRST_PHONE_DAY: usize = DAY_COUNT - PHONE_DAYS;

const STATE_WORDS: [&str; 2] = ["Operational", "Degraded"];

const UPTIME_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

/// The bubble follows the day it reads and stops at both ends of the bar,
/// so it never leaves the block.
const BUBBLE_LEFT: &str = "clamp(4.75rem, calc((var(--day) - var(--first-day) + 0.5) / var(--day-count) * 100%), calc(100% - 4.75rem))";

const FOCUS_VISIBLE: &str = ":focus-visible";

const FIRST_DAY_VAR: &str = "--first-day";

const CELL: &str =
    "min-w-0 flex-1 rounded-[2px] transition-[translate,opacity,background-color] duration-100";

const BUBBLE: &str =
    "surface-raised flex w-36 -translate-x-1/2 flex-col gap-0.5 rounded-lg px-2.5 py-1.5 text-xs";

const BUBBLE_MOTION: &str =
    "origin-bottom transition-[opacity,scale] duration-[125ms] ease-(--ease-out-strong)";

const BAR: &str = "focus-visible:ring-ring/25 flex h-7 touch-pan-y items-stretch gap-px rounded-sm outline-none focus-visible:ring-[3px]";

const ROW: &str = "flex flex-col gap-2 rounded-lg px-2 pt-1 pb-2.5 transition-colors duration-200";

const ROW_BUTTON: &str = "focus-visible:ring-ring/25 -mx-1 flex min-h-11 cursor-pointer items-center gap-3 rounded-md px-1 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px]";

const LIST: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] @container rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FAULT_TODAY: DayEvent = DayEvent {
    status: DayStatus::Degraded,
    minutes: FAULT_MINUTES,
};

const fn day_word_of(status: DayStatus) -> &'static str {
    match status {
        DayStatus::Ok => "No incident",
        DayStatus::Degraded => "Slower than usual",
        DayStatus::Outage => "Down",
    }
}

const fn day_tone_of(status: DayStatus) -> &'static str {
    match status {
        DayStatus::Ok => "bg-success/50",
        DayStatus::Degraded => "bg-warning",
        DayStatus::Outage => "bg-destructive",
    }
}

fn state_words() -> Vec<String> {
    let words = STATE_WORDS.map(String::from);
    Vec::from(words)
}

fn uptime_text_of(uptime: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &UPTIME_FORMAT);
    let Ok(format) = format else {
        return uptime.to_string();
    };
    format.format(uptime)
}

fn minutes_of(event: DayEvent) -> String {
    if event.status == DayStatus::Ok {
        return "Every request answered in time".to_string();
    }
    if event.minutes == 1 {
        return "1 minute affected".to_string();
    }
    format!("{} minutes affected", event.minutes)
}

fn state_word_of(is_degraded: bool) -> &'static str {
    if is_degraded {
        return "Degraded";
    }
    "Operational"
}

fn state_tone_of(is_degraded: bool) -> &'static str {
    if is_degraded {
        return "text-warning-foreground";
    }
    "text-muted-foreground"
}

fn dot_tone_of(is_degraded: bool) -> &'static str {
    if is_degraded {
        return "bg-warning";
    }
    "bg-success"
}

/// The picked service is tinted as a whole, so its button only answers the
/// pointer when it is not picked.
fn row_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "";
    }
    "hover:bg-foreground/[0.04]"
}

fn selected_tint_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.03]";
    }
    ""
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.985] bg-foreground/[0.07]";
    }
    ""
}

fn cell_lift_of(is_read: bool) -> &'static str {
    if is_read {
        return "-translate-y-0.5 opacity-100";
    }
    "opacity-75"
}

fn phone_class_of(day: usize) -> &'static str {
    let is_phone_day = day >= FIRST_PHONE_DAY;
    if is_phone_day {
        return "";
    }
    "hidden @md:block"
}

fn bubble_hidden_of(is_reading: bool) -> &'static str {
    if is_reading {
        return "";
    }
    "scale-[0.97] opacity-0"
}

/// Today's incident on the bar when there is one, else the day's own
/// record.
fn event_of(service_id: ServiceId, today_event: Option<DayEvent>, day: usize) -> DayEvent {
    let is_today = day == TODAY;
    let held = today_event.filter(|_| is_today);
    if let Some(event) = held {
        return event;
    }
    day_event_of(service_id, day)
}

/// The day of the cell under the pointer, none over a gap.
fn day_of_target(event: &PointerEvent) -> Option<usize> {
    let target = event.target()?;
    let element = target.dyn_into::<Element>().ok()?;
    let value = element.get_attribute("data-day")?;
    value.parse().ok()
}

/// The first day the bar shows: 45 on a phone, 0 on a wider block, as its
/// `--first-day` says.
fn first_day_of(event: &KeyboardEvent) -> usize {
    let target = event.current_target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return 0;
    };
    let computed = window().get_computed_style(&element);
    let Ok(Some(computed)) = computed else {
        return 0;
    };
    let value = computed.get_property_value(FIRST_DAY_VAR);
    let value = value.unwrap_or_default();
    let trimmed = value.trim();
    trimmed.parse().unwrap_or(0)
}

fn is_keyboard_focus(event: &FocusEvent) -> bool {
    let target = event.current_target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return false;
    };
    element.matches(FOCUS_VISIBLE).unwrap_or(false)
}

fn stepped_day_of(key: &str, current: usize, first_day: usize) -> Option<usize> {
    match key {
        "ArrowRight" => {
            let next = current + 1;
            Some(next.min(TODAY))
        }
        "ArrowLeft" => {
            let previous = current.saturating_sub(1);
            Some(previous.max(first_day))
        }
        "Home" => Some(first_day),
        "End" => Some(TODAY),
        _ => None,
    }
}

/// Ninety days of one service, a cell a day. The pointer or the arrow keys
/// read a day in the bubble over the bar; the demonstration's day shows
/// while neither reads another.
#[component]
fn UptimeBar(
    service: &'static Service,
    #[prop(into)] today_event: Signal<Option<DayEvent>>,
    #[prop(into)] demo_day: Signal<Option<usize>>,
) -> impl IntoView {
    let pointer_day = RwSignal::new(None::<usize>);
    let key_day = RwSignal::new(None::<usize>);
    let active_day = Memo::new(move |_| {
        let pointer = pointer_day.get();
        let key = key_day.get();
        let held = pointer.or(key);
        held.or(demo_day.get())
    });
    // The last day read stays in the bubble while it fades out.
    let shown_day = Memo::new(move |previous: Option<&usize>| {
        let kept = previous.copied().unwrap_or(TODAY);
        let active = active_day.get();
        active.unwrap_or(kept)
    });
    let is_reading = Memo::new(move |_| active_day.get().is_some());
    let shown_event = move || {
        let today = today_event.get();
        let day = shown_day.get();
        event_of(service.id, today, day)
    };
    let shown_date = move || {
        let day = shown_day.get();
        date_label_of(day)
    };
    let shown_word = move || {
        let event = shown_event();
        day_word_of(event.status)
    };
    let shown_minutes = move || {
        let event = shown_event();
        minutes_of(event)
    };
    let bubble_style = move || {
        let day = shown_day.get();
        format!("left:{BUBBLE_LEFT};--day:{day}")
    };
    let bubble_class = move || {
        let hidden = bubble_hidden_of(is_reading.get());
        cn(&[BUBBLE, BUBBLE_MOTION, hidden])
    };
    let spoken_reading = move || {
        let is_reading_by_keys = key_day.get().is_some();
        if !is_reading_by_keys {
            return None;
        }
        let date = shown_date();
        let word = shown_word();
        let minutes = shown_minutes();
        Some(format!("{date}: {word}. {minutes}"))
    };
    let label = format!(
        "Uptime of {}, day by day. Use the arrow keys to read each day.",
        service.name
    );
    let point = move |event: PointerEvent| {
        let day = day_of_target(&event);
        if let Some(day) = day {
            pointer_day.set(Some(day));
        }
    };
    let leave = move |event: PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if is_mouse {
            pointer_day.set(None);
        }
    };
    let focus = move |event: FocusEvent| {
        if !is_keyboard_focus(&event) {
            return;
        }
        let last = shown_day.get_untracked();
        key_day.set(Some(last));
    };
    let blur = move |_: FocusEvent| {
        key_day.set(None);
        pointer_day.set(None);
    };
    let step = move |event: KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            key_day.set(None);
            return;
        }
        let first_day = first_day_of(&event);
        let held = key_day.get_untracked();
        let last = shown_day.get_untracked();
        let current = held.unwrap_or(last);
        let next = stepped_day_of(&key, current, first_day);
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        pointer_day.set(None);
        key_day.set(Some(next));
    };
    let cells = move || {
        let days = 0..DAY_COUNT;
        let cells = days.map(|day| {
            let class = move || {
                let today = today_event.get();
                let event = event_of(service.id, today, day);
                let is_read = active_day.get() == Some(day);
                let tone = day_tone_of(event.status);
                let lift = cell_lift_of(is_read);
                let phone = phone_class_of(day);
                cn(&[CELL, tone, lift, phone])
            };
            view! { <span data-day=day.to_string() class=class></span> }
        });
        cells.collect_view()
    };

    view! {
        <div class="relative [--day-count:45] [--first-day:45] @md:[--day-count:90] @md:[--first-day:0]">
            <div
                role="group"
                tabindex="0"
                aria-label=label
                on:pointermove=point
                on:pointerdown=point
                on:pointerleave=leave
                on:focus=focus
                on:blur=blur
                on:keydown=step
                class=BAR
            >
                {cells}
            </div>
            <div
                aria-hidden="true"
                style=bubble_style
                class="pointer-events-none absolute bottom-full z-10 mb-1.5 w-0"
            >
                <div class=bubble_class>
                    <span class="text-muted-foreground tabular-nums">{shown_date}</span>
                    <span class="font-medium">{shown_word}</span>
                    <span class="text-muted-foreground tabular-nums">{shown_minutes}</span>
                </div>
            </div>
            <span aria-live="polite" class="sr-only">
                {spoken_reading}
            </span>
        </div>
    }
}

/// One service: its state, its uptime over the 90 days and the bar of
/// those days. The button picks the service the chart shows.
#[component]
fn ServiceRow(
    service: &'static Service,
    #[prop(into)] is_selected: Signal<bool>,
    #[prop(into)] is_degraded: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    #[prop(into)] today_event: Signal<Option<DayEvent>>,
    #[prop(into)] demo_day: Signal<Option<usize>>,
    on_select: Callback<ServiceId>,
) -> impl IntoView {
    let row_class = move || {
        let tint = selected_tint_of(is_selected.get());
        cn(&[ROW, tint])
    };
    let button_class = move || {
        let tone = row_tone_of(is_selected.get());
        let pressed = pressed_quiet_of(is_pressed.get());
        cn(&[ROW_BUTTON, tone, pressed])
    };
    let dot_class = move || {
        let tone = dot_tone_of(is_degraded.get());
        cn(&[
            "size-2 shrink-0 rounded-full transition-colors duration-300",
            tone,
        ])
    };
    let state_class = move || {
        let tone = state_tone_of(is_degraded.get());
        cn(&["text-xs transition-colors duration-300", tone])
    };
    let state_word = Signal::derive(move || state_word_of(is_degraded.get()).to_string());
    let uptime_text = move || {
        let today = today_event.get();
        let lost_today = today.map_or(0, |event| event.minutes);
        let uptime = uptime_of(service.id, lost_today);
        let text = uptime_text_of(uptime);
        format!("{text}%")
    };
    let is_pressed_text = move || is_selected.get().to_string();
    let phone_days = format!("{PHONE_DAYS} days ago");
    let all_days = format!("{DAY_COUNT} days ago");
    let uptime_span = format!("uptime over {DAY_COUNT} days");

    view! {
        <li class=row_class>
            <button
                type="button"
                aria-pressed=is_pressed_text
                on:click=move |_| on_select.run(service.id)
                class=button_class
            >
                <span aria-hidden="true" class=dot_class></span>
                <span class="flex min-w-0 flex-1 flex-col leading-tight">
                    <span class="truncate text-[13px] font-medium">{service.name}</span>
                    <span class=state_class>
                        <WordRoll text=state_word labels=state_words() />
                    </span>
                </span>
                <span class="flex shrink-0 flex-col items-end leading-tight">
                    <span class="text-[13px] font-medium tabular-nums">{uptime_text}</span>
                    <span class="text-muted-foreground text-xs">{uptime_span}</span>
                </span>
            </button>
            <UptimeBar service=service today_event=today_event demo_day=demo_day />
            <div aria-hidden="true" class="text-muted-foreground flex justify-between text-[11px]">
                <span class="@md:hidden">{phone_days}</span>
                <span class="hidden @md:inline">{all_days}</span>
                <span>"Today"</span>
            </div>
        </li>
    }
}

fn today_event_of(service_id: ServiceId, has_fault_today: bool) -> Option<DayEvent> {
    let is_models = service_id == ServiceId::Models;
    let is_hit = is_models && has_fault_today;
    if is_hit {
        return Some(FAULT_TODAY);
    }
    None
}

fn demo_day_of(service_id: ServiceId, reading: Option<Reading>) -> Option<usize> {
    let reading = reading?;
    if reading.service_id == service_id {
        return Some(reading.day);
    }
    None
}

/// The four services, each with its state, uptime and bar of days.
#[component]
pub fn ServiceList(
    #[prop(into)] selected: Signal<ServiceId>,
    #[prop(into)] has_fault_today: Signal<bool>,
    #[prop(into)] is_fault_open: Signal<bool>,
    #[prop(into)] demo_reading: Signal<Option<Reading>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_select: Callback<ServiceId>,
) -> impl IntoView {
    let rows = move || {
        let rows = SERVICES.iter().map(|service| {
            let id = service.id;
            let is_models = id == ServiceId::Models;
            let control = format!("service-{}", id.value());
            let is_selected = Signal::derive(move || selected.get() == id);
            let is_degraded = Signal::derive(move || is_models && is_fault_open.get());
            let is_pressed = Signal::derive(move || {
                let current = pressed.get();
                current.is_some_and(|pressed_control| pressed_control == control)
            });
            let today_event = Signal::derive(move || today_event_of(id, has_fault_today.get()));
            let demo_day = Signal::derive(move || demo_day_of(id, demo_reading.get()));
            view! {
                <ServiceRow
                    service=service
                    is_selected=is_selected
                    is_degraded=is_degraded
                    is_pressed=is_pressed
                    today_event=today_event
                    demo_day=demo_day
                    on_select=on_select
                />
            }
        });
        rows.collect_view()
    };

    view! {
        <section aria-label="Services" class=LIST>
            <ul class="flex flex-col gap-0.5">{rows}</ul>
        </section>
    }
}
