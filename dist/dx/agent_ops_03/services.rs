use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

use crate::components::motion_word_roll::WordRoll;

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

/// Whether the element that holds the focus took it from the keyboard.
const KEYBOARD_FOCUS: &str = r#"
const element = document.activeElement;
return element !== null && element.matches(":focus-visible");
"#;

/// The first day the focused bar shows: 45 on a phone, 0 on a wider block,
/// as its `--first-day` says.
const FIRST_DAY: &str = r#"
const element = document.activeElement;
if (element === null) {
  return 0;
}
const value = getComputedStyle(element).getPropertyValue("--first-day");
return Number(value.trim());
"#;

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

/// Each day of the bar with the classes of its cell.
fn cells_of(
    service_id: ServiceId,
    today_event: Option<DayEvent>,
    active_day: Option<usize>,
) -> Vec<(usize, String)> {
    let mut cells = Vec::new();
    for day in 0..DAY_COUNT {
        let event = event_of(service_id, today_event, day);
        let is_read = active_day == Some(day);
        let tone = day_tone_of(event.status);
        let lift = cell_lift_of(is_read);
        let phone = phone_class_of(day);
        let class = cn(&[CELL, tone, lift, phone]);
        cells.push((day, class));
    }
    cells
}

async fn is_keyboard_focus() -> bool {
    let answer = document::eval(KEYBOARD_FOCUS).join::<bool>().await;
    answer.unwrap_or(false)
}

/// The first day the bar shows, read only for the keys that step back to
/// it.
async fn first_day_for(key: &str) -> usize {
    let is_left = key == "ArrowLeft";
    let is_home = key == "Home";
    let needs_first_day = is_left || is_home;
    if !needs_first_day {
        return 0;
    }
    let answer = document::eval(FIRST_DAY).join::<f64>().await;
    let value = answer.unwrap_or(0.0);
    value as usize
}

fn is_step_key(key: &str) -> bool {
    matches!(key, "ArrowRight" | "ArrowLeft" | "Home" | "End")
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
    #[props(!optional)] today_event: Option<DayEvent>,
    #[props(!optional)] demo_day: Option<usize>,
) -> Element {
    let mut pointer_day = use_signal(|| None::<usize>);
    let mut key_day = use_signal(|| None::<usize>);
    let mut last_day = use_hook(|| CopyValue::new(TODAY));
    let pointer = pointer_day();
    let key = key_day();
    let held = pointer.or(key);
    let active_day = held.or(demo_day);
    // The last day read stays in the bubble while it fades out: it follows
    // the active day as the bar renders.
    if let Some(day) = active_day {
        last_day.set(day);
    }
    let shown_day = last_day.cloned();
    let is_reading = active_day.is_some();
    let shown_event = event_of(service.id, today_event, shown_day);
    let shown_date = date_label_of(shown_day);
    let shown_word = day_word_of(shown_event.status);
    let shown_minutes = minutes_of(shown_event);
    let bubble_style = format!("left:{BUBBLE_LEFT};--day:{shown_day}");
    let bubble_hidden = bubble_hidden_of(is_reading);
    let bubble_class = cn(&[BUBBLE, BUBBLE_MOTION, bubble_hidden]);
    let is_reading_by_keys = key.is_some();
    let spoken_reading = format!("{shown_date}: {shown_word}. {shown_minutes}");
    let cells = cells_of(service.id, today_event, active_day);
    let leave = move |event: PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if is_mouse {
            pointer_day.set(None);
        }
    };
    let focus = move |_: FocusEvent| {
        spawn(async move {
            let is_keyboard = is_keyboard_focus().await;
            if !is_keyboard {
                return;
            }
            let last = last_day.cloned();
            key_day.set(Some(last));
        });
    };
    let blur = move |_: FocusEvent| {
        key_day.set(None);
        pointer_day.set(None);
    };
    // The four step keys always keep the page from scrolling, as React
    // prevents their default even at the ends of the bar.
    let step = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key == "Escape" {
            key_day.set(None);
            return;
        }
        if !is_step_key(&key) {
            return;
        }
        event.prevent_default();
        spawn(async move {
            let first_day = first_day_for(&key).await;
            let held = *key_day.peek();
            let last = last_day.cloned();
            let current = held.unwrap_or(last);
            let next = stepped_day_of(&key, current, first_day);
            let Some(next) = next else {
                return;
            };
            pointer_day.set(None);
            key_day.set(Some(next));
        });
    };

    rsx! {
        div { class: "relative [--day-count:45] [--first-day:45] @md:[--day-count:90] @md:[--first-day:0]",
            div {
                role: "group",
                tabindex: "0",
                aria_label: "Uptime of {service.name}, day by day. Use the arrow keys to read each day.",
                onpointerleave: leave,
                onfocus: focus,
                onblur: blur,
                onkeydown: step,
                class: BAR,
                for (day, class) in cells {
                    span {
                        key: "{day}",
                        "data-day": "{day}",
                        class,
                        onpointermove: move |_| pointer_day.set(Some(day)),
                        onpointerdown: move |_| pointer_day.set(Some(day)),
                    }
                }
            }
            div {
                "aria-hidden": "true",
                style: bubble_style,
                class: "pointer-events-none absolute bottom-full z-10 mb-1.5 w-0",
                div { class: bubble_class,
                    span { class: "text-muted-foreground tabular-nums", "{shown_date}" }
                    span { class: "font-medium", "{shown_word}" }
                    span { class: "text-muted-foreground tabular-nums", "{shown_minutes}" }
                }
            }
            span { aria_live: "polite", class: "sr-only",
                if is_reading_by_keys {
                    "{spoken_reading}"
                }
            }
        }
    }
}

/// One service: its state, its uptime over the 90 days and the bar of
/// those days. The button picks the service the chart shows.
#[component]
fn ServiceRow(
    service: &'static Service,
    is_selected: bool,
    is_degraded: bool,
    is_pressed: bool,
    #[props(!optional)] today_event: Option<DayEvent>,
    #[props(!optional)] demo_day: Option<usize>,
    on_select: EventHandler<ServiceId>,
) -> Element {
    let tint = selected_tint_of(is_selected);
    let row_class = cn(&[ROW, tint]);
    let row_tone = row_tone_of(is_selected);
    let pressed = pressed_quiet_of(is_pressed);
    let button_class = cn(&[ROW_BUTTON, row_tone, pressed]);
    let dot_tone = dot_tone_of(is_degraded);
    let dot_class = cn(&[
        "size-2 shrink-0 rounded-full transition-colors duration-300",
        dot_tone,
    ]);
    let state_tone = state_tone_of(is_degraded);
    let state_class = cn(&["text-xs transition-colors duration-300", state_tone]);
    let lost_today = today_event.map_or(0, |event| event.minutes);
    let uptime = uptime_of(service.id, lost_today);
    let uptime_text = uptime_text_of(uptime);

    rsx! {
        li { class: row_class,
            button {
                r#type: "button",
                aria_pressed: "{is_selected}",
                onclick: move |_| on_select.call(service.id),
                class: button_class,
                span { "aria-hidden": "true", class: dot_class }
                span { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    span { class: "truncate text-[13px] font-medium", "{service.name}" }
                    span { class: state_class,
                        WordRoll {
                            text: state_word_of(is_degraded),
                            labels: state_words(),
                        }
                    }
                }
                span { class: "flex shrink-0 flex-col items-end leading-tight",
                    span { class: "text-[13px] font-medium tabular-nums", "{uptime_text}%" }
                    span { class: "text-muted-foreground text-xs", "uptime over {DAY_COUNT} days" }
                }
            }
            UptimeBar { service, today_event, demo_day }
            div {
                "aria-hidden": "true",
                class: "text-muted-foreground flex justify-between text-[11px]",
                span { class: "@md:hidden", "{PHONE_DAYS} days ago" }
                span { class: "hidden @md:inline", "{DAY_COUNT} days ago" }
                span { "Today" }
            }
        }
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

fn is_pressed_of(service_id: ServiceId, pressed: Option<&'static str>) -> bool {
    let control = format!("service-{}", service_id.value());
    pressed.is_some_and(|current| current == control)
}

/// The four services, each with its state, uptime and bar of days.
#[component]
pub fn ServiceList(
    selected: ServiceId,
    has_fault_today: bool,
    is_fault_open: bool,
    #[props(!optional)] demo_reading: Option<Reading>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_select: EventHandler<ServiceId>,
) -> Element {
    rsx! {
        section { aria_label: "Services", class: LIST,
            ul { class: "flex flex-col gap-0.5",
                for service in SERVICES.iter() {
                    ServiceRow {
                        key: "{service.id.value()}",
                        service,
                        is_selected: selected == service.id,
                        is_degraded: service.id == ServiceId::Models && is_fault_open,
                        is_pressed: is_pressed_of(service.id, pressed),
                        today_event: today_event_of(service.id, has_fault_today),
                        demo_day: demo_day_of(service.id, demo_reading),
                        on_select,
                    }
                }
            }
        }
    }
}
