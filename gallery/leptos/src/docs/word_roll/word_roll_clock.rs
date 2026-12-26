use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::components::core::word_roll::WordRoll;

struct Office {
    city: &'static str,
    utc_offset_minutes: i64,
}

const OFFICES: [Office; 3] = [
    Office {
        city: "Lindmere",
        utc_offset_minutes: 0,
    },
    Office {
        city: "Port Avelin",
        utc_offset_minutes: 180,
    },
    Office {
        city: "Tavaro",
        utc_offset_minutes: 480,
    },
];

const ROTATE: Duration = Duration::from_millis(4000);
const MINUTE: Duration = Duration::from_millis(60_000);
const MINUTE_MS: f64 = 60_000.0;
const MINUTES_PER_HOUR: i64 = 60;
const MINUTES_PER_DAY: i64 = 1440;
const WIDEST_TIME: &str = "00:00";
const VISIBILITY_CHANGE: &str = "visibilitychange";

const CARD: &str = "bg-card hairline-ring ring-border flex w-full max-w-sm items-baseline gap-1.5 rounded-xl px-4 py-3 text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn clock_labels() -> Vec<String> {
    let mut labels = Vec::new();
    for office in &OFFICES {
        let label = format!("{} {WIDEST_TIME}", office.city);
        labels.push(label);
    }
    labels
}

fn current_minute() -> i64 {
    let now = js_sys::Date::now();
    let elapsed_minutes = now / MINUTE_MS;
    let whole_minutes = elapsed_minutes.floor();
    whole_minutes as i64
}

fn until_next_minute() -> Duration {
    let now = js_sys::Date::now();
    let into_minute = now % MINUTE_MS;
    let remaining_ms = MINUTE_MS - into_minute;
    Duration::from_millis(remaining_ms as u64)
}

fn two_digits(value: i64) -> String {
    format!("{value:02}")
}

fn time_at(minute: i64, office: &Office) -> String {
    let utc_minute_of_day = minute % MINUTES_PER_DAY;
    let shifted = utc_minute_of_day + office.utc_offset_minutes;
    let wrapped = shifted + MINUTES_PER_DAY;
    let local_minute = wrapped % MINUTES_PER_DAY;
    let hours = local_minute / MINUTES_PER_HOUR;
    let minutes = local_minute % MINUTES_PER_HOUR;
    let hours_text = two_digits(hours);
    let minutes_text = two_digits(minutes);
    format!("{hours_text}:{minutes_text}")
}

fn next_office_of(index: usize) -> usize {
    let next = index + 1;
    next % OFFICES.len()
}

fn spoken_clock_of(minute: i64) -> String {
    let mut times = Vec::new();
    for office in &OFFICES {
        let time = time_at(minute, office);
        let entry = format!("{} {time}", office.city);
        times.push(entry);
    }
    let list = times.join(", ");
    format!("Team hours: {list}")
}

fn clock_text_of(minute: i64, office_index: usize) -> String {
    let office = &OFFICES[office_index];
    let time = time_at(minute, office);
    format!("{} {time}", office.city)
}

fn clear_interval(interval: Option<IntervalHandle>) {
    let Some(interval) = interval else {
        return;
    };
    interval.clear();
}

struct MinuteWatch {
    timeout: Option<TimeoutHandle>,
    interval: Rc<Cell<Option<IntervalHandle>>>,
    on_visibility_change: Closure<dyn Fn()>,
}

impl MinuteWatch {
    fn new(on_change: impl Fn() + Clone + 'static) -> Self {
        let interval = Rc::new(Cell::new(None));
        let kept_interval = Rc::clone(&interval);
        let on_tick = on_change.clone();
        let start_ticking = move || {
            on_tick();
            let started = set_interval_with_handle(on_tick, MINUTE).ok();
            kept_interval.set(started);
        };
        let delay = until_next_minute();
        let timeout = set_timeout_with_handle(start_ticking, delay).ok();
        let on_visibility_change = Closure::<dyn Fn()>::new(on_change);
        let listener = on_visibility_change.as_ref().unchecked_ref();
        let _ = document().add_event_listener_with_callback(VISIBILITY_CHANGE, listener);
        Self {
            timeout,
            interval,
            on_visibility_change,
        }
    }
}

impl Drop for MinuteWatch {
    fn drop(&mut self) {
        if let Some(timeout) = self.timeout {
            timeout.clear();
        }
        let interval = self.interval.take();
        clear_interval(interval);
        let listener = self.on_visibility_change.as_ref().unchecked_ref();
        let _ = document().remove_event_listener_with_callback(VISIBILITY_CHANGE, listener);
    }
}

#[component]
fn ClockPlaceholder() -> impl IntoView {
    let mut spans = Vec::new();
    for label in clock_labels() {
        let span = view! { <span class="invisible col-start-1 row-start-1">{label}</span> };
        spans.push(span);
    }
    view! {
        <span aria-hidden="true" class="inline-grid">
            {spans}
        </span>
    }
}

#[component]
pub fn WordRollClock() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let minute = RwSignal::new(None::<i64>);
    let office_index = RwSignal::new(0_usize);

    let read_minute = move || {
        let next = Some(current_minute());
        let is_new = minute.get_untracked() != next;
        if is_new {
            minute.set(next);
        }
    };

    Effect::new(move |_| {
        read_minute();
        let watch = MinuteWatch::new(read_minute);
        let _ = StoredValue::new_local(watch);
    });

    Effect::new(move |_| {
        let should_reduce = should_reduce_motion.get();
        if should_reduce {
            return;
        }
        let rotate = move || {
            let index = office_index.get_untracked();
            let next = next_office_of(index);
            office_index.set(next);
        };
        let started = set_interval_with_handle(rotate, ROTATE).ok();
        on_cleanup(move || clear_interval(started));
    });

    let has_minute = Memo::new(move |_| minute.get().is_some());
    let text = Signal::derive(move || {
        let shown_minute = minute.get()?;
        let index = office_index.get();
        let text = clock_text_of(shown_minute, index);
        Some(text)
    });
    let spoken_clock = Signal::derive(move || {
        let shown_minute = minute.get()?;
        let spoken = spoken_clock_of(shown_minute);
        Some(spoken)
    });

    view! {
        <div class=CARD>
            <span class="font-medium">"Remote team"</span>
            <span aria-hidden="true" class="text-foreground/30">
                "·"
            </span>
            <Show when=move || has_minute.get() fallback=|| view! { <ClockPlaceholder /> }>
                <WordRoll
                    text=text
                    labels=clock_labels()
                    accessible_text=spoken_clock
                    class="text-muted-foreground tabular-nums"
                />
            </Show>
        </div>
    }
}
