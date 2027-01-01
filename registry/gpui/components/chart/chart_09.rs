use std::collections::HashMap;

use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    CircleCheckIcon, CircleDashedIcon, CircleXIcon, Icon, TriangleAlertIcon, XIcon,
};
use ndekoui_gpui::number_format::{NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_region::LiveRegion;

use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{day_labels_of, formatted, noun_of};
use super::parts::plot::plot_surface_look;
use super::parts::readout::{Readout, ReadoutTitle};
use super::parts::scale::{column_center_of, positions_to};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::use_reading;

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
    minutes: Option<u32>,
    note: Option<&'static str>,
}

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

fn plot_looks() -> Look {
    Look::new()
        .flex()
        .h_8()
        .cursor_pointer()
        .items_stretch()
        .gap_0p5()
}

fn day_mark_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .origin(0.5, 1.0)
        .rounded(px(2.0))
        .transition(Moves::MOVE, 100, Curve::OutStrong)
}

fn selected_mark_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_full()
        .left_0()
        .size_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn close_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn fill_of(state: UptimeState) -> Look {
    match state {
        UptimeState::Up => Look::new().bg(theme().success),
        UptimeState::Degraded => Look::new().bg(theme().warning),
        UptimeState::Down => Look::new().bg(theme().destructive),
        UptimeState::NoData => Look::new().bg(theme().foreground.opacity(0.1)),
    }
}

fn tone_of(state: UptimeState) -> Look {
    match state {
        UptimeState::Up => Look::new().text_color(theme().success_foreground),
        UptimeState::Degraded => Look::new().text_color(theme().warning_foreground),
        UptimeState::Down => Look::new().text_color(theme().destructive_ink),
        UptimeState::NoData => Look::new().text_color(theme().muted_foreground),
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

fn glyph_of(state: UptimeState, lead: Look) -> AnyElement {
    let icon = icon_of(state);
    let looks = cn([lead, tone_of(state)]);
    icon.draw().look(looks).into_any_element()
}

fn width_of_days(count: usize) -> f64 {
    let pitches = count as f64 * DAY_PITCH_PX;
    pitches - DAY_GAP_PX
}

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

fn shown_index_of(index: Option<usize>, hidden_count: usize) -> Option<usize> {
    let index = index?;
    index.checked_sub(hidden_count)
}

fn lifted_of(is_lifted: bool) -> Look {
    if is_lifted {
        return Look::new().scale_y(1.15);
    }
    Look::new()
}

fn day_mark_looks_of(day: &UptimeDay, is_lifted: bool) -> Look {
    cn([day_mark_look(), fill_of(day.state), lifted_of(is_lifted)])
}

fn words_of(day: Option<&UptimeDay>) -> Option<String> {
    let day = day?;
    let words = state_words_of(day);
    Some(words)
}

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

struct DayDetail {
    key: Key,
    day: UptimeDay,
    on_clear: EventHandler<()>,
}

component!(DayDetail);

impl DayDetail {
    #[track_caller]
    pub fn new(day: UptimeDay) -> Self {
        Self {
            key: Key::here(),
            day,
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for DayDetail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { day, on_clear, .. } = self;

        let glyph = glyph_of(
            day.state,
            Look::new().mt(px(3.0)).size_3p5().flex_shrink_0(),
        );
        let words = state_words_of(&day);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .mt_1p5()
                    .flex()
                    .items_start()
                    .gap_2()
                    .rounded(theme().radius_md)
                    .py_1p5()
                    .pl_2p5()
                    .pr_1()
                    .text_xs()
                    .line_height(rems(1.25)),
            )
            .child(glyph)
            .child(
                html::inline()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(day.label.clone()),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(format!(" · {words}")),
                    )
                    .when_some(day.note, |parent, note| {
                        parent.child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child(format!(". {note}")),
                        )
                    }),
            )
            .child(
                html::button()
                    .look(close_button_look())
                    .aria_label("Close the details of this day")
                    .on_click(move |_| on_clear.call(()))
                    .child(XIcon::new().look(Look::new().size_3p5())),
            )
    }
}

struct UptimeBar {
    key: Key,
    service: &'static str,
    days: Vec<UptimeDay>,
    selected_index: Option<usize>,
    on_selected_index_change: EventHandler<Option<usize>>,
    guide_index: Option<usize>,
}

component!(UptimeBar);

impl UptimeBar {
    #[track_caller]
    pub fn new(days: Vec<UptimeDay>) -> Self {
        Self {
            key: Key::here(),
            service: "",
            days,
            selected_index: None,
            on_selected_index_change: Callback::new(|_| {}),
            guide_index: None,
        }
    }

    pub fn service(mut self, service: &'static str) -> Self {
        self.service = service;
        self
    }

    pub fn selected_index(mut self, selected_index: usize) -> Self {
        self.selected_index = Some(selected_index);
        self
    }

    pub fn on_selected_index_change(
        mut self,
        on_selected_index_change: impl Fn(Option<usize>) + 'static,
    ) -> Self {
        self.on_selected_index_change = Callback::new(on_selected_index_change);
        self
    }

    pub fn guide_index(mut self, guide_index: usize) -> Self {
        self.guide_index = Some(guide_index);
        self
    }
}

impl RenderOnce for UptimeBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            service,
            days,
            selected_index,
            on_selected_index_change,
            guide_index,
            ..
        } = self;

        let plot_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let plot = use_signal(window, cx, || None::<FocusHandle>);
        let wanted_count = fitting_day_count_of(plot_width.width());
        let shown_count = wanted_count.min(days.len());
        let hidden_count = days.len() - shown_count;
        let shown = &days[hidden_count..];
        let last_index = shown_count.saturating_sub(1);
        let select_shown = use_callback(window, cx, {
            let hidden_count = hidden_count.clone();
            let on_selected_index_change = on_selected_index_change.clone();
            move |index: usize| {
                on_selected_index_change.call(Some(index + hidden_count));
            }
        });
        let shown_guide = shown_index_of(guide_index, hidden_count);
        let reading = use_reading(
            window,
            cx,
            shown_count,
            last_index,
            shown_guide,
            Some(select_shown),
        );
        let shown_index = reading.shown_index();
        let shown_day = shown.get(shown_index);
        let selected_shown_index = shown_index_of(selected_index, hidden_count);
        let selected_day = selected_index.and_then(|index| days.get(index));
        let kept = use_hook(window, cx, || CopyValue::new(None::<UptimeDay>));
        if let Some(day) = selected_day {
            kept.set(Some(day.clone()));
        }
        let kept_day = kept.cloned();
        let is_open = selected_day.is_some();
        let is_readout_shown = reading.is_active() && shown_day.is_some();
        let shown_state = shown_day.map_or(UptimeState::NoData, |day| day.state);
        let shown_glyph = glyph_of(shown_state, Look::new().size_3p5().flex_shrink_0());
        let shown_label = shown_day.map(|day| day.label.clone());
        let shown_words = words_of(shown_day);
        let spoken = spoken_of(shown_day, reading.is_reading_by_keys(), selected_day);
        let safe_count = shown_count.max(1);
        let selected_ratio = column_center_of(selected_shown_index.unwrap_or(0), safe_count);
        let selected_percent = (selected_ratio * 100.0) as f32;
        let ratio = column_center_of(shown_index, safe_count);
        let uptime_text = uptime_text_of(shown);
        let summary = summary_of(service, shown);
        let is_active = reading.is_active();
        let marks: Vec<Look> = shown
            .iter()
            .enumerate()
            .map(|(index, day)| {
                let is_lifted = is_active && index == shown_index;
                day_mark_looks_of(day, is_lifted)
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
        let own_plot_looks = cn([plot_surface_look(), plot_looks()]);
        let press_key = {
            let on_selected_index_change = on_selected_index_change.clone();
            let reading = reading.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                reading.press_key(event);
                if is_escape {
                    on_selected_index_change.call(None);
                }
            }
        };
        let close_details = {
            let plot = plot.clone();
            move |()| {
                on_selected_index_change.call(None);
                let element = plot.peek().clone();
                let Some(element) = element else {
                    return;
                };
                spawn(async move {
                    control::focus(&element);
                });
            }
        };
        div()
            .look(Look::new().relative().flex().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_0p5()
                            .pb_1p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(service),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{uptime_text} · {shown_count} days")),
                    ),
            )
            .child(
                html::tag()
                    .look(own_plot_looks)
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label(
                        format!(
                            "{summary} Use the arrow keys to read each day, Enter to keep its details open."
                        ),
                    )
                    .on_mounted({
                        let reading = reading.clone();
                        move |event| {
                            plot.set(Some(event.clone()));
                            reading.mount(event);
                        }
                    })
                    .on_pointer_move({
                        let reading = reading.clone();
                        move |event| reading.point_at(event)
                    })
                    .on_pointer_down({
                        let reading = reading.clone();
                        move |event| reading.point_at(event)
                    })
                    .on_pointer_leave({
                        let reading = reading.clone();
                        move |event| reading.leave(event)
                    })
                    .on_focus({
                        let reading = reading.clone();
                        move |_| reading.focus()
                    })
                    .on_blur({
                        let reading = reading.clone();
                        move |_| reading.blur()
                    })
                    .on_key_down(press_key)
                    .on_click({
                        let reading = reading.clone();
                        move |event| reading.click(event)
                    })
                    .children(
                        marks
                            .into_iter()
                            .enumerate()
                            .map(|(index, looks)| {
                                div().id(index).look(looks).data("aria-hidden", true)
                            }),
                    )
                    .when(
                        selected_shown_index.is_some(),
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            cn([
                                                selected_mark_look(),
                                                Look::new().using(move |look, vars| {
                                                    look.translate_x(vars.cqw(selected_percent))
                                                }),
                                            ]),
                                        )
                                        .data("aria-hidden", true)
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().foreground)
                                                        .absolute()
                                                        .top_0p5()
                                                        .size_1()
                                                        .translate_x(relative(-0.5))
                                                        .rounded_full(),
                                                ),
                                        ),
                                )
                        },
                    )
                    .child(
                        Readout::new()
                            .ratio(ratio)
                            .top(0.0)
                            .is_visible(is_readout_shown)
                            .is_gliding(reading.is_gliding())
                            .has_crosshair(false)
                            .child(
                                ReadoutTitle::new()
                                    .when_some(shown_label, |parent, label| parent.child(label)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(shown_glyph)
                                    .when_some(shown_words, |parent, words| parent.child(words)),
                            ),
                    )
                    .child(plot_width.measured.probe()),
            )
            .child(
                Fold::new()
                    .open(is_open)
                    .when_some(
                        kept_day,
                        |parent, day| {
                            parent.child(DayDetail::new(day).on_clear(close_details))
                        },
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(
                DataTable::new(columns, rows).caption(format!("{service}, day by day")),
            )
    }
}

#[derive(Clone)]
struct Incident {
    day: usize,
    state: UptimeState,
    minutes: u32,
    note: &'static str,
}

#[derive(Clone)]
struct Service {
    id: &'static str,
    name: &'static str,
    measured_from: usize,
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

struct StateLegend {
    key: Key,
}

component!(StateLegend);

impl StateLegend {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for StateLegend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items: Vec<(&str, Look)> = STATES
            .iter()
            .map(|state| {
                let word = word_of(*state);
                let looks = cn([Look::new().size_2().rounded(px(2.0)), fill_of(*state)]);
                (word, looks)
            })
            .collect();
        div()
            .look(Look::new().flex().flex_wrap().gap_x_4().gap_y_1())
            .role(Role::List)
            .aria_label("What the colours mean")
            .children(items.into_iter().map(|(word, looks)| {
                div()
                    .id(word.to_string())
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(div().look(looks).data("aria-hidden", true))
                    .child(word.to_string())
            }))
    }
}

pub struct Chart09 {
    key: Key,
}

component!(Chart09);
ndekoui_gpui::default_new!(Chart09);

#[allow(dead_code)]
impl Chart09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let guide = use_signal(window, cx, || None::<Guide>);
        let selection = use_signal(window, cx, HashMap::<&'static str, usize>::new);
        let select = {
            let selection = selection.clone();
            move |service_id: &'static str, index: Option<usize>| {
                let mut current = selection.write();
                select_in(&mut current, service_id, index);
            }
        };
        let set_guide = {
            let guide = guide.clone();
            move |next: Guide| guide.set(Some(next))
        };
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
        steps.push(AutoplayStep::new(900.0, {
            let select = select.clone();
            move || {
                select("api", Some(API_INCIDENT));
            }
        }));
        steps.extend(walk_steps(&to_webhooks_outage, set_guide, second_walk));
        steps.push(AutoplayStep::new(900.0, {
            let select = select.clone();
            move || {
                select("webhooks", Some(WEBHOOKS_OUTAGE));
            }
        }));
        steps.push(AutoplayStep::new(2400.0, {
            let guide = guide.clone();
            move || guide.set(None)
        }));
        steps.push(AutoplayStep::new(800.0, hold));
        let options = AutoplayOptions::new().loop_after(1600.0).on_reset({
            let guide = guide.clone();
            let selection = selection.clone();
            move || {
                guide.set(None);
                selection.set(HashMap::new());
            }
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let shown_guide = while_demonstrating(demo.is_autoplaying(), guide());
        let labels = use_hook(window, cx, || day_labels_of("2026-03-01", DAY_TOTAL, 1));
        let current = selection();
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(25.5))
                    .w_full()
                    .max_w(rems(34.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                ChartCard::new()
                    .look(Look::new().w_full())
                    .title("Uptime")
                    .note("Illustrative")
                    .summary("Three services, one bar per day: up, degraded, down or no data.")
                    .child(div().look(Look::new().flex().flex_col().gap_4()).children(
                        SERVICES.into_iter().map(|service| {
                            UptimeBar::new(days_of(&service, &labels))
                                .key(service.id)
                                .service(service.name)
                                .when_some(
                                    current.get(service.id).copied(),
                                    |parent, selected_index| parent.selected_index(selected_index),
                                )
                                .on_selected_index_change({
                                    let select = select.clone();
                                    let service = service.clone();
                                    move |index| select(service.id, index)
                                })
                                .when_some(
                                    guide_index_of(shown_guide, service.id),
                                    |parent, guide_index| parent.guide_index(guide_index),
                                )
                        }),
                    ))
                    .child(StateLegend::new()),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
