use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::calendar_time::{Moment, is_today, weekday_month_day};
use super::event_list_row::EventListRow;
use super::types::CalendarEvent;
use super::utils::{agenda_events_for_day, default_start_of, event_count_label_of};

struct EmptyDay {
    key: Key,
    day: Moment,
    on_event_create: Option<EventHandler<Moment>>,
}

component!(EmptyDay);

impl EmptyDay {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            day: 0,
            on_event_create: None,
        }
    }

    pub fn day(mut self, day: Moment) -> Self {
        self.day = day;
        self
    }

    pub fn on_event_create(mut self, on_event_create: impl Fn(Moment) + 'static) -> Self {
        self.on_event_create = Some(Callback::new(on_event_create));
        self
    }
}

impl RenderOnce for EmptyDay {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            day,
            on_event_create,
            ..
        } = self;

        let can_create = on_event_create.is_some();
        let create_event = move |_: ClickEvent| {
            let start = default_start_of(day);
            if let Some(on_event_create) = on_event_create.clone() {
                on_event_create.call(start);
            }
        };
        div()
            .look(
                Look::new()
                    .hairline_border()
                    .border_color(theme().border)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .border_dashed()
                    .px_3()
                    .py_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0)),
                    )
                    .child("No events on this day"),
            )
            .when(can_create, |parent| {
                parent.child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(create_event)
                        .child(PlusIcon::new())
                        .child("New event"),
                )
            })
    }
}

fn row_of(
    event: CalendarEvent,
    day: Moment,
    on_event_select: EventHandler<CalendarEvent>,
) -> AnyElement {
    let picked = event.clone();
    let key = event.id.clone();
    div()
        .id(key)
        .child(
            EventListRow::new(event)
                .day(day)
                .on_click(move |_| on_event_select.call(picked.clone())),
        )
        .into_any_element()
}

pub struct DayEventsPanel {
    key: Key,
    day: Moment,
    events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: Option<EventHandler<Moment>>,
    look: Look,
}

component!(DayEventsPanel);

#[allow(dead_code)]
impl DayEventsPanel {
    #[track_caller]
    pub fn new(events: Vec<CalendarEvent>) -> Self {
        Self {
            key: Key::here(),
            day: 0,
            events,
            on_event_select: Callback::new(|_| {}),
            on_event_create: None,
            look: Look::new(),
        }
    }

    pub fn day(mut self, day: Moment) -> Self {
        self.day = day;
        self
    }

    pub fn on_event_select(mut self, on_event_select: impl Fn(CalendarEvent) + 'static) -> Self {
        self.on_event_select = Callback::new(on_event_select);
        self
    }

    pub fn on_event_create(mut self, on_event_create: impl Fn(Moment) + 'static) -> Self {
        self.on_event_create = Some(Callback::new(on_event_create));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for DayEventsPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            day,
            events,
            on_event_select,
            on_event_create,
            look,
            ..
        } = self;

        let day_events = agenda_events_for_day(&events, day);
        let has_events = !day_events.is_empty();
        let day_label = weekday_month_day(day);
        let is_today_day = is_today(day);
        let count_label = event_count_label_of(day_events.len());
        let looks = cn([Look::new().flex().min_w_0().flex_col().gap_2(), look]);
        div()
            .look(looks)
            .role(Role::Region)
            .aria_label(day_label.clone())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .px_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .items_baseline()
                                    .gap_2()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(div().look(Look::new().truncate()).child(day_label))
                            .when(is_today_day, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().primary_ink)
                                                .flex_shrink_0()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child("Today"),
                                )
                            }),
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
                            .child(count_label),
                    ),
            )
            .child(
                AnimatedSize::new()
                    .when(has_events, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().flex_col())
                                .role(Role::List)
                                .children(
                                    day_events
                                        .into_iter()
                                        .map(|event| row_of(event, day, on_event_select.clone())),
                                ),
                        )
                    })
                    .when(!has_events, |parent| {
                        parent.child(EmptyDay::new().day(day).when_some(
                            on_event_create,
                            |parent, on_event_create| {
                                parent.on_event_create(move |event| on_event_create.call(event))
                            },
                        ))
                    }),
            )
    }
}
