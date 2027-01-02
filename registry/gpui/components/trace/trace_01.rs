use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronRightIcon, CircleAlertIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::page_moves::focus_on;

use super::parts::looks::{
    bar_look, card_look, fact_name_look, fact_value_look, ms_text_of, present_if,
};

#[derive(Clone)]
struct Span {
    name: &'static str,
    service: usize,
    depth: usize,
    start: u32,
    length: u32,
    has_failed: bool,
    note: &'static str,
}

const SERVICES: [&str; 4] = ["Shop", "Stock", "Payment", "Mail"];

const SPANS: [Span; 10] = [
    Span {
        name: "Place the order",
        service: 0,
        depth: 0,
        start: 0,
        length: 1480,
        has_failed: false,
        note: "The whole request, from the button to the receipt.",
    },
    Span {
        name: "Check the basket",
        service: 0,
        depth: 1,
        start: 20,
        length: 90,
        has_failed: false,
        note: "Three lines, all of them for sale today.",
    },
    Span {
        name: "Reserve the loaves",
        service: 1,
        depth: 1,
        start: 120,
        length: 410,
        has_failed: false,
        note: "Forty rye loaves held for ten minutes.",
    },
    Span {
        name: "Read the shelf",
        service: 1,
        depth: 2,
        start: 130,
        length: 120,
        has_failed: false,
        note: "One row read from the stock table.",
    },
    Span {
        name: "Lock the row",
        service: 1,
        depth: 2,
        start: 260,
        length: 250,
        has_failed: false,
        note: "Waited 210 ms behind another order.",
    },
    Span {
        name: "Take the payment",
        service: 2,
        depth: 1,
        start: 540,
        length: 780,
        has_failed: false,
        note: "Two attempts, the second one went through.",
    },
    Span {
        name: "First attempt",
        service: 2,
        depth: 2,
        start: 550,
        length: 300,
        has_failed: true,
        note: "The bank did not answer within 300 ms.",
    },
    Span {
        name: "Second attempt",
        service: 2,
        depth: 2,
        start: 870,
        length: 430,
        has_failed: false,
        note: "Accepted after 430 ms.",
    },
    Span {
        name: "Send the receipt",
        service: 3,
        depth: 1,
        start: 1330,
        length: 130,
        has_failed: false,
        note: "Queued, the customer does not wait for it.",
    },
    Span {
        name: "Draw the letter",
        service: 3,
        depth: 2,
        start: 1340,
        length: 80,
        has_failed: false,
        note: "One template, no picture.",
    },
];

const TOTAL_MS: u32 = 1500;

const MARKS: [u32; 4] = [0, 500, 1000, 1500];

fn row_look() -> Look {
    Look::new()
        .group("row")
        .grid()
        .h_9()
        .cursor_pointer()
        .grid_columns(&[Track::AtLeast(9.0, 2.0), Track::Fr(3.0)])
        .items_center()
        .gap_3()
        .px_3()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.inset_ring(px(2.0), theme().ring.opacity(0.4)))
        .when_data("lit", |look| look.bg(theme().foreground.opacity(0.05)))
}

fn fold_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_5()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .svg_look(|look| look.size_3p5().transition(Moves::MOVE, 150, Curve::Default))
}

fn block_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .my_auto()
        .h_3()
        .min_w_1()
        .rounded_xs()
}

fn has_inside(index: usize) -> bool {
    let next = SPANS.get(index + 1);
    next.is_some_and(|next| next.depth > SPANS[index].depth)
}

fn parent_of(index: usize) -> Option<usize> {
    let depth = SPANS[index].depth;
    let before = &SPANS[..index];
    before.iter().rposition(|span| span.depth < depth)
}

fn indent_style_of(index: usize) -> Look {
    let indent = SPANS[index].depth * 16;
    Look::new().pl(px(indent as f32))
}

fn service_color_of(service: usize) -> Hsla {
    let theme = theme();
    match service {
        0 => theme.series_1,
        1 => theme.series_2,
        2 => theme.series_3,
        _ => theme.series_4,
    }
}

fn block_style_of(index: usize) -> Look {
    let span = &SPANS[index];
    let left = f64::from(span.start) * 100.0 / f64::from(TOTAL_MS);
    let width = f64::from(span.length) * 100.0 / f64::from(TOTAL_MS);
    Look::new()
        .left(relative(left as f32 / 100.0))
        .w(relative(width as f32 / 100.0))
        .bg(service_color_of(span.service))
}

fn mark_style_of(mark: u32) -> Look {
    let left = f64::from(mark) * 100.0 / f64::from(TOTAL_MS);
    Look::new().left(relative(left as f32 / 100.0))
}

fn dot_style_of(service: usize) -> Look {
    Look::new().bg(service_color_of(service))
}

fn own_time_of(index: usize) -> u32 {
    let inside = (index + 1)..SPANS.len();
    let children = inside.filter(|child| parent_of(*child) == Some(index));
    let spent: u32 = children.map(|child| SPANS[child].length).sum();
    SPANS[index].length.saturating_sub(spent)
}

fn row_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

#[derive(Clone, Debug, PartialEq)]
struct Folds {
    closed: Vec<usize>,
    lit: usize,
}

impl Folds {
    fn is_open(&self, index: usize) -> bool {
        !self.closed.contains(&index)
    }

    fn is_shown(&self, index: usize) -> bool {
        let mut parent = parent_of(index);
        while let Some(current) = parent {
            if !self.is_open(current) {
                return false;
            }
            parent = parent_of(current);
        }
        true
    }

    fn rows(&self) -> Vec<usize> {
        let indexes = 0..SPANS.len();
        indexes.filter(|index| self.is_shown(*index)).collect()
    }

    fn toggle(&mut self, index: usize) {
        if !self.is_open(index) {
            self.closed.retain(|kept| *kept != index);
            return;
        }
        self.closed.push(index);
        if !self.is_shown(self.lit) {
            self.lit = index;
        }
    }

    fn press(&mut self, key: &str) -> bool {
        let rows = self.rows();
        let place = rows.iter().position(|row| *row == self.lit).unwrap_or(0);
        let is_folder = has_inside(self.lit);
        let is_open = self.is_open(self.lit);
        match key {
            "ArrowDown" => self.lit = rows[(place + 1).min(rows.len() - 1)],
            "ArrowUp" => self.lit = rows[place.saturating_sub(1)],
            "ArrowRight" if is_folder && !is_open => self.toggle(self.lit),
            "ArrowRight" if is_folder => self.lit = rows[place + 1],
            "ArrowLeft" if is_folder && is_open => self.toggle(self.lit),
            "ArrowLeft" => self.lit = parent_of(self.lit).unwrap_or(self.lit),
            "Home" => self.lit = rows[0],
            "End" => self.lit = rows[rows.len() - 1],
            _ => return false,
        }
        true
    }
}

fn tab_stop_of(is_stop: bool) -> i32 {
    if is_stop {
        return 0;
    }
    -1
}

struct SpanRow {
    key: Key,
    index: usize,
    base: Signal<String>,
    view: Signal<Folds>,
}

component!(SpanRow);

impl SpanRow {
    #[track_caller]
    pub fn new(base: Signal<String>, view: Signal<Folds>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            base,
            view,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for SpanRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index, base, view, ..
        } = self;

        let is_open = view.read().is_open(index);
        let toggle = {
            let index = index.clone();
            let view = view.clone();
            move |_: ClickEvent| {
                stop_propagation();
                view.write().toggle(index);
            }
        };
        html::tag()
            .look(row_look())
            .role(Role::TreeItem)
            .id(row_id_of(&base.peek(), index))
            .tabindex(tab_stop_of(view.read().lit == index))
            .aria_level(SPANS[index].depth + 1)
            .when(has_inside(index), |row| row.aria_expanded(is_open))
            .aria_selected(view.read().lit == index)
            .data("lit", present_if(view.read().lit == index).is_some())
            .data("lit=true", present_if(view.read().lit == index).is_some())
            .on_click({
                let index = index.clone();
                move |_| view.write().lit = index
            })
            .child(
                div()
                    .look(cn([
                        Look::new().flex().min_w_0().items_center().gap_1(),
                        indent_style_of(index),
                    ]))
                    .map(|parent| {
                        if has_inside(index) {
                            return parent.child(
                                html::tag()
                                    .look(fold_look())
                                    .data("aria-hidden", true)
                                    .on_click(toggle)
                                    .child(
                                        ChevronRightIcon::new()
                                            .look(Look::new().in_data("aria-expanded", |look| {
                                                look.rotate(90.0)
                                            })),
                                    ),
                            );
                        }
                        parent.child(div().look(Look::new().size_5().flex_shrink_0()))
                    })
                    .child(
                        div()
                            .look(Look::new().truncate().text_size(px(13.0)))
                            .child(SPANS[index].name),
                    )
                    .when(SPANS[index].has_failed, |parent| {
                        parent.child(
                            CircleAlertIcon::new().look(
                                Look::new()
                                    .text_color(theme().destructive_ink)
                                    .size_3p5()
                                    .flex_shrink_0(),
                            ),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        div()
                            .look(Look::new().relative().h_full().min_h_9().flex_1())
                            .child(div().look(cn([block_look(), block_style_of(index)]))),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w(rems(3.5))
                                    .flex_shrink_0()
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(ms_text_of(SPANS[index].length)),
                    ),
            )
    }
}

pub struct Trace01 {
    key: Key,
}

component!(Trace01);
ndekoui_gpui::default_new!(Trace01);

#[allow(dead_code)]
impl Trace01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trace01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let first = Folds {
            closed: vec![8],
            lit: 5,
        };
        let view = use_signal(window, cx, || first);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let press_key = {
            let base = base.clone();
            let view = view.clone();
            move |event: KeyDownEvent| {
                let is_handled = view.write().press(&html::key_of(&event).to_string());
                if is_handled {
                    prevent_default();
                    focus_on(&row_id_of(&base.peek(), view.peek().lit));
                }
            }
        };
        div()
            .look(cn([card_look(), Look::new().max_w(rems(56.0))]))
            .role(Role::Region)
            .aria_label("One order, step by step")
            .child(
                div()
                    .look(bar_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("POST /orders"),
                    )
                    .child(Badge::new().variant(BadgeVariant::Success).child("201"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child("1.48 s, illustrative"),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().flex_wrap().gap_3())
                            .role(Role::List)
                            .aria_label("Services")
                            .children((0..SERVICES.len()).map(|service| {
                                div()
                                    .id(service)
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(div().look(cn([
                                        Look::new().size_2().rounded_full(),
                                        dot_style_of(service),
                                    ])))
                                    .child(SERVICES[service])
                            })),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .grid()
                            .h_7()
                            .grid_columns(&[Track::AtLeast(9.0, 2.0), Track::Fr(3.0)])
                            .items_center()
                            .gap_3()
                            .px_3()
                            .text_size(px(11.0))
                            .tabular(),
                    )
                    .data("aria-hidden", true)
                    .child(div())
                    .child(div().look(Look::new().relative().mr_16().h_4()).children(
                        MARKS.into_iter().map(|mark| {
                            div()
                                .id(mark.to_string())
                                .look(cn([
                                    Look::new()
                                        .absolute()
                                        .translate_x(relative(-0.5))
                                        .whitespace_nowrap()
                                        .first(|look| look.translate_x(px(0.0)))
                                        .last(|look| look.translate_x(relative(-1.0)))
                                        .max_sm(|look| {
                                            look.not_first(|look| {
                                                look.not_last(|look| look.hidden())
                                            })
                                        }),
                                    mark_style_of(mark),
                                ]))
                                .child(ms_text_of(mark))
                        }),
                    )),
            )
            .child(
                html::tag()
                    .role(Role::Tree)
                    .aria_label("Spans")
                    .on_key_down(press_key)
                    .children(
                        view.read()
                            .rows()
                            .into_iter()
                            .map(|index| SpanRow::new(base, view).key(index).index(index)),
                    ),
            )
            .children([view.read().lit].into_iter().map(|index| {
                div()
                    .id(index)
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .flex_col()
                            .gap_3()
                            .p_4()
                            .transition(Moves::OPACITY, 150, Curve::Default)
                            .starting(|look| look.opacity(0.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(div().look(cn([
                                Look::new().size_2().rounded_full(),
                                dot_style_of(SPANS[index].service),
                            ])))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(SPANS[index].name),
                            )
                            .when(SPANS[index].has_failed, |parent| {
                                parent.child(
                                    Badge::new()
                                        .variant(BadgeVariant::Destructive)
                                        .child("Failed"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(SPANS[index].note),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(3).gap_3())
                            .child(
                                div()
                                    .child(div().look(fact_name_look()).child("Starts at"))
                                    .child(
                                        div()
                                            .look(fact_value_look())
                                            .child(ms_text_of(SPANS[index].start)),
                                    ),
                            )
                            .child(
                                div()
                                    .child(div().look(fact_name_look()).child("Takes"))
                                    .child(
                                        div()
                                            .look(fact_value_look())
                                            .child(ms_text_of(SPANS[index].length)),
                                    ),
                            )
                            .child(
                                div()
                                    .child(div().look(fact_name_look()).child("Of its own"))
                                    .child(
                                        div()
                                            .look(fact_value_look())
                                            .child(ms_text_of(own_time_of(index))),
                                    ),
                            ),
                    )
            }))
    }
}
