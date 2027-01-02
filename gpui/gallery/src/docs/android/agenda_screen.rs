use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::chip::Chip;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

#[derive(PartialEq, Clone)]
struct AgendaEvent {
    start: &'static str,
    duration: &'static str,
    title: &'static str,
    place: &'static str,
    is_now: bool,
}

struct Day {
    id: &'static str,
    letter: &'static str,
    date: u32,
    name: &'static str,
    events: &'static [AgendaEvent],
}

const MONDAY: &[AgendaEvent] = &[AgendaEvent {
    start: "10:00",
    duration: "1 h",
    title: "Week planning",
    place: "Room 2",
    is_now: false,
}];

const WEDNESDAY: &[AgendaEvent] = &[
    AgendaEvent {
        start: "10:00",
        duration: "30 min",
        title: "Hiring sync",
        place: "Video call",
        is_now: false,
    },
    AgendaEvent {
        start: "14:00",
        duration: "1 h 30",
        title: "Roadmap planning",
        place: "Room 4",
        is_now: false,
    },
];

const THURSDAY: &[AgendaEvent] = &[
    AgendaEvent {
        start: "9:30",
        duration: "15 min",
        title: "Standup",
        place: "Video call",
        is_now: true,
    },
    AgendaEvent {
        start: "11:00",
        duration: "1 h",
        title: "Design review",
        place: "Room 2",
        is_now: false,
    },
    AgendaEvent {
        start: "13:00",
        duration: "1 h",
        title: "Lunch with Ines Laurent",
        place: "Ground floor café",
        is_now: false,
    },
    AgendaEvent {
        start: "15:30",
        duration: "1 h",
        title: "Sprint review",
        place: "Room 4",
        is_now: false,
    },
];

const FRIDAY: &[AgendaEvent] = &[
    AgendaEvent {
        start: "9:30",
        duration: "15 min",
        title: "Standup",
        place: "Video call",
        is_now: false,
    },
    AgendaEvent {
        start: "16:00",
        duration: "1 h",
        title: "Team retro",
        place: "Room 2",
        is_now: false,
    },
];

const DAYS: [Day; 7] = [
    Day {
        id: "mon",
        letter: "M",
        date: 2,
        name: "Monday",
        events: MONDAY,
    },
    Day {
        id: "tue",
        letter: "T",
        date: 3,
        name: "Tuesday",
        events: &[],
    },
    Day {
        id: "wed",
        letter: "W",
        date: 4,
        name: "Wednesday",
        events: WEDNESDAY,
    },
    Day {
        id: "thu",
        letter: "T",
        date: 5,
        name: "Thursday",
        events: THURSDAY,
    },
    Day {
        id: "fri",
        letter: "F",
        date: 6,
        name: "Friday",
        events: FRIDAY,
    },
    Day {
        id: "sat",
        letter: "S",
        date: 7,
        name: "Saturday",
        events: &[],
    },
    Day {
        id: "sun",
        letter: "S",
        date: 8,
        name: "Sunday",
        events: &[],
    },
];

const TODAY: usize = 3;

fn index_of_day(id: &str) -> Option<usize> {
    DAYS.iter().position(|day| day.id == id)
}

fn count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 event".to_string();
    }
    format!("{count} events")
}

fn heading_of(day: &Day) -> String {
    let name = day.name;
    let date = day.date;
    format!("{name} {date}")
}

struct EventRow {
    key: Key,
    event: &'static AgendaEvent,
}

component!(EventRow);

impl EventRow {
    #[track_caller]
    pub fn new(event: &'static AgendaEvent) -> Self {
        Self {
            key: Key::here(),
            event,
        }
    }
}

impl RenderOnce for EventRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { event, .. } = self;

        let duration = event.duration;
        let place = event.place;

        div()
            .look(Look::new().flex().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_9()
                            .flex_shrink_0()
                            .pt_2p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(event.start),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .gap_0p5()
                            .rounded(theme().radius_xl)
                            .px_3()
                            .py_2p5(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(event.title),
                            )
                            .when(event.is_now, |parent| {
                                parent.child(Chip::new().child("Now"))
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("{duration} · {place}")),
                    ),
            )
    }
}

struct NothingPlanned {
    key: Key,
}

component!(NothingPlanned);

impl NothingPlanned {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NothingPlanned {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .py_10()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Nothing planned"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Pick another day to see its events"),
            )
    }
}

pub struct AgendaScreen {
    key: Key,
}

component!(AgendaScreen);
ndekoui_gpui::default_new!(AgendaScreen);

#[allow(dead_code)]
impl AgendaScreen {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgendaScreen {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let day_index = use_signal(window, cx, || TODAY);
        let day = &DAYS[day_index()];
        let pressed = vec![day.id.to_string()];
        let events = day.events;
        let count_label = count_label_of(events.len());
        let has_events = !events.is_empty();
        let select_day = move |values: Vec<String>| {
            let next = values.first().and_then(|id| index_of_day(id));
            let Some(next) = next else {
                return;
            };
            day_index.set(next);
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .gap_4()
                    .px_4()
                    .pt_3()
                    .pb_4(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("November 2026"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Agenda"),
                    ),
            )
            .child(
                ToggleGroup::new()
                    .look(Look::new().w_full().justify_between())
                    .travel(true)
                    .aria_label("Day")
                    .value(pressed)
                    .on_value_change(select_day)
                    .indicator_look(Look::new().bg(theme().primary))
                    .children(DAYS.iter().map(|option| {
                        ToggleGroupItem::new()
                            .key(option.id)
                            .look(
                                Look::new()
                                    .h_12()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_0p5()
                                    .rounded_full()
                                    .px_0()
                                    .when_data("pressed", |look| {
                                        look.text_color(theme().primary_foreground)
                                    }),
                            )
                            .value(option.id)
                            .aria_label(heading_of(option))
                            .child(
                                div()
                                    .look(
                                        Look::new().text_size(px(11.0)).line_height(relative(1.0)),
                                    )
                                    .child(option.letter),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().text_sm().line_height(relative(1.0)).tabular(),
                                    )
                                    .child(option.date.to_string()),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(heading_of(day)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(count_label),
                    ),
            )
            .map(|parent| {
                if has_events {
                    return parent.child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .role(Role::List)
                            .children(
                                events
                                    .iter()
                                    .map(|event| EventRow::new(event).key(event.title)),
                            ),
                    );
                }
                parent.child(NothingPlanned::new())
            })
    }
}
