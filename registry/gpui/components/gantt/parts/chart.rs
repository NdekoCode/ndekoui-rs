use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::lib::words::count_of;

use super::plan::{Plan, Zoom, is_too_early, plan_named, span_text, ticks_of, weekends_of};

fn scroller_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_x_scroll()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn sheet_look() -> Look {
    Look::new()
        .relative()
        .using(|look, vars| look.w(vars.px("chart") + px(136.0)))
        .min_w_full()
        .var("names", rems(8.5))
        .sm(|look| {
            look.using(|look, vars| look.w(vars.px("chart") + px(176.0)))
                .var("names", rems(11.0))
        })
}

fn name_look() -> Look {
    Look::new()
        .bg(theme().card)
        .hairline_r()
        .border_color(theme().border)
        .sticky()
        .left_0()
        .z(20)
        .flex()
        .using(|look, vars| look.w(vars.px("names")))
        .flex_shrink_0()
        .items_center()
        .px_3()
}

fn row_look() -> Look {
    Look::new()
        .group("row")
        .flex()
        .h_10()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
}

fn tick_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .gap_1()
        .overflow_hidden()
        .pl_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .whitespace_nowrap()
        .tabular()
}

fn bar_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_6()
        .w_full()
        .cursor_pointer()
        .items_center()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .text_xs()
        .line_height(rems(1.0))
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .when_data("aria-pressed", |look| {
            look.ring(px(2.0), theme().foreground.opacity(0.4))
        })
}

fn bar_moves_look() -> Look {
    Look::new()
        .cursor_grab()
        .active(|look| look.cursor_grabbing())
}

fn diamond_look() -> Look {
    Look::new()
        .mx_auto()
        .block()
        .size_3p5()
        .flex_shrink_0()
        .rotate(45.0)
        .cursor_pointer()
        .rounded(px(3.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .when_data("aria-pressed", |look| {
            look.ring(px(2.0), theme().foreground.opacity(0.4))
        })
}

fn grip_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .flex()
        .w_2p5()
        .cursor_ew_resize()
        .items_center()
        .justify_center()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_focus_within("bar", |look| look.opacity(1.0))
        .group_hover("bar", |look| look.opacity(1.0))
        .after(|look| {
            look.bg(theme().foreground.opacity(0.4))
                .h_3()
                .w_0p5()
                .rounded_full()
        })
}

fn place_look() -> Look {
    Look::new()
        .group("bar")
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .z(10)
        .flex()
        .items_center()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

const ROW_HEIGHT: f64 = 40.0;

const TURN: f64 = 6.0;

const ROOM_FOR_TEXT: f64 = 52.0;

const STILL: DragLimits = DragLimits::Sides(BoxSides {
    left: Some(0.0),
    right: Some(0.0),
    top: Some(0.0),
    bottom: Some(0.0),
});

#[derive(Clone, Debug, PartialEq)]
struct Link {
    id: String,
    path: String,
    is_broken: bool,
}

fn link_path_of(from: Plan, to: Plan, rows: (usize, usize), width: f64) -> String {
    let start_x = from.end() as f64 * width;
    let end_x = to.start as f64 * width;
    let start_y = (rows.0 as f64 + 0.5) * ROW_HEIGHT;
    let end_y = (rows.1 as f64 + 0.5) * ROW_HEIGHT;
    let out_x = start_x + TURN;
    let in_x = end_x - TURN;
    let gap_y = (rows.0 as f64 + 1.0) * ROW_HEIGHT;
    let arrow = "m-4 -3.5l4 3.5l-4 3.5";
    if out_x <= in_x {
        return format!("M{start_x} {start_y}H{out_x}V{end_y}H{end_x}{arrow}");
    }
    format!("M{start_x} {start_y}H{out_x}V{gap_y}H{in_x}V{end_y}H{end_x}{arrow}")
}

fn links_of(plans: &[Plan], width: f64) -> Vec<Link> {
    let mut links = Vec::new();
    for (row, plan) in plans.iter().enumerate() {
        for id in plan.after {
            let from_row = plans.iter().position(|listed| listed.id == *id);
            let from = plan_named(plans, id);
            let (Some(from_row), Some(from)) = (from_row, from) else {
                continue;
            };
            links.push(Link {
                id: format!("{id}-{}", plan.id),
                path: link_path_of(from, *plan, (from_row, row), width),
                is_broken: plan.start < from.end(),
            });
        }
    }
    links
}

fn link_look_of(is_broken: bool) -> Look {
    if is_broken {
        return Look::new().stroke(theme().destructive).transition(
            Moves::COLORS,
            150,
            Curve::Default,
        );
    }
    Look::new()
        .stroke(theme().foreground.opacity(0.35))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn span_style_of(day: i64, length: i64, width: f64) -> Look {
    let left = day as f64 * width;
    let size = length as f64 * width;
    Look::new().left(px(left as f32)).w(px(size as f32))
}

fn place_style_of(plan: Plan, width: f64) -> Look {
    let left = plan.start as f64 * width;
    let size = plan.length as f64 * width;
    Look::new().translate_x(px(left as f32)).w(px(size as f32))
}

fn still_if(is_dragging: bool) -> Look {
    if is_dragging {
        return Look::new().no_transition();
    }
    Look::new()
}

fn bar_style_of(plan: Plan) -> Look {
    let color = plan.color;
    Look::new().bg(mix(css_color(color), theme().card, 0.24))
}

fn fill_style_of(plan: Plan) -> Look {
    let color = plan.color;
    let share = f64::from(plan.progress) / 100.0;
    let fill = mix(css_color(color), theme().card, 0.48);
    Look::new().bg(fill).scale_x(share as f32)
}

fn moves_look_of(can_change: bool) -> Look {
    if can_change {
        return bar_moves_look();
    }
    Look::new()
}

fn bar_text_of(plan: Plan, width: f64) -> String {
    let size = plan.length as f64 * width;
    if size < ROOM_FOR_TEXT {
        return String::new();
    }
    if plan.progress > 0 {
        return format!("{}%", plan.progress);
    }
    count_of(plan.length as usize, "day", None)
}

fn bar_label_of(plan: Plan, first: i64, is_early: bool, can_change: bool) -> String {
    let mut label = format!("{}, {}", plan.name, span_text(first, plan));
    if plan.is_milestone {
        label.push_str(", milestone");
    }
    if plan.progress > 0 {
        label.push_str(&format!(", {}% done", plan.progress));
    }
    if is_early {
        label.push_str(", starts too early");
    }
    if can_change {
        label.push_str(". Arrow keys move it, Shift and arrow keys change its length");
    }
    label
}

fn days_of_key(key: &str) -> Option<i64> {
    match key {
        "ArrowLeft" => Some(-1),
        "ArrowRight" => Some(1),
        _ => None,
    }
}

fn days_moved_by(info: &PanInfo, width: f64) -> i64 {
    (info.offset.x / width).round() as i64
}

fn chart_style_of(days: i64, width: f64) -> Look {
    let size = days as f64 * width;
    Look::new().var("chart", px(size as f32))
}

fn today_style_of(today: i64, width: f64) -> Look {
    let left = (today as f64 + 0.5) * width;
    Look::new().left(px(left as f32))
}

fn still_drag(
    on_start: Callback<PanInfo>,
    on_drag: Callback<PanInfo>,
    listens: bool,
) -> DragOptions {
    DragOptions {
        limits: STILL,
        elastic: DragElastic::Off,
        has_momentum: false,
        listens,
        on_start: Some(on_start),
        on_drag: Some(on_drag),
        ..DragOptions::new(Some(DragDirection::X))
    }
}

struct GanttBar {
    key: Key,
    plan: Plan,
    first: i64,
    days: i64,
    width: f64,
    is_early: bool,
    is_selected: bool,
    on_select: Option<Callback<&'static str>>,
    on_grab: Option<Callback<()>>,
    on_change: Option<Callback<Plan>>,
}

component!(GanttBar);

impl GanttBar {
    #[track_caller]
    pub fn new(plan: Plan) -> Self {
        Self {
            key: Key::here(),
            plan,
            first: 0,
            days: 0,
            width: 0.0,
            is_early: false,
            is_selected: false,
            on_select: None,
            on_grab: None,
            on_change: None,
        }
    }

    pub fn first(mut self, first: i64) -> Self {
        self.first = first;
        self
    }

    pub fn days(mut self, days: i64) -> Self {
        self.days = days;
        self
    }

    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }

    pub fn is_early(mut self, is_early: bool) -> Self {
        self.is_early = is_early;
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Some(Callback::new(on_select));
        self
    }

    pub fn on_grab(mut self, on_grab: impl Fn(()) + 'static) -> Self {
        self.on_grab = Some(Callback::new(on_grab));
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Plan) + 'static) -> Self {
        self.on_change = Some(Callback::new(on_change));
        self
    }
}

impl RenderOnce for GanttBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            plan,
            first,
            days,
            width,
            is_early,
            is_selected,
            on_select,
            on_grab,
            on_change,
            ..
        } = self;

        let held = use_hook(window, cx, || CopyValue::new(plan));
        let can_change = on_change.is_some();
        let grab = use_callback(window, cx, {
            let held = held.clone();
            let on_grab = on_grab.clone();
            let plan = plan.clone();
            move |_: PanInfo| {
                held.set(plan);
                if let Some(on_grab) = on_grab.clone() {
                    on_grab.call(());
                }
            }
        });
        let send = {
            let plan = plan.clone();
            move |next: Plan| {
                let Some(on_change) = on_change.clone() else {
                    return;
                };
                if next != plan {
                    on_change.call(next);
                }
            }
        };
        let slide = use_callback(window, cx, {
            let days = days.clone();
            let held = held.clone();
            let send = send.clone();
            let width = width.clone();
            move |info: PanInfo| {
                let by = days_moved_by(&info, width);
                send(held.cloned().moved(by, days));
            }
        });
        let stretch = use_callback(window, cx, {
            let days = days.clone();
            let send = send.clone();
            let width = width.clone();
            move |info: PanInfo| {
                let by = days_moved_by(&info, width);
                send(held.cloned().stretched(by, days));
            }
        });
        let bar = use_drag(window, cx, still_drag(grab.clone(), slide, can_change));
        let grip = use_drag(window, cx, still_drag(grab, stretch, can_change));
        let press_key = {
            let can_change = can_change.clone();
            let plan = plan.clone();
            move |event: KeyDownEvent| {
                let Some(by) = days_of_key(&html::key_of(&event).to_string()) else {
                    return;
                };
                if !can_change {
                    return;
                }
                prevent_default();
                if let Some(on_grab) = on_grab.clone() {
                    on_grab.call(());
                }
                if event.keystroke.modifiers.shift {
                    send(plan.stretched(by, days));
                    return;
                }
                send(plan.moved(by, days));
            }
        };
        let select = {
            let plan = plan.clone();
            move |_: ClickEvent| {
                if let Some(on_select) = on_select.clone() {
                    on_select.call(plan.id);
                }
            }
        };
        let is_dragging = bar.is_dragging() || grip.is_dragging();
        let label = bar_label_of(plan, first, is_early, can_change);
        let can_stretch = can_change && !plan.is_milestone;
        div()
            .look(cn([
                place_style_of(plan, width),
                cn([place_look(), still_if(is_dragging)]),
            ]))
            .map(|parent| {
                if plan.is_milestone {
                    return parent.child(
                        html::button()
                            .look(cn([
                                Look::new().bg(css_color(plan.color)),
                                cn([diamond_look(), moves_look_of(can_change)]),
                            ]))
                            .aria_label(label)
                            .aria_pressed(is_selected)
                            .on_click(select)
                            .on_key_down(press_key)
                            .carried(bar),
                    );
                }
                parent.child(
                    html::button()
                        .look(cn([
                            bar_style_of(plan),
                            cn([bar_look(), moves_look_of(can_change)]),
                        ]))
                        .aria_label(label)
                        .aria_pressed(is_selected)
                        .on_click(select)
                        .on_key_down(press_key)
                        .child(
                            div()
                                .look(cn([
                                    fill_style_of(plan),
                                    Look::new()
                                        .absolute()
                                        .inset_0()
                                        .origin(0.0, 0.5)
                                        .transition(Moves::MOVE, 200, Curve::Default)
                                        .motion_reduce(|look| look.no_transition()),
                                ]))
                                .data("aria-hidden", true),
                        )
                        .child(
                            div()
                                .look(Look::new().relative().truncate().px_2().tabular())
                                .child(bar_text_of(plan, width)),
                        )
                        .carried(bar),
                )
            })
            .when(can_stretch, |parent| {
                parent.child(
                    div()
                        .look(grip_look())
                        .data("aria-hidden", true)
                        .carried(grip),
                )
            })
    }
}

pub struct GanttChart {
    key: Key,
    label: String,
    plans: Vec<Plan>,
    first: i64,
    days: i64,
    zoom: Zoom,
    today: Option<i64>,
    selected: Option<&'static str>,
    on_select: Option<Callback<&'static str>>,
    on_grab: Option<Callback<()>>,
    on_change: Option<Callback<Plan>>,
}

component!(GanttChart);

#[allow(dead_code)]
impl GanttChart {
    #[track_caller]
    pub fn new(plans: Vec<Plan>) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            plans,
            first: 0,
            days: 0,
            zoom: Default::default(),
            today: None,
            selected: None,
            on_select: None,
            on_grab: None,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn first(mut self, first: i64) -> Self {
        self.first = first;
        self
    }

    pub fn days(mut self, days: i64) -> Self {
        self.days = days;
        self
    }

    pub fn zoom(mut self, zoom: Zoom) -> Self {
        self.zoom = zoom;
        self
    }

    pub fn today(mut self, today: i64) -> Self {
        self.today = Some(today);
        self
    }

    pub fn selected(mut self, selected: &'static str) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Some(Callback::new(on_select));
        self
    }

    pub fn on_grab(mut self, on_grab: impl Fn(()) + 'static) -> Self {
        self.on_grab = Some(Callback::new(on_grab));
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Plan) + 'static) -> Self {
        self.on_change = Some(Callback::new(on_change));
        self
    }
}

impl RenderOnce for GanttChart {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            plans,
            first,
            days,
            zoom,
            today,
            selected,
            on_select,
            on_grab,
            on_change,
            ..
        } = self;

        let width = zoom.day_width();
        let height = plans.len() as f64 * ROW_HEIGHT;
        let chart_width = days as f64 * width;
        let ticks = ticks_of(zoom, first, days);
        let lines = ticks.clone();
        let links = links_of(&plans, width);
        div()
            .look(scroller_look())
            .role(Role::Group)
            .aria_label(label)
            .child(
                div()
                    .look(cn([chart_style_of(days, width), sheet_look()]))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hairline_b()
                                    .border_color(theme().border)
                                    .flex()
                                    .h_9(),
                            )
                            .child(div().look(name_look()))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .using(|look, vars| look.w(vars.px("chart")))
                                            .flex_shrink_0(),
                                    )
                                    .data("aria-hidden", true)
                                    .children(ticks.into_iter().map(|tick| {
                                        div()
                                            .id(tick.day.to_string())
                                            .look(cn([
                                                span_style_of(tick.day, tick.length, width),
                                                tick_look(),
                                            ]))
                                            .when(tick.has_number, |parent| {
                                                parent.child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().foreground),
                                                        )
                                                        .child(tick.number.to_string()),
                                                )
                                            })
                                            .child(tick.label)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .pointer_events_none()
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .using(|look, vars| {
                                                look.left(vars.px("names")).w(vars.px("chart"))
                                            }),
                                    )
                                    .data("aria-hidden", true)
                                    .children(weekends_of(zoom, first, days).into_iter().map(
                                        |day| {
                                            div().id(day.to_string()).look(cn([
                                                span_style_of(day, 1, width),
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.03))
                                                    .absolute()
                                                    .top_0()
                                                    .bottom_0(),
                                            ]))
                                        },
                                    ))
                                    .children(lines.into_iter().map(|tick| {
                                        div().id(tick.day.to_string()).look(cn([
                                            span_style_of(tick.day, tick.length, width),
                                            Look::new()
                                                .hairline_r()
                                                .border_color(theme().border.opacity(0.6))
                                                .absolute()
                                                .top_0()
                                                .bottom_0(),
                                        ]))
                                    }))
                                    .when_some(today, |parent, today| {
                                        parent.child(
                                            div().look(cn([
                                                today_style_of(today, width),
                                                Look::new()
                                                    .bg(theme().primary)
                                                    .absolute()
                                                    .top_0()
                                                    .bottom_0()
                                                    .w_px(),
                                            ])),
                                        )
                                    })
                                    .child(
                                        paint::vector(chart_width as f32, height as f32)
                                            .look(cn([
                                                Look::new().stroke_width(px(1.5)),
                                                Look::new().h(px(height as f32)),
                                                Look::new().w(px(chart_width as f32)),
                                                Look::new()
                                                    .absolute()
                                                    .left_0()
                                                    .top_0()
                                                    .overflow_visible(),
                                            ]))
                                            .shapes(links.into_iter().map(|link| {
                                                paint::path(&link.path)
                                                    .look(link_look_of(link.is_broken))
                                                    .attribute("fill", "none")
                                                    .attribute("stroke-linejoin", "round")
                                                    .attribute("stroke-linecap", "round")
                                            })),
                                    ),
                            )
                            .child(div().look(Look::new()).role(Role::List).children(
                                plans.clone().into_iter().map(|plan| {
                                    div()
                                        .id(plan.id)
                                        .look(row_look())
                                        .child(
                                            div().look(name_look()).child(
                                                html::tag()
                                                    .look(
                                                        Look::new().truncate().text_size(px(13.0)),
                                                    )
                                                    .title(plan.name)
                                                    .child(plan.name),
                                            ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .relative()
                                                        .using(|look, vars| {
                                                            look.w(vars.px("chart"))
                                                        })
                                                        .flex_shrink_0(),
                                                )
                                                .child(
                                                    GanttBar::new(plan)
                                                        .first(first)
                                                        .days(days)
                                                        .width(width)
                                                        .is_early(is_too_early(&plans, plan))
                                                        .is_selected(selected == Some(plan.id))
                                                        .when_some(
                                                            on_select.clone(),
                                                            |parent, on_select| {
                                                                parent.on_select(move |event| {
                                                                    on_select.call(event)
                                                                })
                                                            },
                                                        )
                                                        .when_some(
                                                            on_grab.clone(),
                                                            |parent, on_grab| {
                                                                parent.on_grab(move |event| {
                                                                    on_grab.call(event)
                                                                })
                                                            },
                                                        )
                                                        .when_some(
                                                            on_change.clone(),
                                                            |parent, on_change| {
                                                                parent.on_change(move |event| {
                                                                    on_change.call(event)
                                                                })
                                                            },
                                                        ),
                                                ),
                                        )
                                }),
                            )),
                    ),
            )
    }
}
