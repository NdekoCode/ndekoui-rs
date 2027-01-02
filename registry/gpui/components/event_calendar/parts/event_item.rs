use gpui::ClickEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::calendar_time::{MINUTE_MS, compact_clock_label, is_past};
use super::types::{CalendarEvent, CalendarView};
use super::utils::{
    border_radius_looks, event_chip_style, flag_of, is_multi_day_event, time_range_label_of,
};

const SHORT_EVENT_MINUTES: i64 = 45;

fn event_shared_look() -> Look {
    Look::new()
        .flex()
        .size_full()
        .min_w_0()
        .cursor_pointer()
        .select_none()
        .overflow_hidden()
        .text_left()
        .transition(Moves::OPACITY | Moves::COLORS, 150, Curve::OutStrong)
        .focus_visible(|look| look.outline(px(2.0), theme().ring).outline_offset(px(2.0)))
        .when_data("dragging", |look| look.cursor_grabbing())
        .when_data("past-event", |look| look.opacity(0.6))
}

fn event_block_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .px_1p5()
        .font_weight(FontWeight::MEDIUM)
        .at_container(px(768.0), |look| look.px_2())
}

fn event_dot_row_look() -> Look {
    Look::new()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_sm)
        .px_1()
        .text_color(theme().foreground)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .when_data("dragging", |look| look.surface_raised())
        .at_container(px(768.0), |look| look.px_1p5())
}

fn month_event_look() -> Look {
    Look::new()
        .using(|look, vars| look.mt(vars.px("event-gap")).h(vars.px("event-height")))
        .items_center()
        .text_size(px(11.0))
        .at_container(px(768.0), |look| look.text_xs().line_height(rems(1.0)))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MonthContent {
    #[default]
    Label,
    Blank,
    Title,
    HiddenTitle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EventShape {
    Block,
    Dot,
}

fn shape_look_of(shape: EventShape, is_first_day: bool, is_last_day: bool) -> Look {
    if shape == EventShape::Dot {
        return event_dot_row_look();
    }
    let radius = border_radius_looks(is_first_day, is_last_day);
    cn([event_block_look(), radius])
}

fn accessible_label_of(event: &CalendarEvent) -> String {
    if event.all_day {
        return format!("{}, all day", event.title);
    }
    let range = time_range_label_of(event.start, event.end);
    format!("{}, {range}", event.title)
}

fn month_time_look_of(show_time: bool) -> Look {
    if show_time {
        return Look::new();
    }
    Look::new()
        .hidden()
        .at_container(px(768.0), |look| look.block())
}

fn event_time_label_of(event: &CalendarEvent) -> String {
    if event.all_day {
        return "All day".to_string();
    }
    time_range_label_of(event.start, event.end)
}

fn shape_of(event: &CalendarEvent) -> EventShape {
    if is_multi_day_event(event) {
        return EventShape::Block;
    }
    EventShape::Dot
}

fn is_short(event: &CalendarEvent) -> bool {
    let minutes = (event.end - event.start) / MINUTE_MS;
    minutes < SHORT_EVENT_MINUTES
}

fn layout_look_of(is_short_event: bool) -> Look {
    if is_short_event {
        return Look::new().items_center();
    }
    Look::new().flex_col()
}

#[allow(clippy::too_many_arguments)]
fn event_button(
    event: &CalendarEvent,
    shape: EventShape,
    is_first_day: bool,
    is_last_day: bool,
    tab_index: Option<i32>,
    on_click: EventHandler<ClickEvent>,
    look: Look,
    content: Roots,
) -> AnyElement {
    let shape_look = shape_look_of(shape, is_first_day, is_last_day);
    let looks = cn([event_shared_look(), shape_look, look]);
    let style = event_chip_style(event.color);
    let past = flag_of(is_past(event.end));
    let label = accessible_label_of(event);
    html::button()
        .look(cn([looks, style]))
        .data("past-event", past.is_some())
        .on_click(move |click| on_click.call(click))
        .aria_label(label)
        .when_some(tab_index, |button, tab_index| button.tabindex(tab_index))
        .children(content)
        .into_any_element()
}

fn month_dot_label(event: &CalendarEvent, show_time: bool) -> Roots {
    let time_look = cn([
        Look::new()
            .text_color(theme().muted_foreground)
            .flex_shrink_0()
            .tabular(),
        month_time_look_of(show_time),
    ]);
    let clock = compact_clock_label(event.start);
    Roots::new()
        .child(
            div()
                .look(
                    Look::new()
                        .size_1p5()
                        .flex_shrink_0()
                        .rounded_full()
                        .using(|look, vars| look.bg(vars.color("chip"))),
                )
                .data("aria-hidden", true),
        )
        .child(div().look(time_look).child(clock))
        .child(
            div()
                .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                .child(event.title.clone()),
        )
}

fn month_bar_label(event: &CalendarEvent, show_time: bool) -> AnyElement {
    let is_timed = !event.all_day;
    let time_look = cn([
        Look::new()
            .font_weight(FontWeight::NORMAL)
            .tabular()
            .opacity(0.75),
        month_time_look_of(show_time),
    ]);
    let clock = compact_clock_label(event.start);
    html::inline()
        .look(Look::new().truncate())
        .when(is_timed, |parent| {
            parent.child(div().look(time_look).child(format!("{clock} ")))
        })
        .child(event.title.clone())
        .into_any_element()
}

fn title_look_of(content: MonthContent) -> Look {
    if content == MonthContent::HiddenTitle {
        return Look::new().truncate().invisible();
    }
    Look::new().truncate()
}

fn month_content_of(event: &CalendarEvent, content: MonthContent, show_time: bool) -> Roots {
    if content == MonthContent::Blank {
        return Roots::new().child(div().look(Look::new()).data("aria-hidden", true));
    }
    if content == MonthContent::Label {
        return match shape_of(event) {
            EventShape::Block => Roots::new().child(month_bar_label(event, show_time)),
            EventShape::Dot => month_dot_label(event, show_time),
        };
    }
    let title_look = title_look_of(content);
    Roots::new().child(
        div()
            .look(title_look)
            .data("aria-hidden", true)
            .child(event.title.clone()),
    )
}

fn grid_block_content(event: &CalendarEvent, show_time: bool) -> Roots {
    let clock = compact_clock_label(event.start);
    if is_short(event) {
        return Roots::new().child(
            html::inline()
                .look(Look::new().truncate())
                .child(format!("{} ", event.title))
                .when(show_time, |parent| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .font_weight(FontWeight::NORMAL)
                                    .tabular()
                                    .opacity(0.75),
                            )
                            .child(clock),
                    )
                }),
        );
    }
    let time_label = event_time_label_of(event);
    Roots::new()
        .child(
            div()
                .look(Look::new().truncate())
                .child(event.title.clone()),
        )
        .when(show_time, |parent| {
            parent.child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .font_weight(FontWeight::NORMAL)
                            .tabular()
                            .opacity(0.75),
                    )
                    .child(time_label),
            )
        })
}

pub struct EventItem {
    key: Key,
    event: CalendarEvent,
    view: CalendarView,
    on_click: EventHandler<ClickEvent>,
    show_time: bool,
    is_first_day: bool,
    is_last_day: bool,
    tab_index: Option<i32>,
    look: Look,
    content: MonthContent,
}

component!(EventItem);

#[allow(dead_code)]
impl EventItem {
    #[track_caller]
    pub fn new(event: CalendarEvent, view: CalendarView) -> Self {
        Self {
            key: Key::here(),
            event,
            view,
            on_click: Callback::new(|_| {}),
            show_time: false,
            is_first_day: true,
            is_last_day: true,
            tab_index: None,
            look: Look::new(),
            content: Default::default(),
        }
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_click = Callback::new(on_click);
        self
    }

    pub fn show_time(mut self, show_time: bool) -> Self {
        self.show_time = show_time;
        self
    }

    pub fn is_first_day(mut self, is_first_day: bool) -> Self {
        self.is_first_day = is_first_day;
        self
    }

    pub fn is_last_day(mut self, is_last_day: bool) -> Self {
        self.is_last_day = is_last_day;
        self
    }

    pub fn tab_index(mut self, tab_index: i32) -> Self {
        self.tab_index = Some(tab_index);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn content(mut self, content: MonthContent) -> Self {
        self.content = content;
        self
    }
}

impl RenderOnce for EventItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            event,
            view,
            on_click,
            show_time,
            is_first_day,
            is_last_day,
            tab_index,
            look,
            content,
            ..
        } = self;

        if view == CalendarView::Month {
            let shape = shape_of(&event);
            let month_look = cn([month_event_look(), look]);
            let drawn = month_content_of(&event, content, show_time);
            return event_button(
                &event,
                shape,
                is_first_day,
                is_last_day,
                tab_index,
                on_click,
                month_look,
                drawn,
            );
        }
        let layout_look = layout_look_of(is_short(&event));
        let grid_look = cn([
            Look::new()
                .py_1()
                .text_size(px(11.0))
                .at_container(px(768.0), |look| look.text_xs().line_height(rems(1.0))),
            layout_look,
            look,
        ]);
        let drawn = grid_block_content(&event, show_time);
        event_button(
            &event,
            EventShape::Block,
            is_first_day,
            is_last_day,
            tab_index,
            on_click,
            grid_look,
            drawn,
        )
    }
}

pub fn event_click(
    on_event_select: EventHandler<CalendarEvent>,
    event: CalendarEvent,
) -> EventHandler<ClickEvent> {
    EventHandler::new(move |_: ClickEvent| {
        stop_propagation();
        on_event_select.call(event.clone());
    })
}
