use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::parts::panel::PanelCard;

const TOKENS_PER_MILLION: f64 = 1_000_000.0;

fn figure_look() -> Look {
    Look::new().text_right().tabular()
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

#[derive(Clone)]
struct Model {
    name: &'static str,
    good_at: &'static str,
    context: u32,
    input_price: f64,
    output_price: f64,
    first_word_ms: u32,
}

static MODELS: [Model; 5] = [
    Model {
        name: "Alder Large",
        good_at: "Long reasoning",
        context: 200_000,
        input_price: 4.0,
        output_price: 16.0,
        first_word_ms: 820,
    },
    Model {
        name: "Alder Small",
        good_at: "Everyday replies",
        context: 128_000,
        input_price: 0.6,
        output_price: 2.4,
        first_word_ms: 310,
    },
    Model {
        name: "Birch Mini",
        good_at: "Labels and routing",
        context: 32_000,
        input_price: 0.1,
        output_price: 0.4,
        first_word_ms: 140,
    },
    Model {
        name: "Cedar Pro",
        good_at: "Code and tables",
        context: 400_000,
        input_price: 2.5,
        output_price: 10.0,
        first_word_ms: 560,
    },
    Model {
        name: "Willow Open",
        good_at: "Runs on your servers",
        context: 64_000,
        input_price: 0.3,
        output_price: 0.9,
        first_word_ms: 450,
    },
];

#[derive(Clone, Copy, PartialEq)]
struct Load {
    input: f64,
    output: f64,
    requests: f64,
}

const START_LOAD: Load = Load {
    input: 6_000.0,
    output: 800.0,
    requests: 20_000.0,
};

#[derive(Clone, Copy)]
struct Dial {
    label: &'static str,
    unit: &'static str,
    min: f64,
    max: f64,
    step: f64,
    value_of: fn(&Load) -> f64,
    write: fn(&mut Load, f64),
}

const DIALS: [Dial; 3] = [
    Dial {
        label: "Tokens sent",
        unit: "per request",
        min: 1_000.0,
        max: 80_000.0,
        step: 1_000.0,
        value_of: |load| load.input,
        write: |load, value| load.input = value,
    },
    Dial {
        label: "Tokens written",
        unit: "per request",
        min: 100.0,
        max: 4_000.0,
        step: 100.0,
        value_of: |load| load.output,
        write: |load, value| load.output = value,
    },
    Dial {
        label: "Requests",
        unit: "per month",
        min: 1_000.0,
        max: 100_000.0,
        step: 1_000.0,
        value_of: |load| load.requests,
        write: |load, value| load.requests = value,
    },
];

fn monthly_cost_of(model: &Model, load: Load) -> f64 {
    let input_cost = load.input * model.input_price;
    let output_cost = load.output * model.output_price;
    let request_cost = (input_cost + output_cost) / TOKENS_PER_MILLION;
    request_cost * load.requests
}

fn fits(model: &Model, load: Load) -> bool {
    let needed = load.input + load.output;
    needed <= f64::from(model.context)
}

fn ranked_models(load: Load, only_fitting: bool) -> Vec<&'static Model> {
    let mut models: Vec<&'static Model> = MODELS.iter().collect();
    if only_fitting {
        models.retain(|model| fits(model, load));
    }
    models.sort_by(|left, right| {
        let left_cost = monthly_cost_of(left, load);
        let right_cost = monthly_cost_of(right, load);
        left_cost.total_cmp(&right_cost)
    });
    models
}

fn cheapest_name_of(load: Load) -> Option<&'static str> {
    let fitting = ranked_models(load, true);
    let cheapest = fitting.first()?;
    Some(cheapest.name)
}

fn share_of(model: &Model, load: Load) -> f64 {
    let mut highest = 0.0_f64;
    for candidate in MODELS.iter() {
        highest = highest.max(monthly_cost_of(candidate, load));
    }
    monthly_cost_of(model, load) / highest
}

fn grouped(value: f64) -> String {
    let digits = format!("{value:.0}");
    let count = digits.len();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        let left = count - index;
        let is_group_start = left.is_multiple_of(3);
        let needs_comma = is_group_start && index > 0;
        if needs_comma {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn cost_label_of(cost: f64) -> String {
    let amount = grouped(cost);
    format!("${amount}")
}

fn price_label_of(price: f64) -> String {
    format!("${price:.2}")
}

fn context_label_of(context: u32) -> String {
    let thousands = context / 1_000;
    format!("{thousands}k")
}

fn row_look_of(is_fitting: bool) -> Look {
    if is_fitting {
        return Look::new();
    }
    Look::new().text_color(theme().muted_foreground)
}

fn bar_style_of(share: f64) -> Look {
    Look::new().scale_x(share as f32).scale_y(1.0)
}

fn summary_of(load: Load) -> String {
    let fitting = ranked_models(load, true);
    let count = count_of(fitting.len(), "model", None);
    format!("{count} can hold a request of this size")
}

struct ModelRow {
    key: Key,
    name: &'static str,
    load: Load,
}

component!(ModelRow);

impl ModelRow {
    #[track_caller]
    pub fn new(load: Load) -> Self {
        Self {
            key: Key::here(),
            name: "",
            load,
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for ModelRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, load, .. } = self;

        let found = MODELS.iter().find(|model| model.name == name);
        let Some(model) = found else {
            return Empty.into_any_element();
        };
        let is_fitting = fits(model, load);
        let is_cheapest = cheapest_name_of(load) == Some(name);
        let cost = monthly_cost_of(model, load);
        let share = share_of(model, load);
        TableRow::new()
            .look(cn([
                Look::new().transition(Moves::COLORS, 200, Curve::Default),
                row_look_of(is_fitting),
            ]))
            .child(
                TableCell::new()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_2()
                                    .gap_y_1(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .font_weight(FontWeight::MEDIUM)
                                            .whitespace_nowrap(),
                                    )
                                    .child(model.name),
                            )
                            .when(is_cheapest, |parent| {
                                parent.child(
                                    Badge::new()
                                        .variant(BadgeVariant::Success)
                                        .child("Cheapest that fits"),
                                )
                            })
                            .when(!is_fitting, |parent| {
                                parent.child(
                                    Badge::new()
                                        .variant(BadgeVariant::Warning)
                                        .child("Request too long"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(model.good_at),
                    ),
            )
            .child(
                TableCell::new()
                    .look(figure_look())
                    .child(context_label_of(model.context)),
            )
            .child(
                TableCell::new()
                    .look(figure_look())
                    .child(price_label_of(model.input_price)),
            )
            .child(
                TableCell::new()
                    .look(figure_look())
                    .child(price_label_of(model.output_price)),
            )
            .child(
                TableCell::new()
                    .look(figure_look())
                    .child(format!("{} ms", model.first_word_ms)),
            )
            .child(
                TableCell::new()
                    .look(Look::new().min_w_32().text_right())
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM).tabular())
                            .child(cost_label_of(cost)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .mt_1p5()
                                    .w_full()
                                    .h_1()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true)
                            .child(div().look(cn([bar_look(), bar_style_of(share)]))),
                    ),
            )
            .into_any_element()
    }
}

pub struct AiStudio02 {
    key: Key,
}

component!(AiStudio02);
ndekoui_gpui::default_new!(AiStudio02);

#[allow(dead_code)]
impl AiStudio02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let load = use_signal(window, cx, || START_LOAD);
        let only_fitting = use_signal(window, cx, || false);
        let current = load();
        let rows = ranked_models(current, only_fitting());

        PanelCard::new()
            .look(Look::new().max_w(rems(56.0)))
            .title("Compare models")
            .hint("Set the size of your traffic, the monthly cost follows.")
            .note("Illustrative prices for fictional models, in dollars per million tokens.")
            .action(
                Label::new()
                    .look(Look::new().font_weight(FontWeight::NORMAL))
                    .child(
                        Switch::new()
                            .checked(only_fitting())
                            .on_checked_change(move |next: bool| only_fitting.set(next)),
                    )
                    .child("Only models that fit")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_5().sm(|look| look.grid_cols(3)))
                    .children(DIALS.iter().map(|dial| {
                        div()
                            .id(dial.label)
                            .look(Look::new().flex().flex_col().gap_2p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_baseline()
                                            .justify_between()
                                            .gap_2()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        html::inline().child(format!("{} ", dial.label)).child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(dial.unit),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(grouped((dial.value_of)(&current))),
                                    ),
                            )
                            .child(
                                Slider::new()
                                    .value(vec![(dial.value_of)(&current)])
                                    .min(dial.min)
                                    .max(dial.max)
                                    .step(dial.step)
                                    .thumb_labels(vec![dial.label.to_string()])
                                    .on_value_change({
                                        let load = load.clone();
                                        move |next: Vec<f64>| {
                                            (dial.write)(&mut load.write(), next[0])
                                        }
                                    }),
                            )
                    })),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .overflow_x_scroll()
                            .focus_visible(|look| {
                                look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset()
                            })
                            .descendants("div", |look| look.overflow_visible()),
                    )
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label("Models")
                    .child(
                        Table::new()
                            .child(
                                TableHeader::new().child(
                                    TableRow::new()
                                        .child(TableHead::new().child("Model"))
                                        .child(
                                            TableHead::new()
                                                .look(Look::new().text_right())
                                                .child("Context"),
                                        )
                                        .child(
                                            TableHead::new()
                                                .look(Look::new().text_right())
                                                .child("Sent"),
                                        )
                                        .child(
                                            TableHead::new()
                                                .look(Look::new().text_right())
                                                .child("Written"),
                                        )
                                        .child(
                                            TableHead::new()
                                                .look(Look::new().text_right())
                                                .child("First word"),
                                        )
                                        .child(
                                            TableHead::new()
                                                .look(Look::new().text_right())
                                                .child("Cost a month"),
                                        ),
                                ),
                            )
                            .child(TableBody::new().children(rows.into_iter().map(|model| {
                                ModelRow::new(current).key(model.name).name(model.name)
                            }))),
                    ),
            )
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)))
                    .child(summary_of(current)),
            )
    }
}
