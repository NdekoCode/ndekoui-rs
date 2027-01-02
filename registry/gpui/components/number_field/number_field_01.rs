use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{PlusIcon, ReceiptIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;
use crate::components::ui::number_field::{
    Currency, NumberField, NumberFormatOptions, NumberStyle,
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w(rems(42.0))
        .rounded(theme().radius_2xl)
        .p_1()
}

fn sheet_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn line_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(2)
        .items_end()
        .gap_2()
        .sm(|look| {
            look.grid_columns(&[
                Track::Fr(1.0),
                Track::Rem(7.5),
                Track::Rem(8.5),
                Track::Rem(5.5),
                Track::Auto,
            ])
        })
}

const TAX: f64 = 0.2;

#[derive(Clone, Debug, PartialEq)]
struct Line {
    id: u32,
    label: String,
    hours: f64,
    rate: f64,
}

fn line_of(id: u32, label: &str, hours: f64, rate: f64) -> Line {
    Line {
        id,
        label: label.to_string(),
        hours,
        rate,
    }
}

fn first_lines() -> Vec<Line> {
    vec![
        line_of(1, "Survey of the roof", 3.5, 80.0),
        line_of(2, "Gutter repair", 6.0, 65.0),
    ]
}

fn next_line_of(lines: &[Line]) -> Line {
    let highest = lines.iter().map(|line| line.id).max();
    let id = highest.unwrap_or_default() + 1;
    line_of(id, "", 1.0, 65.0)
}

fn price_format() -> NumberFormatOptions {
    NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        maximum_fraction_digits: Some(0),
        ..NumberFormatOptions::new()
    }
}

fn money_of(amount: f64) -> String {
    format!("${amount:.2}")
}

fn subtotal_of(lines: &[Line]) -> f64 {
    lines
        .iter()
        .map(|line| line.hours * line.rate)
        .fold(0.0, |total, amount| total + amount)
}

fn edit(lines: &mut [Line], id: u32, change: impl FnOnce(&mut Line)) {
    let found = lines.iter_mut().find(|line| line.id == id);
    if let Some(line) = found {
        change(line);
    }
}

pub struct NumberField01 {
    key: Key,
}

component!(NumberField01);
ndekoui_gpui::default_new!(NumberField01);

#[allow(dead_code)]
impl NumberField01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NumberField01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let lines = use_signal(window, cx, first_lines);
        let subtotal = subtotal_of(&lines.read());
        let tax = subtotal * TAX;
        let is_empty = lines.read().is_empty();
        let add = {
            let lines = lines.clone();
            move |_: ClickEvent| {
                let line = next_line_of(&lines.read());
                lines.write().push(line);
            }
        };
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Quote")
            .child(
                div()
                    .look(sheet_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Quote for 12 Harrow Lane"),
                    )
                    .when(is_empty, |parent| {
                        parent.child(
                            EmptyState::new()
                                .title("This quote has no line")
                                .description("Add the first task to see a total.")
                                .icon(ReceiptIcon::new().into_any_element()),
                        )
                    })
                    .children(lines.cloned().into_iter().map(|line| {
                        div()
                            .id(line.id.to_string())
                            .look(line_look())
                            .child(
                                Input::new()
                                    .look(Look::new().max_sm(|look| look.col_span(2)))
                                    .aria_label("Task")
                                    .placeholder("Name the task")
                                    .value(line.label.clone())
                                    .on_value_change({
                                        let line = line.clone();
                                        let lines = lines.clone();
                                        move |next: String| {
                                            edit(&mut lines.write(), line.id, |line| {
                                                line.label = next
                                            });
                                        }
                                    }),
                            )
                            .child(
                                NumberField::new()
                                    .label("Hours")
                                    .value(line.hours)
                                    .min(0.0)
                                    .max(200.0)
                                    .step(0.5)
                                    .on_value_change({
                                        let line = line.clone();
                                        let lines = lines.clone();
                                        move |next: Option<f64>| {
                                            let hours = next.unwrap_or_default();
                                            edit(&mut lines.write(), line.id, |line| {
                                                line.hours = hours
                                            });
                                        }
                                    }),
                            )
                            .child(
                                NumberField::new()
                                    .label("Rate")
                                    .value(line.rate)
                                    .min(0.0)
                                    .max(500.0)
                                    .step(5.0)
                                    .format(price_format())
                                    .on_value_change({
                                        let line = line.clone();
                                        let lines = lines.clone();
                                        move |next: Option<f64>| {
                                            let rate = next.unwrap_or_default();
                                            edit(&mut lines.write(), line.id, |line| {
                                                line.rate = rate
                                            });
                                        }
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .h_8()
                                            .items_center()
                                            .text_size(px(13.0))
                                            .tabular()
                                            .sm(|look| look.justify_end()),
                                    )
                                    .child(money_of(line.hours * line.rate)),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().ml_auto())
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label(format!("Remove the line {}", line.label))
                                    .on_click({
                                        let lines = lines.clone();
                                        move |_| lines.write().retain(|listed| listed.id != line.id)
                                    })
                                    .child(XIcon::new()),
                            )
                    }))
                    .child(
                        Button::new()
                            .look(Look::new().w_fit())
                            .variant(ButtonVariant::Outline)
                            .on_click(add)
                            .child(PlusIcon::new())
                            .child("Add a line"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .ml_auto()
                            .grid()
                            .w_full()
                            .min_w_0()
                            .max_w(rems(15.0))
                            .grid_cols(2)
                            .gap_y_1()
                            .px_4()
                            .py_3()
                            .text_size(px(13.0))
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Subtotal"),
                    )
                    .child(
                        div()
                            .look(Look::new().text_right())
                            .child(money_of(subtotal)),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Tax, 20%"),
                    )
                    .child(div().look(Look::new().text_right()).child(money_of(tax)))
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child("Total"),
                    )
                    .child(
                        div()
                            .look(Look::new().text_right().font_weight(FontWeight::MEDIUM))
                            .child(money_of(subtotal + tax)),
                    ),
            )
    }
}
