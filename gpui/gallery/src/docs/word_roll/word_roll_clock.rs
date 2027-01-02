use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{now_ms, wait_ms};

use crate::components::core::word_roll::WordRoll;

#[derive(Clone)]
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

const MINUTE_MS: f64 = 60_000.0;
const ROTATE_MS: u64 = 4000;
const MINUTES_PER_HOUR: i64 = 60;
const MINUTES_PER_DAY: i64 = 1440;
const WIDEST_TIME: &str = "00:00";

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .max_w_96()
        .items_baseline()
        .gap_1p5()
        .rounded(theme().radius_xl)
        .px_4()
        .py_3()
        .text_size(px(13.0))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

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

fn current_minute() -> i64 {
    let minutes = now_ms() / MINUTE_MS;
    minutes as i64
}

async fn follow_minutes(minute: Signal<i64>) {
    loop {
        let into_minute = now_ms() % MINUTE_MS;
        let until_next = MINUTE_MS - into_minute;
        wait_ms(until_next.ceil() as u64).await;
        minute.set(current_minute());
    }
}

async fn turn_offices(office_index: Signal<usize>) {
    loop {
        wait_ms(ROTATE_MS).await;
        let index = *office_index.peek();
        let next = next_office_of(index);
        office_index.set(next);
    }
}

fn stop_turning(turning: CopyValue<Option<Task>>) {
    let task = std::mem::take(&mut *turning.write());
    let Some(task) = task else {
        return;
    };
    task.cancel();
}

pub struct WordRollClock {
    key: Key,
}

component!(WordRollClock);
ndekoui_gpui::default_new!(WordRollClock);

#[allow(dead_code)]
impl WordRollClock {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WordRollClock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let minute = use_signal(window, cx, current_minute);
        use_hook(window, cx, || spawn(follow_minutes(minute)));
        let office_index = use_signal(window, cx, || 0_usize);
        let turning = use_hook(window, cx, || CopyValue::new(None::<Task>));

        use_effect(window, cx, move || {
            let should_reduce = should_reduce_motion();
            stop_turning(turning);
            if should_reduce {
                return;
            }
            let turn = turn_offices(office_index);
            let task = spawn(turn);
            turning.set(Some(task));
        });

        let shown_minute = minute();
        let shown_office = office_index();
        let text = clock_text_of(shown_minute, shown_office);
        let spoken_clock = spoken_clock_of(shown_minute);

        div()
            .look(card_look())
            .child(
                div()
                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                    .child("Remote team"),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().foreground.opacity(0.3)))
                    .child("·"),
            )
            .child(
                WordRoll::new()
                    .look(Look::new().text_color(theme().muted_foreground).tabular())
                    .text(text)
                    .labels(clock_labels())
                    .accessible_text(spoken_clock),
            )
    }
}
