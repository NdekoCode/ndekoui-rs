use gpui::ClickEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::html::ResizeEvent;
use ndekoui_gpui::prelude::*;

use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};

use super::calendar_time::{
    Moment, add_days, at_time, day_number, day_of, is_same_day, is_today, now, short_weekday_name,
    start_of, weekday_month_day,
};
use super::constants::{DEFAULT_START_HOUR, EVENT_GAP, EVENT_HEIGHT, WEEK_STARTS_ON};
use super::draggable_event::DraggableEvent;
use super::droppable_cell::DroppableCell;
use super::event_item::{EventItem, MonthContent, event_click};
use super::navigation::{day_key_of, week_days_of};
use super::types::{CalendarEvent, CalendarView};
use super::use_event_visibility::visible_count_of;
use super::use_roving_day::{RovingDay, use_roving_day};
use super::utils::{
    all_events_for_day, aria_current_date_of, event_count_label_of, events_for_day, flag_of,
    sort_events, spanning_events_for_day,
};

fn day_number_look() -> Look {
    Look::new()
        .mt_1()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .self_start()
        .rounded_full()
        .text_size(px(13.0))
        .tabular()
        .when_data("today", |look| {
            look.bg(theme().primary)
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme().primary_foreground)
        })
}

fn day_number_button_look() -> Look {
    Look::new()
        .mt_1()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .self_start()
        .rounded_full()
        .text_size(px(13.0))
        .tabular()
        .cursor_pointer()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .unless_data("today", |look| {
            look.hover(|look| look.bg(theme().foreground.opacity(0.07)))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.9))
        .when_data("today", |look| {
            look.bg(theme().primary)
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme().primary_foreground)
        })
}

fn cell_content_look() -> Look {
    Look::new()
        .flex_1()
        .using(|look, vars| look.min_h(vars.px("event-height") * 2.0 + vars.px("event-gap") * 2.0))
        .at_container(px(672.0), |look| {
            look.using(|look, vars| {
                look.min_h(vars.px("event-height") * 3.0 + vars.px("event-gap") * 3.0)
            })
        })
        .at_container(px(896.0), |look| {
            look.using(|look, vars| {
                look.min_h(vars.px("event-height") * 4.0 + vars.px("event-gap") * 4.0)
            })
        })
}

fn grid_look() -> Look {
    Look::new().grid().min_h_0().flex_1().even_rows()
}

fn grid_fill_look() -> Look {
    Look::new()
        .grid()
        .min_h_0()
        .flex_1()
        .overflow_y_scroll()
        .even_rows()
}

fn more_trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .using(|look, vars| look.mt(vars.px("event-gap")))
        .flex()
        .using(|look, vars| look.h(vars.px("event-height")).w_full())
        .cursor_pointer()
        .items_center()
        .overflow_hidden()
        .rounded(theme().radius_sm)
        .px_1()
        .text_left()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .select_none()
        .hover(|look| {
            look.text_color(theme().foreground)
                .bg(theme().foreground.opacity(0.05))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .at_container(px(768.0), |look| {
            look.px_1p5().text_xs().line_height(rems(1.0))
        })
}

const DAYS_PER_WEEK: usize = 7;

fn day_label_of(day: Moment, event_count: usize) -> String {
    let date = weekday_month_day(day);
    if event_count == 0 {
        return date;
    }
    let count_label = event_count_label_of(event_count);
    format!("{date}, {count_label}")
}

fn month_days_of(current_date: Moment) -> Vec<Moment> {
    let first_day = day_of(current_date).start_of_month();
    let last_day = first_day.end_of_month();
    let calendar_start = first_day.start_of_week(WEEK_STARTS_ON);
    let calendar_end = last_day.end_of_week(WEEK_STARTS_ON);
    let day_total = calendar_end.days_since(calendar_start) + 1;
    let start = start_of(calendar_start);
    (0..day_total).map(|index| add_days(start, index)).collect()
}

struct MoreEvents {
    key: Key,
    day: Moment,
    events: Vec<CalendarEvent>,
    remaining_count: usize,
    on_event_select: EventHandler<CalendarEvent>,
}

component!(MoreEvents);

impl MoreEvents {
    #[track_caller]
    pub fn new(events: Vec<CalendarEvent>) -> Self {
        Self {
            key: Key::here(),
            day: 0,
            events,
            remaining_count: 0,
            on_event_select: Callback::new(|_| {}),
        }
    }

    pub fn day(mut self, day: Moment) -> Self {
        self.day = day;
        self
    }

    pub fn remaining_count(mut self, remaining_count: usize) -> Self {
        self.remaining_count = remaining_count;
        self
    }

    pub fn on_event_select(mut self, on_event_select: impl Fn(CalendarEvent) + 'static) -> Self {
        self.on_event_select = Callback::new(on_event_select);
        self
    }
}

impl RenderOnce for MoreEvents {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            day,
            events,
            remaining_count,
            on_event_select,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let day_label = weekday_month_day(day);
        let trigger_label = format!("{remaining_count} more on {day_label}");
        let sorted_events = sort_events(&events);
        let content_style = Look::new()
            .var("event-height", px(EVENT_HEIGHT as f32))
            .var("event-gap", px(EVENT_GAP as f32));
        html::tag()
            .look(Look::new())
            .on_click(move |_: ClickEvent| stop_propagation())
            .child(
                Popover::new()
                    .open(is_open())
                    .on_open_change({
                        let is_open = is_open.clone();
                        move |(open, _reason): (bool, OpenChangeReason)| is_open.set(open)
                    })
                    .child(
                        PopoverTrigger::new()
                            .look(more_trigger_look())
                            .aria_label(trigger_label)
                            .child(format!("+{remaining_count} more")),
                    )
                    .child(
                        PopoverContent::new()
                            .look(Look::new().w(rems(15.0)).p_2())
                            .child(
                                div()
                                    .look(cn([Look::new(), content_style]))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .px_1p5()
                                                    .pt_1()
                                                    .pb_0p5()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(day_label),
                                    )
                                    .child(div().look(Look::new().flex().flex_col()).children(
                                        sorted_events.into_iter().map(|event| {
                                            more_event(event, day, is_open, on_event_select.clone())
                                        }),
                                    )),
                            ),
                    ),
            )
    }
}

fn more_event(
    event: CalendarEvent,
    day: Moment,
    is_open: Signal<bool>,
    on_event_select: EventHandler<CalendarEvent>,
) -> AnyElement {
    let is_open = is_open;
    let is_first_day = is_same_day(day, event.start);
    let is_last_day = is_same_day(day, event.end);
    let picked = event.clone();
    let key = event.id.clone();
    let select_event = move |_: ClickEvent| {
        stop_propagation();
        is_open.set(false);
        on_event_select.call(picked.clone());
    };
    EventItem::new(event, CalendarView::Month)
        .key(key)
        .on_click(select_event)
        .show_time(true)
        .is_first_day(is_first_day)
        .is_last_day(is_last_day)
        .into_any_element()
}

fn day_event(
    event: CalendarEvent,
    day: Moment,
    is_hidden: bool,
    on_event_select: EventHandler<CalendarEvent>,
) -> AnyElement {
    let is_first_day = is_same_day(day, event.start);
    let is_last_day = is_same_day(day, event.end);
    let hidden = flag_of(is_hidden);
    let key = format!("{}-{}", event.id, day_key_of(day));
    let open_event = event_click(on_event_select, event.clone());
    if !is_first_day {
        return div()
            .id(key)
            .look(Look::new().when_data("aria-hidden", |look| look.hidden()))
            .data("aria-hidden", hidden.is_some())
            .child(
                EventItem::new(event.clone(), CalendarView::Month)
                    .on_click(move |event| open_event.call(event))
                    .tab_index(-1)
                    .is_first_day(is_first_day)
                    .is_last_day(is_last_day)
                    .content(MonthContent::Blank),
            )
            .into_any_element();
    }
    div()
        .id(key)
        .look(Look::new().when_data("aria-hidden", |look| look.hidden()))
        .data("aria-hidden", hidden.is_some())
        .child(
            DraggableEvent::new(event.clone(), CalendarView::Month)
                .on_click(move |event| open_event.call(event))
                .is_first_day(is_first_day)
                .is_last_day(is_last_day),
        )
        .into_any_element()
}

fn day_number_of(
    day: Moment,
    event_count: usize,
    roving: RovingDay,
    on_day_select: Option<EventHandler<Moment>>,
) -> AnyElement {
    let is_today_cell = is_today(day);
    let today = flag_of(is_today_cell);
    let number = day_number(day);
    let Some(on_day_select) = on_day_select else {
        return div()
            .look(day_number_look())
            .data("today", today.is_some())
            .child(number)
            .into_any_element();
    };
    let open_day = {
        let day = day.clone();
        move |_: ClickEvent| {
            stop_propagation();
            on_day_select.call(day);
        }
    };
    let key = day_key_of(day);
    let label = day_label_of(day, event_count);
    html::button()
        .look(day_number_button_look())
        .data("today", today.is_some())
        .data("day", true)
        .data(format!("day={key}"), true)
        .tabindex(roving.tab_index_of(day))
        .aria_label(label)
        .when_some(aria_current_date_of(is_today_cell), |parent, text| {
            parent.aria_current(text)
        })
        .on_click(open_day)
        .on_focus({
            let roving = roving.clone();
            move |_| roving.remember_day(day)
        })
        .on_key_down(move |key_event| roving.handle_key_down(key_event))
        .child(number)
        .into_any_element()
}

fn cell_content_fill_look() -> Look {
    Look::new()
        .flex_1()
        .using(|look, vars| look.min_h(vars.px("event-height") + vars.px("event-gap")))
}

fn cell_content_look_of(fill_height: bool) -> fn() -> Look {
    if fill_height {
        return cell_content_fill_look;
    }
    cell_content_look
}

fn grid_look_of(fill_height: bool) -> Look {
    if fill_height {
        return grid_fill_look();
    }
    grid_look()
}

#[derive(Clone)]
struct CellContext {
    current_date: Moment,
    roving: RovingDay,
    content_height: Option<f64>,
    cell_content_look: fn() -> Look,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
    on_day_select: Option<EventHandler<Moment>>,
}

struct MonthCell {
    key: Key,
    day: Moment,
    is_reference_cell: bool,
    events: Vec<CalendarEvent>,
    context: CellContext,
    on_measure: EventHandler<ResizeEvent>,
}

component!(MonthCell);

impl MonthCell {
    #[track_caller]
    pub fn new(events: Vec<CalendarEvent>, context: CellContext) -> Self {
        Self {
            key: Key::here(),
            day: 0,
            is_reference_cell: false,
            events,
            context,
            on_measure: Callback::new(|_| {}),
        }
    }

    pub fn day(mut self, day: Moment) -> Self {
        self.day = day;
        self
    }

    pub fn is_reference_cell(mut self, is_reference_cell: bool) -> Self {
        self.is_reference_cell = is_reference_cell;
        self
    }

    pub fn on_measure(mut self, on_measure: impl Fn(ResizeEvent) + 'static) -> Self {
        self.on_measure = Callback::new(on_measure);
        self
    }
}

impl RenderOnce for MonthCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            day,
            is_reference_cell,
            events,
            context,
            on_measure,
            ..
        } = self;

        let day_events = events_for_day(&events, day);
        let spanning_events = spanning_events_for_day(&events, day);
        let cell_events = sort_events(&[spanning_events, day_events].concat());
        let is_current_month = day_of(day).is_same_month(day_of(context.current_date));
        let visible_count = visible_count_of(context.content_height, cell_events.len());
        let remaining_count = cell_events.len() - visible_count;
        let is_measured = context.content_height.is_some();
        let has_more = is_measured && remaining_count > 0;
        let has_shown_events = visible_count > 0;
        let more_events = all_events_for_day(&events, day);
        let on_event_create = context.on_event_create.clone();
        let on_event_select = context.on_event_select.clone();
        let create_event_on = {
            let day = day.clone();
            move |()| {
                let start_time = at_time(day_of(day), DEFAULT_START_HOUR, 0);
                on_event_create.call(start_time);
            }
        };
        let measure = move |resize: ResizeEvent| {
            if is_reference_cell {
                on_measure.call(resize);
            }
        };
        let event_count = cell_events.len();
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .hairline_r()
                    .border_color(theme().border)
                    .last(|look| look.border_r_0())
                    .when_data("outside-cell", |look| {
                        look.bg(theme().foreground.opacity(0.025))
                            .text_color(theme().muted_foreground)
                    }),
            )
            .data("outside-cell", flag_of(!is_current_month).is_some())
            .child(
                DroppableCell::new()
                    .look(
                        Look::new()
                            .cursor_pointer()
                            .unless_data("dragging", |look| {
                                look.hover(|look| look.bg(theme().foreground.opacity(0.02)))
                            }),
                    )
                    .on_click(create_event_on)
                    .child(day_number_of(
                        day,
                        event_count,
                        context.roving,
                        context.on_day_select.clone(),
                    ))
                    .child(
                        html::tag()
                            .look((context.cell_content_look)())
                            .on_resize(measure)
                            .when(has_shown_events, |parent| {
                                parent.children(cell_events.into_iter().enumerate().map(
                                    |(index, event)| {
                                        day_event(
                                            event,
                                            day,
                                            index >= visible_count,
                                            on_event_select.clone(),
                                        )
                                    },
                                ))
                            })
                            .when(has_more, |parent| {
                                parent.child(
                                    MoreEvents::new(more_events)
                                        .day(day)
                                        .remaining_count(remaining_count)
                                        .on_event_select(move |event| on_event_select.call(event)),
                                )
                            }),
                    ),
            )
    }
}

fn month_week(
    week_index: usize,
    week: Vec<Moment>,
    events: &[CalendarEvent],
    context: CellContext,
    on_measure: EventHandler<ResizeEvent>,
) -> AnyElement {
    let key = day_key_of(week[0]);
    let is_first_week = week_index == 0;
    div()
        .id(key)
        .look(
            Look::new()
                .grid()
                .grid_cols(7)
                .last(|look| look.children_look(|look| look.border_b_0())),
        )
        .children(week.into_iter().enumerate().map(|(day_index, day)| {
            MonthCell::new(events.to_vec(), context.clone())
                .key(day.to_string())
                .day(day)
                .is_reference_cell(is_first_week && day_index == 0)
                .on_measure({
                    let on_measure = on_measure.clone();
                    move |event| on_measure.call(event)
                })
        }))
        .into_any_element()
}

pub struct MonthView {
    key: Key,
    current_date: Moment,
    events: Vec<CalendarEvent>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
    on_day_select: Option<EventHandler<Moment>>,
    fill_height: bool,
}

component!(MonthView);

#[allow(dead_code)]
impl MonthView {
    #[track_caller]
    pub fn new(events: Vec<CalendarEvent>) -> Self {
        Self {
            key: Key::here(),
            current_date: 0,
            events,
            on_event_select: Callback::new(|_| {}),
            on_event_create: Callback::new(|_| {}),
            on_day_select: None,
            fill_height: false,
        }
    }

    pub fn current_date(mut self, current_date: Moment) -> Self {
        self.current_date = current_date;
        self
    }

    pub fn on_event_select(mut self, on_event_select: impl Fn(CalendarEvent) + 'static) -> Self {
        self.on_event_select = Callback::new(on_event_select);
        self
    }

    pub fn on_event_create(mut self, on_event_create: impl Fn(Moment) + 'static) -> Self {
        self.on_event_create = Callback::new(on_event_create);
        self
    }

    pub fn on_day_select(mut self, on_day_select: impl Fn(Moment) + 'static) -> Self {
        self.on_day_select = Some(Callback::new(on_day_select));
        self
    }

    pub fn fill_height(mut self, fill_height: bool) -> Self {
        self.fill_height = fill_height;
        self
    }
}

impl RenderOnce for MonthView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            current_date,
            events,
            on_event_select,
            on_event_create,
            on_day_select,
            fill_height,
            ..
        } = self;

        let month_start = start_of(day_of(current_date).start_of_month());
        let month_end = start_of(day_of(current_date).end_of_month());
        let content_height = use_signal(window, cx, || None::<f64>);
        let roving = use_roving_day(window, cx, current_date, month_start, month_end);
        let context = CellContext {
            current_date,
            roving,
            content_height: content_height(),
            cell_content_look: cell_content_look_of(fill_height),
            on_event_select,
            on_event_create,
            on_day_select,
        };
        let days = month_days_of(current_date);
        let weeks = days
            .chunks(DAYS_PER_WEEK)
            .map(<[Moment]>::to_vec)
            .collect::<Vec<Vec<Moment>>>();
        let weekdays = week_days_of(now());
        let on_measure = EventHandler::new(move |resize: ResizeEvent| {
            let Ok(size) = resize.get_content_box_size();
            content_height.set(Some(size.height));
        });
        html::tag()
            .look(Look::new().flex().min_h_0().flex_1().flex_col())
            .data("slot=month-view", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .grid()
                            .grid_cols(7),
                    )
                    .children(weekdays.into_iter().map(|weekday| {
                        div()
                            .id(weekday.to_string())
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .py_2()
                                    .text_center()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .at_container(px(768.0), |look| look.text_size(px(13.0))),
                            )
                            .child(short_weekday_name(weekday).to_string())
                    })),
            )
            .child(div().look(grid_look_of(fill_height)).children(
                weeks.into_iter().enumerate().map(|(week_index, week)| {
                    month_week(
                        week_index,
                        week,
                        &events,
                        context.clone(),
                        on_measure.clone(),
                    )
                }),
            ))
    }
}
