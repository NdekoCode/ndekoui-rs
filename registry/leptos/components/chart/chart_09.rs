use std::collections::HashMap;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::aria_interactions::focus_without_scrolling;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    CircleCheckIcon, CircleDashedIcon, CircleXIcon, Icon, IconProps, TriangleAlertIcon, XIcon,
};
use ndekoui_leptos::motion::BothNodes;
use ndekoui_leptos::number_format::{NumberFormatOptions, NumberStyle};

use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{day_labels_of, formatted, js_number, noun_of};
use super::parts::plot::PLOT_SURFACE;
use super::parts::readout::{Readout, ReadoutTitle};
use super::parts::scale::{column_center_of, positions_to};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::use_reading;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_region::LiveRegion;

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

fn words_of(day: Option<UptimeDay>) -> Option<String> {
    let day = day?;
    let words = state_words_of(&day);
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

/// The day last selected stays written while its details fold away.
fn kept_day_of(day: Option<UptimeDay>, previous: Option<&Option<UptimeDay>>) -> Option<UptimeDay> {
    if day.is_some() {
        return day;
    }
    previous.cloned().flatten()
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
fn DayDetail(day: UptimeDay, on_clear: Callback<()>) -> impl IntoView {
    let icon = icon_of(day.state);
    let icon_classes = cn(&["mt-[3px] size-3.5 shrink-0", tone_of(day.state)]);
    let glyph = icon(IconProps::builder().class(icon_classes).build());
    let words = state_words_of(&day);
    let note = day
        .note
        .map(|note| view! { <span class="text-muted-foreground">". "{note}</span> });
    view! {
        <div class="bg-foreground/[0.04] mt-1.5 flex items-start gap-2 rounded-md py-1.5 ps-2.5 pe-1 text-xs leading-5">
            {glyph}
            <p class="min-w-0 flex-1 text-pretty">
                <span class="font-medium">{day.label}</span>
                <span class="text-muted-foreground">" · "{words}</span>
                {note}
            </p>
            <button
                type="button"
                aria-label="Close the details of this day"
                on:click=move |_| on_clear.run(())
                class=CLOSE_BUTTON
            >
                <XIcon class="size-3.5" />
            </button>
        </div>
    }
}

/// One bar per day for a service: the latest days that fit, read with the pointer or the arrow
/// keys, and one day kept open under the bar with Enter or a click.
#[component]
fn UptimeBar(
    #[prop(into)] service: String,
    /// The oldest day first. The bar shows as many of the latest days as its width holds.
    days: Vec<UptimeDay>,
    /// The day whose details stay open under the bar, counted in `days`.
    #[prop(into)]
    selected_index: Signal<Option<usize>>,
    on_selected_index_change: Callback<Option<usize>>,
    /// Shows the readout of a day without a pointer, for a demonstration. Counted in `days`.
    #[prop(into)]
    guide_index: Signal<Option<usize>>,
) -> impl IntoView {
    let total = days.len();
    let days = StoredValue::new(days);
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let plot = NodeRef::<Div>::new();
    let shown_count = Memo::new(move |_| {
        let wanted = fitting_day_count_of(plot_width.width());
        wanted.min(total)
    });
    let hidden_count = Memo::new(move |_| total - shown_count.get());
    let shown = Memo::new(move |_| {
        let hidden = hidden_count.get();
        days.with_value(|days| days[hidden..].to_vec())
    });
    let last_index = shown_count.get_untracked().saturating_sub(1);
    let select_shown = Callback::new(move |index: usize| {
        let hidden = hidden_count.get_untracked();
        on_selected_index_change.run(Some(index + hidden));
    });
    let shown_guide = Signal::derive(move || shown_index_of(guide_index.get(), hidden_count.get()));
    let reading = use_reading(
        shown_count.into(),
        last_index,
        shown_guide,
        Some(select_shown),
    );
    let shown_day = Memo::new(move |_| {
        let index = reading.shown_index();
        shown.with(|shown| shown.get(index).cloned())
    });
    let selected_shown_index =
        Memo::new(move |_| shown_index_of(selected_index.get(), hidden_count.get()));
    let selected_day = Memo::new(move |_| {
        let index = selected_index.get()?;
        days.with_value(|days| days.get(index).cloned())
    });
    let kept_day = Memo::new(move |previous| kept_day_of(selected_day.get(), previous));
    let is_readout_shown = Signal::derive(move || {
        let has_day = shown_day.with(|day| day.is_some());
        reading.is_active() && has_day
    });
    let shown_state = move || {
        let day = shown_day.get();
        day.map_or(UptimeState::NoData, |day| day.state)
    };
    let spoken = Signal::derive(move || {
        let day = shown_day.get();
        let selected = selected_day.get();
        spoken_of(
            day.as_ref(),
            reading.is_reading_by_keys(),
            selected.as_ref(),
        )
    });
    let safe_count = move || shown_count.get().max(1);
    let selected_style = move || {
        let index = selected_shown_index.get().unwrap_or(0);
        let ratio = column_center_of(index, safe_count());
        let share = js_number(ratio * 100.0);
        format!("transform:translateX({share}cqw)")
    };
    let ratio = Signal::derive(move || column_center_of(reading.shown_index(), safe_count()));
    let is_gliding = Signal::derive(move || reading.is_gliding());
    let uptime_text = move || shown.with(|shown| uptime_text_of(shown));
    let span_text = move || {
        let count = shown_count.get();
        format!("{count} days")
    };
    let service = StoredValue::new(service);
    let plot_label = move || {
        let summary = service.with_value(|service| shown.with(|shown| summary_of(service, shown)));
        format!("{summary} Use the arrow keys to read each day, Enter to keep its details open.")
    };
    let press_key = move |event: leptos::ev::KeyboardEvent| {
        reading.press_key(&event);
        if event.key() == "Escape" {
            on_selected_index_change.run(None);
        }
    };
    // The details fold away with the button that closed them, so the focus goes back to the days.
    let close_details = Callback::new(move |()| {
        on_selected_index_change.run(None);
        let Some(element) = plot.get_untracked() else {
            return;
        };
        focus_without_scrolling(&element);
    });
    let day_marks = move || {
        shown
            .get()
            .into_iter()
            .enumerate()
            .map(|(index, day)| {
                let fill = fill_of(day.state);
                let classes = move || {
                    let is_shown = index == reading.shown_index();
                    let is_lifted = reading.is_active() && is_shown;
                    cn(&[DAY_MARK, fill, lifted_of(is_lifted)])
                };
                view! { <span aria-hidden="true" class=classes></span> }
            })
            .collect_view()
    };
    let has_selection = Memo::new(move |_| selected_shown_index.with(|index| index.is_some()));
    let selected_mark = move || {
        has_selection.get().then(|| {
            view! {
                <span aria-hidden="true" class=SELECTED_MARK style=selected_style>
                    <span class="bg-foreground absolute top-0.5 size-1 -translate-x-1/2 rounded-full"></span>
                </span>
            }
        })
    };
    let shown_label = move || shown_day.get().map(|day| day.label);
    let shown_icon = move || {
        let state = shown_state();
        let icon = icon_of(state);
        let classes = cn(&["size-3.5 shrink-0", tone_of(state)]);
        icon(IconProps::builder().class(classes).build())
    };
    let shown_words = move || words_of(shown_day.get());
    let is_open = Signal::derive(move || selected_day.with(|day| day.is_some()));
    let detail = move || {
        kept_day
            .get()
            .map(|day| view! { <DayDetail day=day on_clear=close_details /> })
    };
    let caption = service.with_value(|service| format!("{service}, day by day"));
    let columns = vec![
        String::from("Day"),
        String::from("State"),
        String::from("What happened"),
    ];
    let rows = Signal::derive(move || {
        shown.with(|shown| {
            shown
                .iter()
                .enumerate()
                .map(|(index, day)| row_of(index, day))
                .collect::<Vec<_>>()
        })
    });
    let plot_classes = cn(&[PLOT_SURFACE, PLOT_CLASSES]);
    view! {
        <div class="relative flex flex-col">
            <div class="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-0.5 pb-1.5">
                <span class="min-w-0 text-[13px] font-medium text-pretty">
                    {service.get_value()}
                </span>
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {uptime_text}" · "{span_text}
                </span>
            </div>
            <div
                node_ref=BothNodes(plot_width.node(), plot)
                role="group"
                tabindex="0"
                aria-label=plot_label
                class=plot_classes
                on:pointermove=move |event| reading.point_at(&event)
                on:pointerdown=move |event| reading.point_at(&event)
                on:pointerleave=move |event| reading.leave(&event)
                on:focus=move |event| reading.focus(&event)
                on:blur=move |_| reading.blur()
                on:keydown=press_key
                on:click=move |event| reading.click(&event)
            >
                {day_marks}
                {selected_mark}
                <Readout
                    ratio=ratio
                    top=0.0
                    is_visible=is_readout_shown
                    is_gliding=is_gliding
                    has_crosshair=false
                >
                    <ReadoutTitle>{shown_label}</ReadoutTitle>
                    <span class="flex items-center gap-1.5 text-[13px] font-medium">
                        {shown_icon}
                        {shown_words}
                    </span>
                </Readout>
            </div>
            <Fold open=is_open>{detail}</Fold>
            <LiveRegion message=spoken />
            <DataTable caption=caption columns=columns rows=rows />
        </div>
    }
    .into_any()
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
fn StateLegend() -> impl IntoView {
    let items = STATES
        .iter()
        .map(|state| {
            let classes = cn(&["size-2 rounded-[2px]", fill_of(*state)]);
            view! {
                <li class="flex items-center gap-1.5 text-xs">
                    <span aria-hidden="true" class=classes></span>
                    {word_of(*state)}
                </li>
            }
        })
        .collect_view();
    view! {
        <ul aria-label="What the colours mean" class="flex flex-wrap gap-x-4 gap-y-1">
            {items}
        </ul>
    }
}

/// Three services, one bar per day: up, degraded, down or no data. Each bar reads one day at a
/// time and keeps the details of a day open under it.
#[component]
pub fn Chart09() -> impl IntoView {
    let guide = RwSignal::new(None::<Guide>);
    let selection = RwSignal::new(HashMap::<&'static str, usize>::new());
    let select = move |service_id: &'static str, index: Option<usize>| {
        selection.update(|current| select_in(current, service_id, index));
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
    let demo = use_chart_demo(steps, options);
    let shown_guide = Signal::derive(move || {
        let is_demonstrating = demo.is_autoplaying.get();
        while_demonstrating(is_demonstrating, guide.get())
    });
    let labels = day_labels_of("2026-03-01", DAY_TOTAL, 1);
    let labels = StoredValue::new(labels);
    let bars = move || {
        SERVICES
            .iter()
            .map(|service| {
                let id = service.id;
                let days = labels.with_value(|labels| days_of(service, labels));
                let selected_index =
                    Signal::derive(move || selection.with(|current| current.get(id).copied()));
                let guide_index = Signal::derive(move || guide_index_of(shown_guide.get(), id));
                let change = Callback::new(move |index: Option<usize>| select(id, index));
                view! {
                    <UptimeBar
                        service=service.name
                        days=days
                        selected_index=selected_index
                        on_selected_index_change=change
                        guide_index=guide_index
                    />
                }
            })
            .collect_view()
    };
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[25.5rem] w-full max-w-[34rem]">
            <ChartCard
                title="Uptime"
                note="Illustrative"
                summary="Three services, one bar per day: up, degraded, down or no data."
                class="w-full"
            >
                <div class="flex flex-col gap-4">{bars}</div>
                <StateLegend />
            </ChartCard>
        </div>
    }
}
