use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;

use super::data::{EventKind, STRIP, StripDay, events_of_day, kind_word_of};
use super::roving::roving_target_of;

const KINDS: [EventKind; 3] = [EventKind::Call, EventKind::Demo, EventKind::Deadline];

const MAX_DOTS: usize = 3;

fn day_look() -> Look {
    Look::new()
        .flex()
        .h_16()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_1()
        .rounded(theme().radius_lg)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn day_number_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn kind_dot_of(kind: EventKind) -> Look {
    match kind {
        EventKind::Call => Look::new().bg(theme().info),
        EventKind::Demo => Look::new().bg(theme().primary),
        EventKind::Deadline => Look::new().bg(theme().warning),
    }
}

fn is_weekend_day(day: &StripDay) -> bool {
    let is_saturday = day.weekday == "Sat";
    let is_sunday = day.weekday == "Sun";
    is_saturday || is_sunday
}

fn selected_look_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn weekday_tone_of(is_weekend: bool) -> Look {
    if is_weekend {
        return Look::new().text_color(theme().muted_foreground.opacity(0.6));
    }
    Look::new().text_color(theme().muted_foreground)
}

fn today_look_of(is_today: bool) -> Look {
    if is_today {
        return Look::new()
            .bg(theme().primary)
            .text_color(theme().primary_foreground);
    }
    Look::new()
}

fn tab_index_of(index: usize, owner: usize) -> i32 {
    if index == owner {
        return 0;
    }
    -1
}

fn day_press_of(index: usize) -> String {
    format!("day-{index}")
}

fn is_day_pressed(pressed: Option<&str>, index: usize) -> bool {
    let press = day_press_of(index);
    pressed == Some(press.as_str())
}

struct DayCell {
    key: Key,
    day: StripDay,
    is_selected: bool,
    is_pressed: bool,
    tab_index: i32,
    on_select: EventHandler<usize>,
    on_focus_day: EventHandler<usize>,
}

component!(DayCell);

impl DayCell {
    #[track_caller]
    pub fn new(day: StripDay) -> Self {
        Self {
            key: Key::here(),
            day,
            is_selected: false,
            is_pressed: false,
            tab_index: 0,
            on_select: Callback::new(|_| {}),
            on_focus_day: Callback::new(|_| {}),
        }
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn tab_index(mut self, tab_index: i32) -> Self {
        self.tab_index = tab_index;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(usize) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_focus_day(mut self, on_focus_day: impl Fn(usize) + 'static) -> Self {
        self.on_focus_day = Callback::new(on_focus_day);
        self
    }
}

impl RenderOnce for DayCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            day,
            is_selected,
            is_pressed,
            tab_index,
            on_select,
            on_focus_day,
            ..
        } = self;

        let index = day.index;
        let events = events_of_day(index);
        let is_today = index == 0;
        let is_weekend = is_weekend_day(&day);
        let shown_count = events.len().min(MAX_DOTS);
        let dots = &events[..shown_count];
        let event_count = count_of(events.len(), "event", None);
        let spoken = format!("{}, {event_count}", day.spoken);
        let own_day_look = cn([
            day_look(),
            selected_look_of(is_selected),
            pressed_quiet_of(is_pressed),
        ]);
        let weekday_look = cn([
            Look::new().text_xs().line_height(rems(1.0)),
            weekday_tone_of(is_weekend),
        ]);
        let number_look = cn([day_number_look(), today_look_of(is_today)]);
        html::button()
            .look(own_day_look)
            .data("day", true)
            .data(format!("day={index}"), true)
            .aria_label(spoken)
            .aria_pressed(is_selected)
            .tabindex(tab_index)
            .on_click({
                let index = index.clone();
                move |_| on_select.call(index)
            })
            .on_focus(move |_| on_focus_day.call(index))
            .child(div().look(weekday_look).child(day.weekday))
            .child(div().look(number_look).child(day.day_of_month.to_string()))
            .child(
                div()
                    .look(Look::new().flex().h_1p5().items_center().gap_0p5())
                    .data("aria-hidden", true)
                    .children(dots.iter().map(|event| {
                        div().id(event.id).look(cn([
                            Look::new().size_1p5().rounded_full(),
                            kind_dot_of(event.kind),
                        ]))
                    })),
            )
    }
}

struct Agenda {
    key: Key,
    day_index: Option<usize>,
}

roots!(Agenda);

impl Agenda {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            day_index: None,
        }
    }

    pub fn day_index(mut self, day_index: Option<usize>) -> Self {
        self.day_index = day_index;
        self
    }
}

impl RenderRoots for Agenda {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { day_index, .. } = self;

        let Some(day_index) = day_index else {
            return Roots::new().child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1()
                            .py_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Select a day to see what is planned"),
            );
        };
        let day = &STRIP[day_index];
        let events = events_of_day(day_index);
        let has_events = !events.is_empty();
        let keyed = [day_index];
        Roots::new().children(keyed.into_iter().map(|index| {
            div()
                .id(index)
                .look(
                    Look::new()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .px_1()
                        .py_2()
                        .transition(Moves::OPACITY, 300, Curve::Default)
                        .starting(|look| look.opacity(0.0)),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_xs()
                                .line_height(rems(1.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(day.spoken.clone()),
                )
                .when(!has_events, |parent| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Nothing planned"),
                    )
                })
                .children(events.iter().map(|event| {
                    div()
                        .id(event.id)
                        .look(
                            Look::new()
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_size(px(13.0)),
                        )
                        .child(
                            div()
                                .look(cn([
                                    Look::new().size_1p5().flex_shrink_0().rounded_full(),
                                    kind_dot_of(event.kind),
                                ]))
                                .data("aria-hidden", true),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .w_11()
                                        .flex_shrink_0()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(event.time),
                        )
                        .child(
                            div()
                                .look(Look::new().min_w_0().flex_1().truncate())
                                .child(event.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .hidden()
                                        .flex_shrink_0()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .at_container_named("page", px(448.0), |look| look.block()),
                                )
                                .child(kind_word_of(event.kind)),
                        )
                }))
        }))
    }
}

pub struct DayStrip {
    key: Key,
    day_index: Option<usize>,
    pressed: Option<&'static str>,
    on_select: EventHandler<usize>,
}

component!(DayStrip);
ndekoui_gpui::default_new!(DayStrip);

#[allow(dead_code)]
impl DayStrip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            day_index: None,
            pressed: None,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn day_index(mut self, day_index: Option<usize>) -> Self {
        self.day_index = day_index;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(usize) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for DayStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            day_index,
            pressed,
            on_select,
            ..
        } = self;

        let focus_index = use_signal(window, cx, || None::<usize>);
        let held = focus_index().or(day_index);
        let owner = held.unwrap_or(0);
        let walk = move |event: KeyDownEvent| {
            let current = *focus_index.peek();
            let Some(current) = current else {
                return;
            };
            let key = html::key_of(&event).to_string();
            let next = roving_target_of(&key, current, STRIP.len());
            let Some(next) = next else {
                return;
            };
            if next == current {
                return;
            }
            prevent_default();
            let selector = format!("[data-day=\"{next}\"]");
            page::focus_on(&selector);
        };
        html::tag()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .data("section=calendar", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_4()
                            .gap_y_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mr_auto()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Next 14 days"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::List)
                            .children(KINDS.into_iter().map(|kind| {
                                div()
                                    .id(kind_word_of(kind))
                                    .look(Look::new().flex().items_center().gap_1p5())
                                    .child(
                                        div()
                                            .look(cn([
                                                Look::new().size_1p5().rounded_full(),
                                                kind_dot_of(kind),
                                            ]))
                                            .data("aria-hidden", true),
                                    )
                                    .child(kind_word_of(kind))
                            })),
                    ),
            )
            .child(
                html::tag()
                    .look(Look::new().grid().grid_cols(7).gap_1().at_container_named(
                        "page",
                        px(672.0),
                        |look| look.grid_cols(14),
                    ))
                    .role(Role::Group)
                    .aria_label("Days. The arrow keys move between them")
                    .on_key_down(walk)
                    .children(STRIP.iter().map(|day| {
                        DayCell::new(day.clone())
                            .key(day.index)
                            .is_selected(Some(day.index) == day_index)
                            .is_pressed(is_day_pressed(pressed, day.index))
                            .tab_index(tab_index_of(day.index, owner))
                            .on_select({
                                let on_select = on_select.clone();
                                move |event| on_select.call(event)
                            })
                            .on_focus_day(move |index: usize| focus_index.set(Some(index)))
                    })),
            )
            .child(
                AnimatedSize::new().children(Agenda::new().day_index(day_index).roots(window, cx)),
            )
    }
}
