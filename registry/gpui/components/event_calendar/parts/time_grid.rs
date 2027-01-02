use gpui::{ClickEvent, FocusHandle, Role};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::page::{PixelsVector2D, ScrollBehavior};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use super::calendar_time::{HOUR_MS, Moment, at_time, day_of, hour_label, hours_of, start_of_day};
use super::constants::{END_HOUR, SCROLL_TO_HOUR, START_HOUR, WEEK_CELLS_HEIGHT};
use super::draggable_event::DraggableEvent;
use super::droppable_cell::DroppableCell;
use super::event_item::event_click;
use super::types::{CalendarEvent, CalendarView};
use super::utils::PositionedEvent;

fn scroller_look() -> Look {
    Look::new()
        .using(|look, vars| look.max_h(vars.length("calendar-scroll-height")))
        .min_h_0()
        .flex_1()
        .overflow_scroll()
        .rounded_b(theme().radius_xl)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn hour_row_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .relative()
        .using(|look, vars| look.h(vars.px("week-cells-height")))
        .last(|look| look.border_b_0())
}

fn quarter_slot_look() -> Look {
    Look::new()
        .absolute()
        .using(|look, vars| look.h(vars.px("week-cells-height") * 0.25).w_full())
        .cursor_pointer()
        .unless_data("dragging", |look| {
            look.hover(|look| look.bg(theme().foreground.opacity(0.03)))
        })
}

const HOUR_LABEL_ROOM_PX: f64 = 16.0;

const QUARTERS: [i64; 4] = [0, 1, 2, 3];

const MINUTES_PER_QUARTER: i64 = 15;

fn scroll_start_px() -> f64 {
    let hour_top = (SCROLL_TO_HOUR - START_HOUR) as f64 * WEEK_CELLS_HEIGHT;
    hour_top - HOUR_LABEL_ROOM_PX
}

pub fn hours_of_day(day: Moment) -> Vec<Moment> {
    let day_start = start_of_day(day);
    (START_HOUR..END_HOUR)
        .map(|hour| day_start + hour * HOUR_MS)
        .collect()
}

pub struct TimeGridScroller {
    key: Key,
    label: String,
    children: Vec<AnyElement>,
}

component!(TimeGridScroller);
ndekoui_gpui::default_new!(TimeGridScroller);

#[allow(dead_code)]
impl TimeGridScroller {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl ParentElement for TimeGridScroller {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TimeGridScroller {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, children, ..
        } = self;

        let open_on_morning = move |mounted: FocusHandle| {
            let offsets = PixelsVector2D::new(0.0, scroll_start_px());
            let _ = page::scroll_node(&mounted, offsets, ScrollBehavior::Instant);
        };
        html::tag()
            .look(scroller_look())
            .role(Role::Region)
            .aria_label(label)
            .tabindex(0)
            .on_mounted(open_on_morning)
            .children(children)
    }
}

pub fn hour_labels(hours: &[Moment]) -> Roots {
    Roots::new().children(hours.iter().copied().enumerate().map(|(index, hour)| {
        div()
            .id(hour.to_string())
            .look(hour_row_look())
            .when(index > 0, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().card)
                                .text_color(theme().muted_foreground)
                                .absolute()
                                .top_neg_3()
                                .left_0()
                                .flex()
                                .h_6()
                                .w_full()
                                .items_center()
                                .justify_end()
                                .pr_2()
                                .text_size(px(10.0))
                                .tabular()
                                .at_container(px(768.0), |look| {
                                    look.text_xs().line_height(rems(1.0))
                                }),
                        )
                        .child(hour_label(hour)),
                )
            })
    }))
}

pub fn current_time_line(position: f64) -> AnyElement {
    let style = Look::new().top(relative(position as f32 / 100.0));
    div()
        .look(cn([
            Look::new()
                .pointer_events_none()
                .absolute()
                .left_0()
                .right_0()
                .z(20),
            style,
        ]))
        .data("aria-hidden", true)
        .child(
            div()
                .look(Look::new().relative().flex().items_center())
                .child(
                    div().look(
                        Look::new()
                            .bg(theme().primary)
                            .absolute()
                            .left_neg_1()
                            .size_2()
                            .rounded_full(),
                    ),
                )
                .child(div().look(Look::new().bg(theme().primary).h_0p5().w_full())),
        )
        .into_any_element()
}

fn positioned_style_of(positioned: &PositionedEvent) -> Look {
    let left = positioned.left * 100.0;
    let width = positioned.width * 100.0;
    Look::new()
        .top(px(positioned.top as f32))
        .h(px(positioned.height as f32))
        .left(relative(left as f32 / 100.0))
        .w(relative(width as f32 / 100.0))
        .z(positioned.z_index as i32)
}

fn positioned_event(
    positioned: PositionedEvent,
    view: CalendarView,
    on_event_select: EventHandler<CalendarEvent>,
) -> AnyElement {
    let style = positioned_style_of(&positioned);
    let on_click = event_click(on_event_select, positioned.event.clone());
    let key = positioned.event.id.clone();
    html::tag()
        .key(key)
        .look(cn([Look::new().absolute().z(10).px_0p5(), style]))
        .on_click(move |_: ClickEvent| stop_propagation())
        .child(
            div().look(Look::new().size_full()).child(
                DraggableEvent::new(positioned.event, view)
                    .on_click(move |event| on_click.call(event))
                    .show_time(true)
                    .height(positioned.height),
            ),
        )
        .into_any_element()
}

pub fn positioned_events(
    positioned_events: Vec<PositionedEvent>,
    view: CalendarView,
    on_event_select: EventHandler<CalendarEvent>,
) -> Roots {
    Roots::new().children(
        positioned_events
            .into_iter()
            .map(|positioned| positioned_event(positioned, view, on_event_select.clone())),
    )
}

fn quarter_style_of(quarter: i64) -> Look {
    Look::new()
        .using(move |look, vars| look.top(vars.px("week-cells-height") * 0.25 * quarter as f32))
}

fn quarter_slot(
    day: Moment,
    hour_value: i64,
    quarter: i64,
    on_event_create: EventHandler<Moment>,
) -> AnyElement {
    let minute = quarter * MINUTES_PER_QUARTER;
    let create_event_at = move |()| {
        let start_time = at_time(day_of(day), hour_value, minute);
        on_event_create.call(start_time);
    };
    DroppableCell::new()
        .key(quarter.to_string())
        .look(cn([quarter_slot_look(), quarter_style_of(quarter)]))
        .on_click(create_event_at)
        .into_any_element()
}

pub fn quarter_slots(
    day: Moment,
    hours: &[Moment],
    on_event_create: EventHandler<Moment>,
) -> Roots {
    Roots::new().children(hours.iter().copied().map(|hour| {
        div().id(hour.to_string()).look(hour_row_look()).children(
            QUARTERS
                .into_iter()
                .map(|quarter| quarter_slot(day, hours_of(hour), quarter, on_event_create.clone())),
        )
    }))
}
