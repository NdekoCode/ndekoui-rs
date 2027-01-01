use gpui::{ClickEvent, KeyDownEvent, Length};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::Button;

use super::agenda_view::AgendaView;
use super::calendar_dnd_context::CalendarDndProvider;
use super::calendar_header::CalendarHeader;
use super::calendar_time::{Moment, now};
use super::constants::{
    EVENT_COLORS, EVENT_GAP, EVENT_HEIGHT, SCROLL_AREA_HEIGHT, WEEK_CELLS_HEIGHT, all_views,
};
use super::day_events_panel::DayEventsPanel;
use super::day_view::DayView;
use super::event_dialog::EventDialog;
use super::month_view::MonthView;
use super::navigation::{period_key_of, shift_date};
use super::types::{CalendarEvent, CalendarView, EventColorOption};
use super::use_event_editor::{EventEditor, use_event_editor};
use super::use_event_list::EventList;
use super::utils::default_start_of;
use super::view_switcher::ViewSwitcher;
use super::week_view::WeekView;
use super::year_view::YearView;

fn root_look() -> Look {
    Look::new()
        .container()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .flex_col()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn fill_height_look() -> Look {
    Look::new().h_full().min_h_0()
}

fn fill_frame_look() -> Look {
    Look::new().flex().min_h_0().flex_1().flex_col()
}

fn fade_frame_look() -> Look {
    Look::new().flex().flex_col()
}

fn new_event_look() -> Look {
    Look::new().below_container(px(448.0), |look| look.w_8().px_0())
}

fn faded_style_look() -> Look {
    Look::new().opacity(0.35)
}

fn recovering_style_look() -> Look {
    Look::new()
        .opacity(1.0)
        .transition(Moves::OPACITY, 160, Curve::Bezier(0.23, 1.0, 0.32, 1.0))
}

const TODAY_SHORTCUT: &str = "t";

#[derive(Clone, Copy, PartialEq)]
enum FadeStep {
    Rest,
    Faded,
    Recovering,
}

fn fade_style_of(step: FadeStep) -> Option<Look> {
    match step {
        FadeStep::Rest => None,
        FadeStep::Faded => Some(faded_style_look()),
        FadeStep::Recovering => Some(recovering_style_look()),
    }
}

fn shortcut_view_of(key: &str) -> Option<CalendarView> {
    match key {
        "d" => Some(CalendarView::Day),
        "w" => Some(CalendarView::Week),
        "m" => Some(CalendarView::Month),
        "y" => Some(CalendarView::Year),
        "a" => Some(CalendarView::Agenda),
        _ => None,
    }
}

fn has_modifier_key(key_event: &KeyDownEvent) -> bool {
    let pressed = key_event.keystroke.modifiers;
    let modifiers = [pressed.platform, pressed.control, pressed.alt];
    modifiers.contains(&true)
}

fn first_view_of(initial_view: CalendarView, views: &[CalendarView]) -> CalendarView {
    if views.contains(&initial_view) {
        return initial_view;
    }
    views.first().copied().unwrap_or(initial_view)
}

fn root_look_of(fill_height: bool) -> Look {
    if fill_height {
        return cn([root_look(), fill_height_look()]);
    }
    root_look()
}

fn scroll_height_of(fill_height: bool) -> Length {
    if fill_height {
        return Length::Auto;
    }
    SCROLL_AREA_HEIGHT.into()
}

fn root_style_of(fill_height: bool) -> Look {
    let scroll_height = scroll_height_of(fill_height);
    Look::new()
        .var("event-height", px(EVENT_HEIGHT as f32))
        .var("event-gap", px(EVENT_GAP as f32))
        .var("week-cells-height", px(WEEK_CELLS_HEIGHT as f32))
        .var("calendar-scroll-height", scroll_height)
}

fn direction_towards(target: Moment, from: Moment) -> i64 {
    let difference = target - from;
    difference.signum()
}

struct ViewFade {
    key: Key,
    change_key: String,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ViewFade);

impl ViewFade {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            change_key: String::new(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn change_key(mut self, change_key: impl Into<String>) -> Self {
        self.change_key = change_key.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for ViewFade {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ViewFade {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            change_key,
            look,
            children,
            ..
        } = self;

        let step = use_signal(window, cx, || FadeStep::Rest);
        let previous_key = use_signal(window, cx, || change_key.clone());
        use_reactive_effect(window, cx, (change_key.clone(),), {
            let step = step.clone();
            move |(key,)| {
                if *previous_key.peek() == key {
                    return;
                }
                previous_key.set(key);
                step.set(FadeStep::Faded);
                spawn({
                    let step = step.clone();
                    async move {
                        let mut frames = Frames::start();
                        frames.next().await;
                        frames.next().await;
                        step.set(FadeStep::Recovering);
                    }
                });
            }
        });
        div()
            .look(cn([look, fade_style_of(step()).unwrap_or_default()]))
            .children(children)
    }
}

struct ViewFrame {
    key: Key,
    fill_height: bool,
    change_key: String,
    children: Vec<AnyElement>,
}

component!(ViewFrame);

impl ViewFrame {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            fill_height: false,
            change_key: String::new(),
            children: Vec::new(),
        }
    }

    pub fn fill_height(mut self, fill_height: bool) -> Self {
        self.fill_height = fill_height;
        self
    }

    pub fn change_key(mut self, change_key: impl Into<String>) -> Self {
        self.change_key = change_key.into();
        self
    }
}

impl ParentElement for ViewFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ViewFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            fill_height,
            change_key,
            children,
            ..
        } = self;

        if fill_height {
            return ViewFade::new()
                .look(fill_frame_look())
                .change_key(change_key)
                .children(children)
                .into_any_element();
        }
        AnimatedSize::new()
            .look(Look::new().m_0().rounded_b(theme().radius_xl))
            .content_look(Look::new().p_0())
            .child(
                ViewFade::new()
                    .look(fade_frame_look())
                    .change_key(change_key)
                    .children(children),
            )
            .into_any_element()
    }
}

fn year_pane(
    current_date: Moment,
    events: Vec<CalendarEvent>,
    can_open_day: bool,
    on_day_select: EventHandler<Moment>,
    on_month_select: Option<EventHandler<Moment>>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
) -> AnyElement {
    if can_open_day {
        return div()
            .look(
                Look::new()
                    .hairline_t()
                    .border_color(theme().border)
                    .flex()
                    .min_h_0()
                    .flex_1()
                    .flex_col(),
            )
            .child(
                YearView::new(events)
                    .current_date(current_date)
                    .on_day_select(move |event| on_day_select.call(event))
                    .when_some(on_month_select, |parent, on_month_select| {
                        parent.on_month_select(move |event| on_month_select.call(event))
                    }),
            )
            .into_any_element();
    }
    div()
        .look(
            Look::new()
                .hairline_t()
                .border_color(theme().border)
                .flex()
                .min_h_0()
                .flex_1()
                .flex_col()
                .at_container(px(896.0), |look| {
                    look.grid()
                        .grid_columns(&[Track::Fr(1.0), Track::Rem(18.0)])
                }),
        )
        .child(
            YearView::new(events.clone())
                .current_date(current_date)
                .on_day_select(move |event| on_day_select.call(event))
                .when_some(on_month_select, |parent, on_month_select| {
                    parent.on_month_select(move |event| on_month_select.call(event))
                })
                .selected_day(current_date),
        )
        .child(
            DayEventsPanel::new(events)
                .look(
                    Look::new()
                        .hairline_t()
                        .border_color(theme().border)
                        .px_2()
                        .py_4()
                        .at_container(px(896.0), |look| look.hairline_l().border_t_0().py_5()),
                )
                .day(current_date)
                .on_event_select(move |event| on_event_select.call(event))
                .on_event_create(move |event| on_event_create.call(event)),
        )
        .into_any_element()
}

fn today_direction_of(today: Moment, current_date: Moment, is_same_period: bool) -> i64 {
    if is_same_period {
        return 0;
    }
    direction_towards(today, current_date)
}

fn anchor_day_of(today: Moment, current_date: Moment, is_today_in_view: bool) -> Moment {
    if is_today_in_view {
        return today;
    }
    current_date
}

fn is_same_period_of(first: Moment, second: Moment, view: CalendarView) -> bool {
    let first_key = period_key_of(first, view);
    let second_key = period_key_of(second, view);
    first_key == second_key
}

fn change_key_of(date: Moment, view: CalendarView) -> String {
    let period_key = period_key_of(date, view);
    format!("{}-{period_key}", view.name())
}

struct NewEventButton {
    key: Key,
    look: Look,
    on_click: EventHandler<ClickEvent>,
}

component!(NewEventButton);

impl NewEventButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            on_click: Callback::new(|_| {}),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_click = Callback::new(on_click);
        self
    }
}

impl RenderOnce for NewEventButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, on_click, .. } = self;

        let looks = cn([new_event_look(), look]);
        Button::new()
            .look(looks)
            .on_click(move |event| on_click.call(event))
            .child(PlusIcon::new())
            .child(
                div()
                    .look(Look::new().sr_only().at_container(px(448.0), |look| {
                        look.relative()
                            .w_auto()
                            .h_auto()
                            .overflow_visible()
                            .visible()
                    }))
                    .child("New event"),
            )
    }
}

#[derive(Clone)]
struct ViewContext {
    current_date: Moment,
    can_open_day: bool,
    fill_height: bool,
    open_day: Option<EventHandler<Moment>>,
    open_month: Option<EventHandler<Moment>>,
    select_day: EventHandler<Moment>,
    on_event_select: EventHandler<CalendarEvent>,
    on_event_create: EventHandler<Moment>,
}

fn view_of(
    calendar_view: CalendarView,
    events: Vec<CalendarEvent>,
    context: ViewContext,
) -> AnyElement {
    let ViewContext {
        current_date,
        can_open_day,
        fill_height,
        open_day,
        open_month,
        select_day,
        on_event_select,
        on_event_create,
    } = context;
    match calendar_view {
        CalendarView::Month => MonthView::new(events)
            .current_date(current_date)
            .on_event_select(move |event| on_event_select.call(event))
            .on_event_create(move |event| on_event_create.call(event))
            .when_some(open_day, |parent, on_day_select| {
                parent.on_day_select(move |event| on_day_select.call(event))
            })
            .fill_height(fill_height)
            .into_any_element(),
        CalendarView::Week => WeekView::new(events)
            .current_date(current_date)
            .on_event_select(move |event| on_event_select.call(event))
            .on_event_create(move |event| on_event_create.call(event))
            .when_some(open_day, |parent, on_day_select| {
                parent.on_day_select(move |event| on_day_select.call(event))
            })
            .into_any_element(),
        CalendarView::Day => DayView::new(events)
            .current_date(current_date)
            .on_event_select(move |event| on_event_select.call(event))
            .on_event_create(move |event| on_event_create.call(event))
            .into_any_element(),
        CalendarView::Year => year_pane(
            current_date,
            events,
            can_open_day,
            select_day,
            open_month,
            on_event_select,
            on_event_create,
        ),
        CalendarView::Agenda => AgendaView::new(events)
            .current_date(current_date)
            .on_event_select(move |event| on_event_select.call(event))
            .into_any_element(),
    }
}

pub struct EventCalendar {
    key: Key,
    list: EventList,
    views: Vec<CalendarView>,
    date: Option<Moment>,
    on_date_change: Option<EventHandler<Moment>>,
    fill_height: bool,
    editor: Option<EventEditor>,
    color_options: &'static [EventColorOption],
    color_legend: &'static str,
    header_start: Option<AnyElement>,
    new_event_look: Look,
}

component!(EventCalendar);

#[allow(dead_code)]
impl EventCalendar {
    #[track_caller]
    pub fn new(list: EventList) -> Self {
        Self {
            key: Key::here(),
            list,
            views: all_views(),
            date: None,
            on_date_change: None,
            fill_height: false,
            editor: None,
            color_options: EVENT_COLORS,
            color_legend: "Colour",
            header_start: None,
            new_event_look: Look::new(),
        }
    }

    pub fn views(mut self, views: Vec<CalendarView>) -> Self {
        self.views = views;
        self
    }

    pub fn date(mut self, date: Moment) -> Self {
        self.date = Some(date);
        self
    }

    pub fn on_date_change(mut self, on_date_change: impl Fn(Moment) + 'static) -> Self {
        self.on_date_change = Some(Callback::new(on_date_change));
        self
    }

    pub fn fill_height(mut self, fill_height: bool) -> Self {
        self.fill_height = fill_height;
        self
    }

    pub fn editor(mut self, editor: EventEditor) -> Self {
        self.editor = Some(editor);
        self
    }

    pub fn color_options(mut self, color_options: &'static [EventColorOption]) -> Self {
        self.color_options = color_options;
        self
    }

    pub fn color_legend(mut self, color_legend: &'static str) -> Self {
        self.color_legend = color_legend;
        self
    }

    pub fn header_start(mut self, header_start: impl IntoElement) -> Self {
        self.header_start = Some(header_start.into_any_element());
        self
    }

    pub fn new_event_look(mut self, new_event_look: Look) -> Self {
        self.new_event_look = new_event_look;
        self
    }
}

impl RenderOnce for EventCalendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            list,
            views,
            date,
            on_date_change,
            fill_height,
            editor,
            color_options,
            color_legend,
            header_start,
            new_event_look: own_new_event_look,
            ..
        } = self;

        let own_editor = use_event_editor(window, cx, list.clone());
        let active_editor = editor.unwrap_or(own_editor);
        let own_date = use_signal(window, cx, now);
        let calendar_view = use_signal(window, cx, || first_view_of(CalendarView::Month, &views));
        let direction = use_signal(window, cx, || 0_i64);
        let can_open_day = views.contains(&CalendarView::Day);
        let can_open_month = views.contains(&CalendarView::Month);
        let has_switcher = views.len() > 1;
        let change_date = {
            let direction = direction.clone();
            let own_date = own_date.clone();
            move |next_date: Moment, next_direction: i64| {
                own_date.set(next_date);
                direction.set(next_direction);
                if let Some(on_date_change) = on_date_change.clone() {
                    on_date_change.call(next_date);
                }
            }
        };
        let change_view = {
            let calendar_view = calendar_view.clone();
            let direction = direction.clone();
            move |next_view: CalendarView| {
                calendar_view.set(next_view);
                direction.set(0);
            }
        };
        let navigate = {
            let calendar_view = calendar_view.clone();
            let change_date = change_date.clone();
            let date = date.clone();
            let own_date = own_date.clone();
            move |step: i64| {
                let own_shown_date = *own_date.peek();
                let shown_date = date.unwrap_or(own_shown_date);
                let shown_view = *calendar_view.peek();
                let next_date = shift_date(shown_date, shown_view, step);
                change_date(next_date, step);
            }
        };
        let go_to_today = {
            let calendar_view = calendar_view.clone();
            let change_date = change_date.clone();
            let date = date.clone();
            let own_date = own_date.clone();
            move || {
                let today = now();
                let own_shown_date = *own_date.peek();
                let shown_date = date.unwrap_or(own_shown_date);
                let shown_view = *calendar_view.peek();
                let is_same_period = is_same_period_of(today, shown_date, shown_view);
                let next_direction = today_direction_of(today, shown_date, is_same_period);
                change_date(today, next_direction);
            }
        };
        let select_day = EventHandler::new({
            let calendar_view = calendar_view.clone();
            let can_open_day = can_open_day.clone();
            let change_date = change_date.clone();
            move |day: Moment| {
                if can_open_day {
                    calendar_view.set(CalendarView::Day);
                }
                change_date(day, 0);
            }
        });
        let select_month = EventHandler::new({
            let calendar_view = calendar_view.clone();
            move |month: Moment| {
                calendar_view.set(CalendarView::Month);
                change_date(month, 0);
            }
        });
        let create_from_header = {
            let active_editor = active_editor.clone();
            let calendar_view = calendar_view.clone();
            let date = date.clone();
            let own_date = own_date.clone();
            move |_: ClickEvent| {
                let today = now();
                let own_shown_date = *own_date.peek();
                let shown_date = date.unwrap_or(own_shown_date);
                let shown_view = *calendar_view.peek();
                let is_today_in_view = is_same_period_of(today, shown_date, shown_view);
                let anchor_day = anchor_day_of(today, shown_date, is_today_in_view);
                active_editor.open_new_event(default_start_of(anchor_day));
            }
        };
        let shortcut_views = views.clone();
        let handle_shortcut = {
            let active_editor = active_editor.clone();
            let calendar_view = calendar_view.clone();
            let direction = direction.clone();
            let go_to_today = go_to_today.clone();
            move |key_event: KeyDownEvent| {
                if has_modifier_key(&key_event) {
                    return;
                }
                let is_dialog_open = active_editor.is_open;
                if *is_dialog_open.peek() {
                    return;
                }
                let key = html::key_of(&key_event).to_string().to_lowercase();
                if key == TODAY_SHORTCUT {
                    prevent_default();
                    go_to_today();
                    return;
                }
                let Some(next_view) = shortcut_view_of(&key) else {
                    return;
                };
                if !shortcut_views.contains(&next_view) {
                    return;
                }
                prevent_default();
                calendar_view.set(next_view);
                direction.set(0);
            }
        };
        let own_shown_date = own_date();
        let shown_date = date.unwrap_or(own_shown_date);
        let shown_view = calendar_view();
        let context = ViewContext {
            current_date: shown_date,
            can_open_day,
            fill_height,
            open_day: can_open_day.then_some(select_day.clone()),
            open_month: can_open_month.then_some(select_month),
            select_day,
            on_event_select: EventHandler::new({
                let active_editor = active_editor.clone();
                move |event: CalendarEvent| active_editor.open_event(event)
            }),
            on_event_create: EventHandler::new({
                let active_editor = active_editor.clone();
                move |start: Moment| active_editor.open_new_event(start)
            }),
        };
        let change_key = change_key_of(shown_date, shown_view);
        let events = list.events;
        html::tag()
            .look(cn([root_look_of(fill_height), root_style_of(fill_height)]))
            .data("slot=event-calendar", true)
            .on_key_down(handle_shortcut)
            .child(
                CalendarDndProvider::new()
                    .child(
                        CalendarHeader::new(shown_view)
                            .date(shown_date)
                            .direction(direction())
                            .when_some(header_start, |parent, start| parent.start(start))
                            .on_previous({
                                let navigate = navigate.clone();
                                move |_| navigate(-1)
                            })
                            .on_next(move |_| navigate(1))
                            .on_today(move |_| go_to_today())
                            .when(has_switcher, |parent| {
                                parent.child(
                                    ViewSwitcher::new(views.clone(), shown_view)
                                        .on_value_change(change_view),
                                )
                            })
                            .child(
                                NewEventButton::new()
                                    .look(own_new_event_look)
                                    .on_click(create_from_header),
                            ),
                    )
                    .child(
                        ViewFrame::new()
                            .fill_height(fill_height)
                            .change_key(change_key)
                            .child(view_of(shown_view, events(), context)),
                    )
                    .child(
                        EventDialog::new(active_editor)
                            .color_options(color_options)
                            .color_legend(color_legend),
                    ),
            )
    }
}
