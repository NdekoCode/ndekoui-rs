//! The city clock of ndekoui's Word Roll page, as
//! `app/docs/word-roll/word-roll-clock.tsx` draws it: the hours of a remote
//! team, one office at a time.

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::word_roll::WordRoll;
use crate::site::page_events::use_page_events;
use crate::site::page_timer::wait_ms;

/// An office of the team, with its offset from UTC.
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

/// How long each office shows, in milliseconds.
const ROTATE_MS: u64 = 4000;
const MINUTES_PER_HOUR: i64 = 60;
const MINUTES_PER_DAY: i64 = 1440;
/// The widest time, which every label holds so the clock keeps its width.
const WIDEST_TIME: &str = "00:00";

const CARD: &str = "bg-card hairline-ring ring-border flex w-full max-w-sm items-baseline gap-1.5 rounded-xl px-4 py-3 text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Sends the minutes since the epoch, as `currentMinute` reads them: at
/// once, when the next minute starts, then every minute, and each time the
/// tab comes back, as `subscribeToMinutes` reads them again, since timers are
/// throttled in a hidden tab. Stops when it receives `null`.
const MINUTE_WATCH: &str = r#"
const minuteMs = 60000;
const sendMinute = () => {
  const now = Date.now();
  const elapsedMinutes = now / minuteMs;
  const minute = Math.floor(elapsedMinutes);
  dioxus.send(minute);
};
sendMinute();
const startedAt = Date.now();
const intoMinute = startedAt % minuteMs;
const untilNextMinute = minuteMs - intoMinute;
let interval;
const timeout = setTimeout(() => {
  sendMinute();
  interval = setInterval(sendMinute, minuteMs);
}, untilNextMinute);
document.addEventListener("visibilitychange", sendMinute);
await dioxus.recv();
clearTimeout(timeout);
clearInterval(interval);
document.removeEventListener("visibilitychange", sendMinute);
"#;

/// Every office's line at its widest time, as `CLOCK_LABELS` holds them.
fn clock_labels() -> Vec<String> {
    let mut labels = Vec::new();
    for office in &OFFICES {
        let label = format!("{} {WIDEST_TIME}", office.city);
        labels.push(label);
    }
    labels
}

fn two_digits(value: i64) -> String {
    format!("{value:02}")
}

/// The time at `office` during `minute`, as `timeAt` writes it, such as
/// `09:05`.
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

/// What a screen reader hears, as `spokenClockOf` writes it: every office's
/// time at once.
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

/// The line the clock rolls: the office shown and its time.
fn clock_text_of(minute: i64, office_index: usize) -> String {
    let office = &OFFICES[office_index];
    let time = time_at(minute, office);
    format!("{} {time}", office.city)
}

/// Turns the clock to the next office every few seconds, for as long as the
/// task that runs it lives.
async fn turn_offices(mut office_index: Signal<usize>) {
    loop {
        wait_ms(ROTATE_MS).await;
        let index = *office_index.peek();
        let next = next_office_of(index);
        office_index.set(next);
    }
}

fn stop_turning(mut turning: CopyValue<Option<Task>>) {
    let task = turning.take();
    let Some(task) = task else {
        return;
    };
    task.cancel();
}

/// The room the clock takes until the page knows the time, as
/// `ClockPlaceholder` holds it: every office's line at its widest time,
/// stacked and invisible.
#[component]
fn ClockPlaceholder() -> Element {
    let labels = clock_labels();
    rsx! {
        span { "aria-hidden": "true", class: "inline-grid",
            for label in labels {
                span {
                    key: "{label}",
                    class: "invisible col-start-1 row-start-1",
                    "{label}"
                }
            }
        }
    }
}

#[component]
pub fn WordRollClock() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    // As the server render of `useSyncExternalStore`, unknown until the page
    // sends it.
    let mut minute = use_signal(|| None::<i64>);
    let office_index = use_signal(|| 0_usize);
    let mut turning = use_hook(|| CopyValue::new(None::<Task>));

    let follow_minute = move |next: i64| {
        let next = Some(next);
        let is_new = *minute.peek() != next;
        if is_new {
            minute.set(next);
        }
    };
    use_page_events(MINUTE_WATCH, follow_minute);

    // Effects run after mount, and again when the preference changes.
    use_effect(move || {
        let should_reduce = should_reduce_motion();
        stop_turning(turning);
        if should_reduce {
            return;
        }
        let turn = turn_offices(office_index);
        let task = spawn(turn);
        turning.set(Some(task));
    });

    let Some(shown_minute) = minute() else {
        return rsx! {
            div { class: CARD,
                span { class: "font-medium", "Remote team" }
                span { "aria-hidden": "true", class: "text-foreground/30", "·" }
                ClockPlaceholder {}
            }
        };
    };
    let shown_office = office_index();
    let text = clock_text_of(shown_minute, shown_office);
    let spoken_clock = spoken_clock_of(shown_minute);

    rsx! {
        div { class: CARD,
            span { class: "font-medium", "Remote team" }
            span { "aria-hidden": "true", class: "text-foreground/30", "·" }
            WordRoll {
                text,
                labels: clock_labels(),
                accessible_text: spoken_clock,
                class: "text-muted-foreground tabular-nums",
            }
        }
    }
}
