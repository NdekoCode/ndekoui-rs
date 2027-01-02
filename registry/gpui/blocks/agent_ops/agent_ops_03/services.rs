use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::{html, page};

use crate::components::core::word_roll::WordRoll;

use super::data::{
    DAY_COUNT, DayEvent, DayStatus, FAULT_MINUTES, Reading, SERVICES, Service, ServiceId, TODAY,
    date_label_of, day_event_of, uptime_of,
};

const PHONE_DAYS: usize = 45;

const FIRST_PHONE_DAY: usize = DAY_COUNT - PHONE_DAYS;

const STATE_WORDS: [&str; 2] = ["Operational", "Degraded"];

const UPTIME_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

/// The widest bar that shows the days of a phone only.
const PHONE_BAR_PX: f64 = 432.0;

/// Half of a bubble and a little air: it never leaves the bar.
const BUBBLE_MARGIN_PX: f64 = 76.0;

fn cell_look() -> Look {
    Look::new().min_w_0().flex_1().rounded(px(2.0)).transition(
        Moves::MOVE | Moves::OPACITY | Moves::COLORS,
        100,
        Curve::Default,
    )
}

fn bubble_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .w(rems(9.0))
        .translate_x(relative(-0.5))
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn bubble_motion_look() -> Look {
    Look::new()
        .origin(0.5, 1.0)
        .transition(Moves::OPACITY | Moves::MOVE, 125, Curve::OutStrong)
}

fn bar_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .items_stretch()
        .gap_px()
        .rounded(theme().radius_sm)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2()
        .pt_1()
        .pb_2p5()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn row_button_look() -> Look {
    Look::new()
        .mx_neg_1()
        .flex()
        .min_h_11()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_1()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn list_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .container()
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

const FAULT_TODAY: DayEvent = DayEvent {
    status: DayStatus::Degraded,
    minutes: FAULT_MINUTES,
};

const fn day_word_of(status: DayStatus) -> &'static str {
    match status {
        DayStatus::Ok => "No incident",
        DayStatus::Degraded => "Slower than usual",
        DayStatus::Outage => "Down",
    }
}

fn day_tone_of(status: DayStatus) -> Look {
    match status {
        DayStatus::Ok => Look::new().bg(theme().success.opacity(0.5)),
        DayStatus::Degraded => Look::new().bg(theme().warning),
        DayStatus::Outage => Look::new().bg(theme().destructive),
    }
}

fn state_words() -> Vec<String> {
    let words = STATE_WORDS.map(String::from);
    Vec::from(words)
}

fn uptime_text_of(uptime: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &UPTIME_FORMAT);
    let Ok(format) = format else {
        return uptime.to_string();
    };
    format.format(uptime)
}

fn minutes_of(event: DayEvent) -> String {
    if event.status == DayStatus::Ok {
        return "Every request answered in time".to_string();
    }
    if event.minutes == 1 {
        return "1 minute affected".to_string();
    }
    format!("{} minutes affected", event.minutes)
}

fn state_word_of(is_degraded: bool) -> &'static str {
    if is_degraded {
        return "Degraded";
    }
    "Operational"
}

fn state_tone_of(is_degraded: bool) -> Look {
    if is_degraded {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn dot_tone_of(is_degraded: bool) -> Look {
    if is_degraded {
        return Look::new().bg(theme().warning);
    }
    Look::new().bg(theme().success)
}

fn row_tone_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new();
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn selected_tint_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().bg(theme().foreground.opacity(0.03));
    }
    Look::new()
}

fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new()
            .scale(0.985)
            .bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

fn cell_lift_of(is_read: bool) -> Look {
    if is_read {
        return Look::new().translate_y(rems(-0.125)).opacity(1.0);
    }
    Look::new().opacity(0.75)
}

fn phone_look_of(day: usize) -> Look {
    let is_phone_day = day >= FIRST_PHONE_DAY;
    if is_phone_day {
        return Look::new();
    }
    Look::new()
        .hidden()
        .at_container(px(448.0), |look| look.block())
}

fn bubble_hidden_of(is_reading: bool) -> Look {
    if is_reading {
        return Look::new();
    }
    Look::new().scale(0.97).opacity(0.0)
}

fn event_of(service_id: ServiceId, today_event: Option<DayEvent>, day: usize) -> DayEvent {
    let is_today = day == TODAY;
    let held = today_event.filter(|_| is_today);
    if let Some(event) = held {
        return event;
    }
    day_event_of(service_id, day)
}

fn bubble_left_of(day: usize, bar_width: f64) -> Pixels {
    let is_phone = bar_width < PHONE_BAR_PX;
    let (first_day, day_count) = if is_phone {
        (FIRST_PHONE_DAY, PHONE_DAYS)
    } else {
        (0, DAY_COUNT)
    };
    let place = day.saturating_sub(first_day) as f64 + 0.5;
    let middle = place / day_count as f64 * bar_width;
    let largest = bar_width - BUBBLE_MARGIN_PX;
    let left = middle.min(largest).max(BUBBLE_MARGIN_PX);
    px(left as f32)
}

fn cells_of(
    service_id: ServiceId,
    today_event: Option<DayEvent>,
    active_day: Option<usize>,
) -> Vec<(usize, Look)> {
    let mut cells = Vec::new();
    for day in 0..DAY_COUNT {
        let event = event_of(service_id, today_event, day);
        let is_read = active_day == Some(day);
        let tone = day_tone_of(event.status);
        let lift = cell_lift_of(is_read);
        let phone = phone_look_of(day);
        let look = cn([cell_look(), tone, lift, phone]);
        cells.push((day, look));
    }
    cells
}

async fn is_keyboard_focus() -> bool {
    page::is_focus_visible()
}

async fn first_day_for(key: &str) -> usize {
    let is_left = key == "ArrowLeft";
    let is_home = key == "Home";
    let needs_first_day = is_left || is_home;
    if !needs_first_day {
        return 0;
    }
    let answer = first_day_script().join::<f64>().await;
    let value = answer.unwrap_or(0.0);
    value as usize
}

fn is_step_key(key: &str) -> bool {
    matches!(key, "ArrowRight" | "ArrowLeft" | "Home" | "End")
}

fn stepped_day_of(key: &str, current: usize, first_day: usize) -> Option<usize> {
    match key {
        "ArrowRight" => {
            let next = current + 1;
            Some(next.min(TODAY))
        }
        "ArrowLeft" => {
            let previous = current.saturating_sub(1);
            Some(previous.max(first_day))
        }
        "Home" => Some(first_day),
        "End" => Some(TODAY),
        _ => None,
    }
}

struct UptimeBar {
    key: Key,
    service: &'static Service,
    today_event: Option<DayEvent>,
    demo_day: Option<usize>,
}

component!(UptimeBar);

impl UptimeBar {
    #[track_caller]
    pub fn new(service: &'static Service) -> Self {
        Self {
            key: Key::here(),
            service,
            today_event: None,
            demo_day: None,
        }
    }

    pub fn today_event(mut self, today_event: Option<DayEvent>) -> Self {
        self.today_event = today_event;
        self
    }

    pub fn demo_day(mut self, demo_day: Option<usize>) -> Self {
        self.demo_day = demo_day;
        self
    }
}

impl RenderOnce for UptimeBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            service,
            today_event,
            demo_day,
            ..
        } = self;

        let pointer_day = use_signal(window, cx, || None::<usize>);
        let key_day = use_signal(window, cx, || None::<usize>);
        let last_day = use_hook(window, cx, || CopyValue::new(TODAY));
        let pointer = pointer_day();
        let key = key_day();
        let held = pointer.or(key);
        let active_day = held.or(demo_day);
        if let Some(day) = active_day {
            last_day.set(day);
        }
        let shown_day = last_day.cloned();
        let is_reading = active_day.is_some();
        let shown_event = event_of(service.id, today_event, shown_day);
        let shown_date = date_label_of(shown_day);
        let shown_word = day_word_of(shown_event.status);
        let shown_minutes = minutes_of(shown_event);
        let bar = use_measured_size(window, cx);
        let bar_width = bar.size().map_or(0.0, |size| size.width);
        let bubble_style = Look::new().left(bubble_left_of(shown_day, bar_width));
        let bubble_hidden = bubble_hidden_of(is_reading);
        let own_bubble_look = cn([bubble_look(), bubble_motion_look(), bubble_hidden]);
        let is_reading_by_keys = key.is_some();
        let spoken_reading = format!("{shown_date}: {shown_word}. {shown_minutes}");
        let cells = cells_of(service.id, today_event, active_day);
        let leave = {
            let pointer_day = pointer_day.clone();
            move |event: PointerEvent| {
                let is_mouse = event.pointer_type() == "mouse";
                if is_mouse {
                    pointer_day.set(None);
                }
            }
        };
        let focus = {
            let key_day = key_day.clone();
            let last_day = last_day.clone();
            move |_: ()| {
                spawn({
                    let key_day = key_day.clone();
                    let last_day = last_day.clone();
                    async move {
                        let is_keyboard = is_keyboard_focus().await;
                        if !is_keyboard {
                            return;
                        }
                        let last = last_day.cloned();
                        key_day.set(Some(last));
                    }
                });
            }
        };
        let blur = {
            let key_day = key_day.clone();
            let pointer_day = pointer_day.clone();
            move |_: ()| {
                key_day.set(None);
                pointer_day.set(None);
            }
        };
        let step = {
            let pointer_day = pointer_day.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key == "Escape" {
                    key_day.set(None);
                    return;
                }
                if !is_step_key(&key) {
                    return;
                }
                prevent_default();
                spawn({
                    let key_day = key_day.clone();
                    let last_day = last_day.clone();
                    let pointer_day = pointer_day.clone();
                    async move {
                        let first_day = first_day_for(&key).await;
                        let held = *key_day.peek();
                        let last = last_day.cloned();
                        let current = held.unwrap_or(last);
                        let next = stepped_day_of(&key, current, first_day);
                        let Some(next) = next else {
                            return;
                        };
                        pointer_day.set(None);
                        key_day.set(Some(next));
                    }
                });
            }
        };

        div()
            .look(Look::new().relative())
            .child(bar.probe())
            .child(
                html::tag()
                    .look(bar_look())
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label(format!(
                        "Uptime of {}, day by day. Use the arrow keys to read each day.",
                        service.name
                    ))
                    .on_pointer_leave(leave)
                    .on_focus(focus)
                    .on_blur(blur)
                    .on_key_down(step)
                    .children(cells.into_iter().map(|(day, look)| {
                        html::tag()
                            .key(day)
                            .look(look)
                            .data("day", true)
                            .data(format!("day={day}"), true)
                            .on_pointer_move({
                                let day = day.clone();
                                let pointer_day = pointer_day.clone();
                                move |_| pointer_day.set(Some(day))
                            })
                            .on_pointer_down({
                                let pointer_day = pointer_day.clone();
                                move |_| pointer_day.set(Some(day))
                            })
                    })),
            )
            .child(
                div()
                    .look(cn([
                        bubble_style,
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .bottom_full()
                            .z(10)
                            .mb_1p5()
                            .w_0(),
                    ]))
                    .data("aria-hidden", true)
                    .child(
                        div()
                            .look(own_bubble_look)
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(shown_date),
                            )
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(shown_word),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(shown_minutes),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .when(is_reading_by_keys, |parent| parent.child(spoken_reading)),
            )
    }
}

struct ServiceRow {
    key: Key,
    service: &'static Service,
    is_selected: bool,
    is_degraded: bool,
    is_pressed: bool,
    today_event: Option<DayEvent>,
    demo_day: Option<usize>,
    on_select: EventHandler<ServiceId>,
}

component!(ServiceRow);

impl ServiceRow {
    #[track_caller]
    pub fn new(service: &'static Service) -> Self {
        Self {
            key: Key::here(),
            service,
            is_selected: false,
            is_degraded: false,
            is_pressed: false,
            today_event: None,
            demo_day: None,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_degraded(mut self, is_degraded: bool) -> Self {
        self.is_degraded = is_degraded;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn today_event(mut self, today_event: Option<DayEvent>) -> Self {
        self.today_event = today_event;
        self
    }

    pub fn demo_day(mut self, demo_day: Option<usize>) -> Self {
        self.demo_day = demo_day;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(ServiceId) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for ServiceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            service,
            is_selected,
            is_degraded,
            is_pressed,
            today_event,
            demo_day,
            on_select,
            ..
        } = self;

        let tint = selected_tint_of(is_selected);
        let own_row_look = cn([row_look(), tint]);
        let row_tone = row_tone_of(is_selected);
        let pressed = pressed_quiet_of(is_pressed);
        let button_look = cn([row_button_look(), row_tone, pressed]);
        let dot_tone = dot_tone_of(is_degraded);
        let dot_look = cn([
            Look::new()
                .size_2()
                .flex_shrink_0()
                .rounded_full()
                .transition(Moves::COLORS, 300, Curve::Default),
            dot_tone,
        ]);
        let state_tone = state_tone_of(is_degraded);
        let state_look = cn([
            Look::new().text_xs().line_height(rems(1.0)).transition(
                Moves::COLORS,
                300,
                Curve::Default,
            ),
            state_tone,
        ]);
        let lost_today = today_event.map_or(0, |event| event.minutes);
        let uptime = uptime_of(service.id, lost_today);
        let uptime_text = uptime_text_of(uptime);

        div()
            .look(own_row_look)
            .child(
                html::button()
                    .look(button_look)
                    .aria_pressed(is_selected)
                    .on_click({
                        let service = service.clone();
                        move |_| on_select.call(service.id)
                    })
                    .child(div().look(dot_look).data("aria-hidden", true))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(service.name),
                            )
                            .child(
                                div().look(state_look).child(
                                    WordRoll::new()
                                        .text(state_word_of(is_degraded))
                                        .labels(state_words()),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_shrink_0()
                                    .flex_col()
                                    .items_end()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(format!("{uptime_text}%")),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("uptime over {DAY_COUNT} days")),
                            ),
                    ),
            )
            .child(
                UptimeBar::new(service)
                    .today_event(today_event)
                    .demo_day(demo_day),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .justify_between()
                            .text_size(px(11.0)),
                    )
                    .data("aria-hidden", true)
                    .child(
                        div()
                            .look(Look::new().at_container(px(448.0), |look| look.hidden()))
                            .child(format!("{PHONE_DAYS} days ago")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(448.0), |look| look.block()),
                            )
                            .child(format!("{DAY_COUNT} days ago")),
                    )
                    .child(div().child("Today")),
            )
    }
}

fn today_event_of(service_id: ServiceId, has_fault_today: bool) -> Option<DayEvent> {
    let is_models = service_id == ServiceId::Models;
    let is_hit = is_models && has_fault_today;
    if is_hit {
        return Some(FAULT_TODAY);
    }
    None
}

fn demo_day_of(service_id: ServiceId, reading: Option<Reading>) -> Option<usize> {
    let reading = reading?;
    if reading.service_id == service_id {
        return Some(reading.day);
    }
    None
}

fn is_pressed_of(service_id: ServiceId, pressed: Option<&'static str>) -> bool {
    let control = format!("service-{}", service_id.value());
    pressed.is_some_and(|current| current == control)
}

pub struct ServiceList {
    key: Key,
    selected: ServiceId,
    has_fault_today: bool,
    is_fault_open: bool,
    demo_reading: Option<Reading>,
    pressed: Option<&'static str>,
    on_select: EventHandler<ServiceId>,
}

component!(ServiceList);

#[allow(dead_code)]
impl ServiceList {
    #[track_caller]
    pub fn new(selected: ServiceId) -> Self {
        Self {
            key: Key::here(),
            selected,
            has_fault_today: false,
            is_fault_open: false,
            demo_reading: None,
            pressed: None,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn has_fault_today(mut self, has_fault_today: bool) -> Self {
        self.has_fault_today = has_fault_today;
        self
    }

    pub fn is_fault_open(mut self, is_fault_open: bool) -> Self {
        self.is_fault_open = is_fault_open;
        self
    }

    pub fn demo_reading(mut self, demo_reading: Option<Reading>) -> Self {
        self.demo_reading = demo_reading;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(ServiceId) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for ServiceList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            selected,
            has_fault_today,
            is_fault_open,
            demo_reading,
            pressed,
            on_select,
            ..
        } = self;

        div()
            .look(list_look())
            .role(Role::Region)
            .aria_label("Services")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .role(Role::List)
                    .children(SERVICES.iter().map(|service| {
                        ServiceRow::new(service)
                            .key(service.id.value())
                            .is_selected(selected == service.id)
                            .is_degraded(service.id == ServiceId::Models && is_fault_open)
                            .is_pressed(is_pressed_of(service.id, pressed))
                            .today_event(today_event_of(service.id, has_fault_today))
                            .demo_day(demo_day_of(service.id, demo_reading))
                            .on_select({
                                let on_select = on_select.clone();
                                move |event| on_select.call(event)
                            })
                    })),
            )
    }
}

pub(super) fn first_day_script() -> Script {
    Script::run(|item| async move {
        let _ = item.send(0.0);
    })
}
