use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

use super::billing_model::{
    MeterTone, fill_of, format_money, format_quantity, overage_cost_of, overage_of, tone_of,
};
use super::data::{METERS, Meter};

fn fill_look() -> Look {
    Look::new().block().h_full().origin(0.0, 0.5).rounded_full()
}

fn fill_tone_of(tone: MeterTone) -> Look {
    match tone {
        MeterTone::Calm => Look::new().bg(theme().primary),
        MeterTone::Near => Look::new().bg(theme().warning),
        MeterTone::Over => Look::new().bg(theme().warning),
    }
}

fn note_tone_of(tone: MeterTone) -> Look {
    match tone {
        MeterTone::Calm => Look::new().text_color(theme().muted_foreground),
        MeterTone::Near => Look::new().text_color(theme().warning_foreground),
        MeterTone::Over => Look::new().text_color(theme().warning_foreground),
    }
}

fn note_of(meter: &Meter, tone: MeterTone) -> String {
    if tone == MeterTone::Over {
        let overage = overage_of(meter);
        let extra = format_quantity(overage, meter.decimals);
        if meter.overage_price.is_none() {
            return format!("{extra} {} over the plan", meter.unit);
        }
        let overage_cost = overage_cost_of(meter);
        let cost = format_money(overage_cost);
        return format!("{extra} {} over the plan, {cost} on demand", meter.unit);
    }
    let left = meter.included - meter.used;
    let left_text = format_quantity(left, meter.decimals);
    format!("{left_text} {} left", meter.unit)
}

fn meter_row_of(meter: &Meter) -> Roots {
    let tone = tone_of(meter);
    let fill = fill_of(meter);
    let used = format_quantity(meter.used, meter.decimals);
    let included = format_quantity(meter.included, 0);
    let note = note_of(meter, tone);
    let value_now = meter.used.min(meter.included);
    let fill_style = Look::new().scale_x(fill as f32);
    let own_fill_look = cn([fill_look(), fill_tone_of(tone)]);
    let note_look = cn([
        Look::new().text_xs().line_height(rems(1.0)).tabular(),
        note_tone_of(tone),
    ]);
    let value_text = format!("{used} of {included} {}", meter.unit);
    let value_max = number_text(meter.included);
    let value_now_text = number_text(value_now);
    Roots::new()
        .child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .gap_3(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(meter.label),
                )
                .child(
                    html::inline()
                        .look(Look::new().text_size(px(13.0)).tabular())
                        .child(format!("{used} "))
                        .child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child(format!("of {included} {}", meter.unit)),
                        ),
                ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .h_1p5()
                        .overflow_hidden()
                        .rounded_full(),
                )
                .role(Role::Meter)
                .aria_label(meter.label)
                .aria_min_numeric_value(0f64)
                .aria_max_numeric_value(html::number(&value_max))
                .aria_numeric_value(html::number(&value_now_text))
                .aria_value(value_text)
                .child(div().look(cn([fill_style, own_fill_look]))),
        )
        .child(div().look(note_look).child(note))
}

pub struct UsageMeters {
    key: Key,
}

component!(UsageMeters);
ndekoui_gpui::default_new!(UsageMeters);

#[allow(dead_code)]
impl UsageMeters {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UsageMeters {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_5())
            .role(Role::List)
            .children(METERS.iter().map(|meter| {
                div()
                    .id(meter.label)
                    .look(Look::new().flex().flex_col().gap_2())
                    .children(meter_row_of(meter))
            }))
    }
}
