use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CircleCheckIcon, CircleDashedIcon, CircleXIcon, Icon, IconProps, TriangleAlertIcon, XIcon,
};
use ndekoui_dioxus::number_format::{NumberFormatOptions, NumberStyle};

use self::parts::chart_card::ChartCard;
use self::parts::data_table::{DataRow, DataTable};
use self::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use self::parts::format::{day_labels_of, formatted, js_number, noun_of};
use self::parts::plot::PLOT_SURFACE;
use self::parts::readout::{Readout, ReadoutTitle};
use self::parts::scale::{column_center_of, positions_to};
use self::parts::use_chart_demo::use_chart_demo;
use self::parts::use_plot_width::use_plot_width;
use self::parts::use_reading::use_reading;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::hold;
use crate::components::chat_motion::Fold;
use crate::components::live_region::LiveRegion;

#[derive(Clone, Copy, Debug, PartialEq)]
enum UptimeState {
    Up,
    Degraded,
    Down,
    NoData,
}

#[derive(Clone, Debug, PartialEq)]
struct UptimeDay {
    label: String,
    state: UptimeState,
    /// How long the service was degraded or down that day.
    minutes: Option<u32>,
    /// What happened, in one line.
    note: Option<&'static str>,
}

/// The counts of days a bar can show, most first. Each needs 3px a day and 2px between two days.
const DAY_COUNTS: [usize; 3] = [90, 60, 30];

const FEWEST_DAYS: usize = 30;

const DAY_PITCH_PX: f64 = 5.0;

const DAY_GAP_PX: f64 = 2.0;

const FALLBACK_WIDTH: f64 = 420.0;

const MINUTES_PER_DAY: f64 = 1440.0;

const UPTIME: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Percent,
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

const PLOT_CLASSES: &str = "flex h-8 cursor-pointer items-stretch gap-0.5";

const DAY_MARK: &str = "min-w-0 flex-1 origin-bottom rounded-[2px] transition-transform duration-100 ease-(--ease-out-strong)";

const SELECTED_MARK: &str = "pointer-events-none absolute top-full left-0 size-0 transition-transform duration-200 ease-(--ease-out-strong)";

const CLOSE_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-md transition-colors duration-150 outline-none focus-visible:ring-[3px]";

fn fill_of(state: UptimeState) -> &'static str {
    match state {
        UptimeState::Up => "bg-success",
        UptimeState::Degraded => "bg-warning",
        UptimeState::Down => "bg-destructive",
        UptimeState::NoData => "bg-foreground/10",
    }
}

fn tone_of(state: UptimeState) -> &'static str {
    match state {
        UptimeState::Up => "text-success-foreground",
        UptimeState::Degraded => "text-warning-foreground",
        UptimeState::Down => "text-destructive-ink",
        UptimeState::NoData => "text-muted-foreground",
    }
}

fn icon_of(state: UptimeState) -> Icon {
    match state {
        UptimeState::Up => CircleCheckIcon,
        UptimeState::Degraded => TriangleAlertIcon,
        UptimeState::Down => CircleXIcon,
        UptimeState::NoData => CircleDashedIcon,
    }
}

fn word_of(state: UptimeState) -> &'static str {
    match state {
        UptimeState::Up => "Up",
        UptimeState::Degraded => "Degraded",
        UptimeState::Down => "Down",
        UptimeState::NoData => "No data",
    }
}

fn glyph_of(state: UptimeState, lead: &str) -> Element {
    let icon = icon_of(state);
    let classes = cn(&[lead, tone_of(state)]);
    icon(IconProps {
        class: Some(classes),
        ..Default::default()
    })
}

fn width_of_days(count: usize) -> f64 {
    let pitches = count as f64 * DAY_PITCH_PX;
    pitches - DAY_GAP_PX
}

/// The most days that fit, so the bars thin out on a narrow piece and nothing scrolls sideways.
fn fitting_day_count_of(width: f64) -> usize {
    let fitting = DAY_COUNTS
        .iter()
        .find(|count| width_of_days(**count) <= width);
    fitting.copied().unwrap_or(FEWEST_DAYS)
}

fn duration_of(minutes: u32) -> String {
    if minutes < 60 {
        return format!("{minutes} min");
    }
    let hours = minutes / 60;
    let rest = minutes % 60;
    if rest == 0 {
        return format!("{hours} h");
    }
    format!("{hours} h {rest} min")
}

fn state_words_of(day: &UptimeDay) -> String {
    if day.state == UptimeState::Up {
        return String::from("Up all day");
    }
    if day.state == UptimeState::NoData {
        return String::from("No data");
    }
    let word = word_of(day.state);
    let Some(minutes) = day.minutes else {
        return word.to_string();
    };
    let duration = duration_of(minutes);
    format!("{word} for {duration}")
}

fn has_data(day: &UptimeDay) -> bool {
    day.state != UptimeState::NoData
}

fn down_minutes_of(day: &UptimeDay) -> f64 {
    if day.state != UptimeState::Down {
        return 0.0;
    }
    let minutes = day.minutes.map(f64::from);
    minutes.unwrap_or(MINUTES_PER_DAY)
}

/// The share of the measured time the service was not down. Days without data are left out of it.
fn uptime_of(days: &[UptimeDay]) -> Option<f64> {
    let measured: Vec<&UptimeDay> = days.iter().filter(|day| has_data(day)).collect();
    if measured.is_empty() {
        return None;
    }
    let mut down_minutes = 0.0;
    for day in &measured {
        down_minutes += down_minutes_of(day);
    }
    let total_minutes = measured.len() as f64 * MINUTES_PER_DAY;
    let down_share = down_minutes / total_minutes;
    Some(1.0 - down_share)
}

fn uptime_text_of(days: &[UptimeDay]) -> String {
    let Some(uptime) = uptime_of(days) else {
        return String::from("No data");
    };
    let percent = formatted(uptime, &UPTIME);
    format!("{percent} uptime")
}

fn count_of(days: &[UptimeDay], state: UptimeState) -> usize {
    days.iter().filter(|day| day.state == state).count()
}

fn summary_of(service: &str, days: &[UptimeDay]) -> String {
    let uptime = uptime_text_of(days);
    let degraded = count_of(days, UptimeState::Degraded);
    let down = count_of(days, UptimeState::Down);
    let degraded_days = noun_of(degraded as f64, "day", "days");
    let down_days = noun_of(down as f64, "day", "days");
    let total = days.len();
    format!(
        "{service}: {uptime} over the last {total} days, {degraded} {degraded_days} degraded, {down} {down_days} with an outage."
    )
}

/// An index counted in every day, as an index in the days that are shown. `None` when it is not shown.
fn shown_index_of(index: Option<usize>, hidden_count: usize) -> Option<usize> {
    let index = index?;
    index.checked_sub(hidden_count)
}

fn lifted_of(is_lifted: bool) -> &'static str {
    if is_lifted {
        return "scale-y-[1.15]";
    }
    ""
}

fn day_mark_classes_of(day: &UptimeDay, is_lifted: bool) -> String {
    cn(&[DAY_MARK, fill_of(day.state), lifted_of(is_lifted)])
}

fn words_of(day: Option<&UptimeDay>) -> Option<String> {
    let day = day?;
    let words = state_words_of(day);
    Some(words)
}

/// A day is said when the arrow keys reach it, and its note when it is the one kept open.
fn spoken_of(
    day: Option<&UptimeDay>,
    is_reading_by_keys: bool,
    selected_day: Option<&UptimeDay>,
) -> String {
    let Some(day) = day else {
        return String::new();
    };
    if !is_reading_by_keys {
        return String::new();
    }
    let words = state_words_of(day);
    let reading = format!("{}: {words}", day.label);
    let is_selected = selected_day == Some(day);
    if !is_selected {
        return reading;
    }
    let note = day.note.unwrap_or("Details open");
    format!("{reading}. {note}")
}

fn row_of(index: usize, day: &UptimeDay) -> DataRow {
    let note = day.note.unwrap_or_default();
    DataRow {
        id: format!("{index}-{}", day.label),
        label: day.label.clone(),
        cells: vec![state_words_of(day), note.to_string()],
    }
}

/// The details of the day kept open under the bar, with a button that closes them.
#[component]
fn DayDetail(day: UptimeDay, on_clear: EventHandler<()>) -> Element {
    let glyph = glyph_of(day.state, "mt-[3px] size-3.5 shrink-0");
    let words = state_words_of(&day);
    rsx! {
        div { class: "bg-foreground/[0.04] mt-1.5 flex items-start gap-2 rounded-md py-1.5 ps-2.5 pe-1 text-xs leading-5",
            {glyph}
            p { class: "min-w-0 flex-1 text-pretty",
                span { class: "font-medium", "{day.label}" }
                span { class: "text-muted-foreground", " · {words}" }
                if let Some(note) = day.note {
                    span { class: "text-muted-foreground", ". {note}" }
                }
            }
            button {
                r#type: "button",
                "aria-label": "Close the details of this day",
                onclick: move |_| on_clear.call(()),
                class: CLOSE_BUTTON,
                XIcon { class: "size-3.5" }
            }
        }
    }
}

/// One bar per day for a service: the latest days that fit, read with the pointer or the arrow
/// keys, and one day kept open under the bar with Enter or a click.
#[component]
fn UptimeBar(
    service: &'static str,
    /// The oldest day first. The bar shows as many of the latest days as its width holds.
    days: Vec<UptimeDay>,
    /// The day whose details stay open under the bar, counted in `days`.
    selected_index: Option<usize>,
    on_selected_index_change: EventHandler<Option<usize>>,
    /// Shows the readout of a day without a pointer, for a demonstration. Counted in `days`.
    guide_index: Option<usize>,
) -> Element {
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let mut plot = use_signal(|| None::<Rc<MountedData>>);
    let wanted_count = fitting_day_count_of(plot_width.width());
    let shown_count = wanted_count.min(days.len());
    let hidden_count = days.len() - shown_count;
    let shown = &days[hidden_count..];
    let last_index = shown_count.saturating_sub(1);
    let select_shown = use_callback(move |index: usize| {
        on_selected_index_change.call(Some(index + hidden_count));
    });
    let shown_guide = shown_index_of(guide_index, hidden_count);
    let reading = use_reading(shown_count, last_index, shown_guide, Some(select_shown));
    let shown_index = reading.shown_index();
    let shown_day = shown.get(shown_index);
    let selected_shown_index = shown_index_of(selected_index, hidden_count);
    let selected_day = selected_index.and_then(|index| days.get(index));
    let mut kept = use_hook(|| CopyValue::new(None::<UptimeDay>));
    if let Some(day) = selected_day {
        kept.set(Some(day.clone()));
    }
    let kept_day = kept.cloned();
    let is_open = selected_day.is_some();
    let is_readout_shown = reading.is_active() && shown_day.is_some();
    let shown_state = shown_day.map_or(UptimeState::NoData, |day| day.state);
    let shown_glyph = glyph_of(shown_state, "size-3.5 shrink-0");
    let shown_label = shown_day.map(|day| day.label.clone());
    let shown_words = words_of(shown_day);
    let spoken = spoken_of(shown_day, reading.is_reading_by_keys(), selected_day);
    let safe_count = shown_count.max(1);
    let selected_ratio = column_center_of(selected_shown_index.unwrap_or(0), safe_count);
    let selected_share = js_number(selected_ratio * 100.0);
    let ratio = column_center_of(shown_index, safe_count);
    let uptime_text = uptime_text_of(shown);
    let summary = summary_of(service, shown);
    let is_active = reading.is_active();
    let marks: Vec<String> = shown
        .iter()
        .enumerate()
        .map(|(index, day)| {
            let is_lifted = is_active && index == shown_index;
            day_mark_classes_of(day, is_lifted)
        })
        .collect();
    let rows: Vec<DataRow> = shown
        .iter()
        .enumerate()
        .map(|(index, day)| row_of(index, day))
        .collect();
    let columns = vec![
        String::from("Day"),
        String::from("State"),
        String::from("What happened"),
    ];
    let plot_classes = cn(&[PLOT_SURFACE, PLOT_CLASSES]);
    let press_key = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        reading.press_key(event);
        if is_escape {
            on_selected_index_change.call(None);
        }
    };
    // The details fold away with the button that closed them, so the focus goes back to the days.
    let close_details = move |()| {
        on_selected_index_change.call(None);
        let element = plot.peek().clone();
        let Some(element) = element else {
            return;
        };
        spawn(async move {
            let _ = element.set_focus(true).await;
        });
    };
    rsx! {
        div { class: "relative flex flex-col",
            div { class: "flex flex-wrap items-baseline justify-between gap-x-3 gap-y-0.5 pb-1.5",
                span { class: "min-w-0 text-[13px] font-medium text-pretty", "{service}" }
                span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                    "{uptime_text} · {shown_count} days"
                }
            }
            div {
                role: "group",
                tabindex: "0",
                "aria-label": "{summary} Use the arrow keys to read each day, Enter to keep its details open.",
                class: "{plot_classes}",
                onresize: move |event| plot_width.measure(event),
                onmounted: move |event| {
                    plot.set(Some(event.data()));
                    reading.mount(event);
                },
                onpointermove: move |event| reading.point_at(event),
                onpointerdown: move |event| reading.point_at(event),
                onpointerleave: move |event| reading.leave(event),
                onfocus: move |_| reading.focus(),
                onblur: move |_| reading.blur(),
                onkeydown: press_key,
                onclick: move |event| reading.click(event),
                for (index, classes) in marks.into_iter().enumerate() {
                    span {
                        key: "{index}",
                        "aria-hidden": "true",
                        class: "{classes}",
                    }
                }
                if selected_shown_index.is_some() {
                    span {
                        "aria-hidden": "true",
                        class: SELECTED_MARK,
                        style: "transform:translateX({selected_share}cqw)",
                        span { class: "bg-foreground absolute top-0.5 size-1 -translate-x-1/2 rounded-full" }
                    }
                }
                Readout {
                    ratio,
                    top: 0.0,
                    is_visible: is_readout_shown,
                    is_gliding: reading.is_gliding(),
                    has_crosshair: false,
                    ReadoutTitle {
                        if let Some(label) = shown_label {
                            "{label}"
                        }
                    }
                    span { class: "flex items-center gap-1.5 text-[13px] font-medium",
                        {shown_glyph}
                        if let Some(words) = shown_words {
                            "{words}"
                        }
                    }
                }
            }
            Fold { open: is_open,
                if let Some(day) = kept_day {
                    DayDetail { day, on_clear: close_details }
                }
            }
            LiveRegion { message: spoken }
            DataTable {
                caption: format!("{service}, day by day"),
                columns,
                rows,
            }
        }
    }
}

struct Incident {
    day: usize,
    state: UptimeState,
    minutes: u32,
    note: &'static str,
}

struct Service {
    id: &'static str,
    name: &'static str,
    /// The first day the service was measured. Before it, there is no data.
    measured_from: usize,
    /// What went wrong, by day.
    incidents: &'static [Incident],
}

const DAY_TOTAL: usize = 90;

const SERVICES: [Service; 3] = [
    Service {
        id: "api",
        name: "API",
        measured_from: 0,
        incidents: &[
            Incident {
                day: 47,
                state: UptimeState::Degraded,
                minutes: 14,
                note: "A slow database replica was taken out of rotation",
            },
            Incident {
                day: 71,
                state: UptimeState::Down,
                minutes: 18,
                note: "A bad deploy was rolled back",
            },
            Incident {
                day: 84,
                state: UptimeState::Degraded,
                minutes: 42,
                note: "Search answered slowly while its index was rebuilt",
            },
        ],
    },
    Service {
        id: "dashboard",
        name: "Dashboard",
        measured_from: 0,
        incidents: &[
            Incident {
                day: 62,
                state: UptimeState::Degraded,
                minutes: 25,
                note: "Charts loaded slowly for accounts in one region",
            },
            Incident {
                day: 71,
                state: UptimeState::Degraded,
                minutes: 18,
                note: "Pages showed stale figures during the API rollback",
            },
        ],
    },
    Service {
        id: "webhooks",
        name: "Webhooks",
        measured_from: 44,
        incidents: &[
            Incident {
                day: 58,
                state: UptimeState::Degraded,
                minutes: 37,
                note: "Deliveries ran up to five minutes late",
            },
            Incident {
                day: 79,
                state: UptimeState::Down,
                minutes: 72,
                note: "Deliveries were queued, then replayed in order",
            },
        ],
    },
];

const STATES: [UptimeState; 4] = [
    UptimeState::Up,
    UptimeState::Degraded,
    UptimeState::Down,
    UptimeState::NoData,
];

const API_INCIDENT: usize = 84;

const WEBHOOKS_OUTAGE: usize = 79;

const GUIDE_STEP_MS: u64 = 200;

fn day_of(service: &Service, label: &str, index: usize) -> UptimeDay {
    let label = label.to_string();
    if index < service.measured_from {
        return UptimeDay {
            label,
            state: UptimeState::NoData,
            minutes: None,
            note: None,
        };
    }
    let incident = service
        .incidents
        .iter()
        .find(|incident| incident.day == index);
    let Some(incident) = incident else {
        return UptimeDay {
            label,
            state: UptimeState::Up,
            minutes: None,
            note: None,
        };
    };
    UptimeDay {
        label,
        state: incident.state,
        minutes: Some(incident.minutes),
        note: Some(incident.note),
    }
}

fn days_of(service: &Service, labels: &[String]) -> Vec<UptimeDay> {
    labels
        .iter()
        .enumerate()
        .map(|(index, label)| day_of(service, label, index))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Guide {
    service_id: &'static str,
    index: usize,
}

fn guides_to(service_id: &'static str, from: usize, to: usize) -> Vec<Guide> {
    let positions = positions_to(from, to);
    positions
        .into_iter()
        .map(|index| Guide { service_id, index })
        .collect()
}

fn guide_index_of(guide: Option<Guide>, service_id: &str) -> Option<usize> {
    let guide = guide?;
    if guide.service_id == service_id {
        return Some(guide.index);
    }
    None
}

fn select_in(
    selection: &mut HashMap<&'static str, usize>,
    service_id: &'static str,
    index: Option<usize>,
) {
    let Some(index) = index else {
        selection.remove(service_id);
        return;
    };
    selection.insert(service_id, index);
}

/// What each colour of a day stands for.
#[component]
fn StateLegend() -> Element {
    let items: Vec<(&str, String)> = STATES
        .iter()
        .map(|state| {
            let word = word_of(*state);
            let classes = cn(&["size-2 rounded-[2px]", fill_of(*state)]);
            (word, classes)
        })
        .collect();
    rsx! {
        ul {
            "aria-label": "What the colours mean",
            class: "flex flex-wrap gap-x-4 gap-y-1",
            for (word, classes) in items {
                li { key: "{word}", class: "flex items-center gap-1.5 text-xs",
                    span { "aria-hidden": "true", class: "{classes}" }
                    "{word}"
                }
            }
        }
    }
}

/// Three services, one bar per day: up, degraded, down or no data. Each bar reads one day at a
/// time and keeps the details of a day open under it.
#[component]
pub fn Chart09() -> Element {
    let mut guide = use_signal(|| None::<Guide>);
    let mut selection = use_signal(HashMap::<&'static str, usize>::new);
    let mut select = move |service_id: &'static str, index: Option<usize>| {
        let mut current = selection.write();
        select_in(&mut current, service_id, index);
    };
    let set_guide = move |next: Guide| guide.set(Some(next));
    let to_api_incident = guides_to("api", 78, API_INCIDENT);
    let to_webhooks_outage = guides_to("webhooks", 73, WEBHOOKS_OUTAGE);
    let first_walk = WalkOptions {
        start_after: 1200,
        step_ms: GUIDE_STEP_MS,
    };
    let second_walk = WalkOptions {
        start_after: 2400,
        step_ms: GUIDE_STEP_MS,
    };
    let mut steps = walk_steps(&to_api_incident, set_guide, first_walk);
    steps.push(AutoplayStep::new(900.0, move || {
        select("api", Some(API_INCIDENT));
    }));
    steps.extend(walk_steps(&to_webhooks_outage, set_guide, second_walk));
    steps.push(AutoplayStep::new(900.0, move || {
        select("webhooks", Some(WEBHOOKS_OUTAGE));
    }));
    steps.push(AutoplayStep::new(2400.0, move || guide.set(None)));
    steps.push(AutoplayStep::new(800.0, hold));
    let options = AutoplayOptions::new().loop_after(1600.0).on_reset(move || {
        guide.set(None);
        selection.set(HashMap::new());
    });
    let (demo, kept) = use_chart_demo(steps, options);
    let shown_guide = while_demonstrating(demo.is_autoplaying(), guide());
    let labels = use_hook(|| day_labels_of("2026-03-01", DAY_TOTAL, 1));
    let current = selection();
    rsx! {
        div {
            class: "flex min-h-[25.5rem] w-full max-w-[34rem]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            ChartCard {
                title: "Uptime",
                note: "Illustrative",
                summary: "Three services, one bar per day: up, degraded, down or no data.",
                class: "w-full",
                div { class: "flex flex-col gap-4",
                    for service in SERVICES {
                        UptimeBar {
                            key: "{service.id}",
                            service: service.name,
                            days: days_of(&service, &labels),
                            selected_index: current.get(service.id).copied(),
                            on_selected_index_change: move |index| select(service.id, index),
                            guide_index: guide_index_of(shown_guide, service.id),
                        }
                    }
                }
                StateLegend {}
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
