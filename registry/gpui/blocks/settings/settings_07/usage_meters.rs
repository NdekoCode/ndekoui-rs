use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chat_motion::Swap;

use super::data::{METERS, Meter, NEAR_LIMIT_SHARE, PlanId};
use super::session::Used;
use super::settings_frame::surface_look;

fn fill_look() -> Look {
    Look::new()
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE | Moves::COLORS, 500, Curve::OutStrong)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Calm,
    Near,
    Over,
}

impl Tone {
    fn key(self) -> &'static str {
        match self {
            Self::Calm => "calm",
            Self::Near => "near",
            Self::Over => "over",
        }
    }
}

fn fill_tone_of(tone: Tone) -> Look {
    match tone {
        Tone::Calm => Look::new().bg(theme().primary),
        Tone::Near => Look::new().bg(theme().warning),
        Tone::Over => Look::new().bg(theme().warning),
    }
}

fn note_tone_of(tone: Tone) -> Look {
    match tone {
        Tone::Calm => Look::new().text_color(theme().muted_foreground),
        Tone::Near => Look::new().text_color(theme().warning_foreground),
        Tone::Over => Look::new().text_color(theme().warning_foreground),
    }
}

fn tone_of(used: f64, included: f64) -> Tone {
    let share = used / included;
    if share > 1.0 {
        return Tone::Over;
    }
    if share >= NEAR_LIMIT_SHARE {
        return Tone::Near;
    }
    Tone::Calm
}

fn format_of(decimals: u8) -> NumberFormatOptions {
    NumberFormatOptions {
        minimum_fraction_digits: Some(decimals),
        maximum_fraction_digits: Some(decimals),
        ..NumberFormatOptions::new()
    }
}

fn quantity_of(value: f64, decimals: u8) -> String {
    let options = format_of(decimals);
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn note_of(meter: Meter, used: f64, included: f64, tone: Tone) -> String {
    if tone == Tone::Over {
        let extra = used - included;
        let over = quantity_of(extra, meter.decimals);
        return format!("{over} {} over the plan", meter.unit);
    }
    let remaining = included - used;
    let left = quantity_of(remaining, meter.decimals);
    if tone == Tone::Near {
        return format!("Near the limit: {left} {} left", meter.unit);
    }
    format!("{left} {} left", meter.unit)
}

fn fill_style_of(used: f64, included: f64) -> Look {
    let ratio = used / included;
    let share = ratio.min(1.0);
    Look::new().scale_x(share as f32)
}

struct MeterRow {
    key: Key,
    meter: Meter,
    used: f64,
    included: f64,
}

component!(MeterRow);

impl MeterRow {
    #[track_caller]
    pub fn new(meter: Meter) -> Self {
        Self {
            key: Key::here(),
            meter,
            used: 0.0,
            included: 0.0,
        }
    }

    pub fn used(mut self, used: f64) -> Self {
        self.used = used;
        self
    }

    pub fn included(mut self, included: f64) -> Self {
        self.included = included;
        self
    }
}

impl RenderOnce for MeterRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            meter,
            used,
            included,
            ..
        } = self;

        let tone = tone_of(used, included);
        let note = note_of(meter, used, included, tone);
        let included_text = quantity_of(included, 0);
        let used_text = quantity_of(used, meter.decimals);
        let value_now = used.min(included);
        let unit = meter.unit;
        let fill_style = fill_style_of(used, included);
        let own_fill_look = cn([fill_look(), fill_tone_of(tone)]);
        let note_look = cn([
            Look::new()
                .flex()
                .text_xs()
                .line_height(rems(1.0))
                .tabular(),
            note_tone_of(tone),
        ]);
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .justify_between()
                            .gap_x_3(),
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
                            .child(
                                MotionNumber::new()
                                    .value(used)
                                    .format(format_of(meter.decimals)),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(format!(" of {included_text} {unit}")),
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
                    .aria_max_numeric_value(included)
                    .aria_numeric_value(value_now)
                    .aria_value(format!("{used_text} of {included_text} {unit}"))
                    .child(div().look(cn([fill_style, own_fill_look]))),
            )
            .child(
                div().look(note_look).child(
                    Swap::new()
                        .swap_key(tone.key())
                        .content(move || note.clone()),
                ),
            )
    }
}

pub struct UsageMeters {
    key: Key,
    plan_id: PlanId,
    used: Used,
}

component!(UsageMeters);

#[allow(dead_code)]
impl UsageMeters {
    #[track_caller]
    pub fn new(plan_id: PlanId, used: Used) -> Self {
        Self {
            key: Key::here(),
            plan_id,
            used,
        }
    }
}

impl RenderOnce for UsageMeters {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { plan_id, used, .. } = self;

        let own_surface_look = cn([
            surface_look(),
            Look::new()
                .flex()
                .flex_col()
                .gap_5()
                .p_4()
                .at_container(px(576.0), |look| look.p_5()),
        ]);
        div()
            .look(own_surface_look)
            .role(Role::List)
            .children(METERS.iter().map(|meter| {
                MeterRow::new(*meter)
                    .key(meter.label)
                    .used(used.of(meter.id))
                    .included(meter.included.of(plan_id))
            }))
    }
}
