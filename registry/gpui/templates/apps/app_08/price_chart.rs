use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::segments::{Segment, Segments};

use super::geometry::Cell;
use super::looks::move_look_of;
use super::model::{Desk, INTERVALS};

fn wick_look() -> Look {
    Look::new()
        .absolute()
        .left_1_2()
        .w_px()
        .translate_x(relative(-0.5))
}

fn body_look() -> Look {
    Look::new()
        .absolute()
        .left(relative(0.15))
        .right(relative(0.15))
        .rounded(px(1.0))
}

fn volume_look() -> Look {
    Look::new()
        .absolute()
        .left(relative(0.15))
        .right(relative(0.15))
        .bottom_0()
        .rounded_t(px(1.0))
        .opacity(0.35)
}

fn ink_of(is_up: bool) -> Look {
    if is_up {
        return Look::new().bg(theme().success);
    }
    Look::new().bg(theme().destructive)
}

fn column_look_of(is_pointed: bool) -> Look {
    if is_pointed {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .relative()
            .min_w_0()
            .flex_1();
    }
    Look::new().relative().min_w_0().flex_1()
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        _ => 0,
    }
}

fn interval_segments() -> Vec<Segment> {
    let intervals = INTERVALS.iter();
    let segments = intervals.map(|interval| Segment::new(interval.0, interval.0));
    segments.collect()
}

struct Column {
    key: Key,
    cell: Cell,
    is_pointed: bool,
    on_point: EventHandler<usize>,
}

component!(Column);

impl Column {
    #[track_caller]
    pub fn new(cell: Cell) -> Self {
        Self {
            key: Key::here(),
            cell,
            is_pointed: false,
            on_point: Callback::new(|_| {}),
        }
    }

    pub fn is_pointed(mut self, is_pointed: bool) -> Self {
        self.is_pointed = is_pointed;
        self
    }

    pub fn on_point(mut self, on_point: impl Fn(usize) + 'static) -> Self {
        self.on_point = Callback::new(on_point);
        self
    }
}

impl RenderOnce for Column {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            cell,
            is_pointed,
            on_point,
            ..
        } = self;

        let index = cell.index;
        let ink = ink_of(cell.is_up);
        html::tag()
            .look(column_look_of(is_pointed))
            .on_pointer_enter(move |_| on_point.call(index))
            .child(
                div()
                    .look(Look::new().absolute().left_0().right_0().top_0().h_4_5())
                    .child(div().look(cn([cn([wick_look(), ink.clone()]), cell.wick.clone()])))
                    .child(div().look(cn([cn([body_look(), ink.clone()]), cell.body.clone()]))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h(relative(0.16)),
                    )
                    .child(div().look(cn([cn([volume_look(), ink]), cell.volume.clone()]))),
            )
    }
}

pub struct PriceChart {
    key: Key,
    desk: Signal<Desk>,
}

roots!(PriceChart);

#[allow(dead_code)]
impl PriceChart {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderRoots for PriceChart {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { desk, .. } = self;

        let desk = desk;
        let quote = desk.read().quote();
        let frame = desk.read().frame();
        let pointed = desk.read().pointed;
        let reading = desk.read().candle_reading();
        let interval = desk.read().interval_label();
        let walk = {
            let desk = desk.clone();
            move |event: KeyDownEvent| {
                let step = step_of(&html::key_of(&event).to_string());
                if step == 0 {
                    return;
                }
                prevent_default();
                desk.write().step_pointed(step);
            }
        };
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_shrink_0()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_4()
                            .gap_y_2()
                            .px_3()
                            .pt_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(quote.symbol),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_lg().line_height(rems(1.75)).tabular())
                                    .child(quote.price.clone()),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().text_size(px(13.0)),
                                        move_look_of(quote.is_up),
                                    ]))
                                    .child(quote.change.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .hidden()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .at_container(px(672.0), |look| look.block()),
                                    )
                                    .child(format!("{}, {}", quote.name, quote.sector)),
                            ),
                    )
                    .child(
                        Segments::new()
                            .label("Candle length")
                            .value(interval)
                            .segments(interval_segments())
                            .on_value_change({
                                let desk = desk.clone();
                                move |label: String| desk.write().change_interval(&label)
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .px_3()
                            .py_2()
                            .text_xs()
                            .line_height(rems(1.0))
                            .whitespace_normal()
                            .tabular(),
                    )
                    .child(reading),
            )
            .child(
                div()
                    .look(Look::new().flex().min_h_56().flex_1().px_3())
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .rounded(theme().radius_md)
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                            )
                            .role(Role::Group)
                            .tabindex(0)
                            .aria_label(format!(
                                "Candles of {}, arrow keys read each one",
                                quote.symbol
                            ))
                            .on_key_down(walk)
                            .on_pointer_leave({
                                let desk = desk.clone();
                                move |_| desk.write().point_at(None)
                            })
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .pointer_events_none()
                                            .absolute()
                                            .left_0()
                                            .right_0()
                                            .top_0()
                                            .h_4_5(),
                                    )
                                    .data("aria-hidden", true)
                                    .children(frame.marks.iter().map(|mark| {
                                        div().look(cn([
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.06))
                                                .absolute()
                                                .left_0()
                                                .right_0()
                                                .h_px(),
                                            mark.style.clone(),
                                        ]))
                                    }))
                                    .when_some(frame.entry.clone(), |parent, entry| {
                                        parent.child(
                                            div()
                                                .look(cn([
                                                    Look::new()
                                                        .border_color(theme().primary)
                                                        .absolute()
                                                        .left_0()
                                                        .right_0()
                                                        .z(10)
                                                        // GPUI draws no dash in a box as thin as its line.
                                                        .h(px(4.0))
                                                        .border_t_1()
                                                        .border_dashed(),
                                                    entry.style.clone(),
                                                ]))
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .bg(theme().card)
                                                                .text_color(theme().primary_ink)
                                                                .absolute()
                                                                .left_0()
                                                                .bottom_0p5()
                                                                .rounded(theme().radius_sm)
                                                                .px_1()
                                                                .text_xs()
                                                                .line_height(rems(1.0))
                                                                .tabular(),
                                                        )
                                                        .child(format!(
                                                            "Your average {}",
                                                            entry.label
                                                        )),
                                                ),
                                        )
                                    }),
                            )
                            .children(frame.cells.into_iter().map(|cell| {
                                Column::new(cell.clone())
                                    .key(cell.index)
                                    .is_pointed(pointed == Some(cell.index))
                                    .on_point({
                                        let desk = desk.clone();
                                        move |index: usize| desk.write().point_at(Some(index))
                                    })
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .w(rems(3.5))
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .data("aria-hidden", true)
                            .child(
                                div()
                                    .look(Look::new().absolute().left_0().right_0().top_0().h_4_5())
                                    .children(frame.marks.iter().map(|mark| {
                                        div()
                                            .look(cn([
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .absolute()
                                                    .right_0()
                                                    .translate_y(relative(-0.5)),
                                                mark.style.clone(),
                                            ]))
                                            .child(mark.label.clone())
                                    }))
                                    .child(
                                        div()
                                            .look(cn([
                                                Look::new()
                                                    .bg(theme().foreground)
                                                    .text_color(theme().background)
                                                    .absolute()
                                                    .right_0()
                                                    .translate_y(relative(-0.5))
                                                    .rounded(theme().radius_sm)
                                                    .px_1()
                                                    .py_0p5(),
                                                frame.last.style.clone(),
                                            ]))
                                            .child(frame.last.label.clone()),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_shrink_0()
                            .justify_between()
                            .py_2()
                            .pl_3()
                            .pr(rems(4.25))
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .data("aria-hidden", true)
                    .children(
                        frame
                            .times
                            .into_iter()
                            .map(|time| div().id(time.clone()).child(time)),
                    ),
            )
    }
}
