use gpui::Role;
use ndekoui_gpui::motion::use_layout_slide;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{MODELS, Model, PeriodId};

const USD: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

const PERCENT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn percent_text_of(share: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &PERCENT);
    let Ok(format) = format else {
        return share.to_string();
    };
    format.format(share)
}

fn share_of(usd: f64, total: f64) -> f64 {
    let base = total.max(0.01);
    let share = usd / base;
    share * 100.0
}

fn usd_at(spends: &[f64], slot: usize) -> f64 {
    let Some(usd) = spends.get(slot) else {
        return 0.0;
    };
    *usd
}

fn segment_style_of(model: &Model, spends: &[f64], slot: usize) -> Look {
    let usd = usd_at(spends, slot);
    let color = series_color_of(model.series);
    Look::new().flex_grow(usd as f32).bg(color)
}

fn dot_style_of(model: &Model) -> Look {
    let color = series_color_of(model.series);
    Look::new().bg(color)
}

fn spoken_part_of(model: &Model, usd: f64, total: f64) -> String {
    let share = share_of(usd, total);
    let percent = percent_text_of(share);
    format!("{} {percent}%", model.name)
}

fn spoken_bar_of(spends: &[f64], total: f64) -> String {
    let pairs = MODELS.iter().zip(spends);
    let parts = pairs.map(|(model, usd)| spoken_part_of(model, *usd, total));
    let parts: Vec<String> = parts.collect();
    let joined = parts.join(", ");
    format!("Spend by model: {joined}")
}

struct StackedBar {
    key: Key,
    spends: Vec<f64>,
    total: f64,
    period: PeriodId,
}

component!(StackedBar);

impl StackedBar {
    #[track_caller]
    pub fn new(spends: Vec<f64>, period: PeriodId) -> Self {
        Self {
            key: Key::here(),
            spends,
            total: 0.0,
            period,
        }
    }

    pub fn total(mut self, total: f64) -> Self {
        self.total = total;
        self
    }
}

impl RenderOnce for StackedBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            spends,
            total,
            period,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let slide = use_layout_slide(window, cx);
        let spring = spring_of(should_reduce_motion());
        slide.follow(period.value(), &spring, should_reduce_motion());
        let label = spoken_bar_of(&spends, total);

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .flex()
                    .h_2p5()
                    .gap_0p5()
                    .overflow_hidden()
                    .rounded_full(),
            )
            .role(Role::Image)
            .aria_label(label)
            .children(MODELS.iter().enumerate().map(|(slot, model)| {
                div().id(slot).look(cn([
                    segment_style_of(model, &spends, slot),
                    Look::new().h_full().min_w_0().flex_basis(px(0.0)),
                ]))
            }))
    }
}

struct ModelRow {
    key: Key,
    model: &'static Model,
    usd: f64,
    total: f64,
}

component!(ModelRow);

impl ModelRow {
    #[track_caller]
    pub fn new(model: &'static Model) -> Self {
        Self {
            key: Key::here(),
            model,
            usd: 0.0,
            total: 0.0,
        }
    }

    pub fn usd(mut self, usd: f64) -> Self {
        self.usd = usd;
        self
    }

    pub fn total(mut self, total: f64) -> Self {
        self.total = total;
        self
    }
}

impl RenderOnce for ModelRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            model, usd, total, ..
        } = self;

        let share = share_of(usd, total);

        div()
            .look(
                Look::new()
                    .flex()
                    .h_8()
                    .items_center()
                    .gap_2()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(cn([
                        dot_style_of(model),
                        Look::new().size_2().flex_shrink_0().rounded_full(),
                    ]))
                    .data("aria-hidden", true),
            )
            .child(BrandTile::new().brand(model.brand).size(BrandTileSize::Sm))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(model.name),
            )
            .child(
                MotionNumber::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_10()
                            .justify_end()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .value(share)
                    .format(PERCENT)
                    .suffix("%"),
            )
            .child(
                MotionNumber::new()
                    .look(Look::new().w_16().justify_end())
                    .value(usd)
                    .format(USD),
            )
    }
}

pub struct SpendByModel {
    key: Key,
    period: PeriodId,
    total: f64,
    spends: Vec<f64>,
}

component!(SpendByModel);

#[allow(dead_code)]
impl SpendByModel {
    #[track_caller]
    pub fn new(period: PeriodId, spends: Vec<f64>) -> Self {
        Self {
            key: Key::here(),
            period,
            total: 0.0,
            spends,
        }
    }

    pub fn total(mut self, total: f64) -> Self {
        self.total = total;
        self
    }
}

impl RenderOnce for SpendByModel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            period,
            total,
            spends,
            ..
        } = self;

        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Spend by model")
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Spend by model"),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative"),
                    ),
            )
            .child(
                MotionNumber::new()
                    .look(
                        Look::new()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .value(total)
                    .format(USD),
            )
            .child(StackedBar::new(spends.clone(), period).total(total))
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(MODELS.iter().enumerate().map(|(slot, model)| {
                        ModelRow::new(model)
                            .key(slot)
                            .usd(usd_at(&spends, slot))
                            .total(total)
                    })),
            )
    }
}
