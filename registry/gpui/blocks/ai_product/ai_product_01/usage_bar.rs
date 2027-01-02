use gpui::{Hsla, Role};
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{ByModel, MODELS, PeriodId, share_of};

const GROW_MS: u64 = 700;

const STAGGER_MS: u64 = 70;

#[derive(Clone, Copy, PartialEq)]
struct Layer {
    name: &'static str,
    color: Hsla,
    share: f64,
    delay_ms: u64,
}

fn layers_of(by_model: &ByModel, limit: u32) -> Vec<Layer> {
    let mut layers = Vec::new();
    let mut running = 0_u32;
    for (index, model) in MODELS.iter().enumerate() {
        running += by_model[index];
        let layer = Layer {
            name: model.name,
            color: series_color_of(model.series),
            share: share_of(f64::from(running), f64::from(limit)),
            delay_ms: index as u64 * STAGGER_MS,
        };
        layers.push(layer);
    }
    layers.reverse();
    layers
}

fn grows_of(has_changed: bool, should_reduce_motion: bool) -> bool {
    if should_reduce_motion {
        return false;
    }
    has_changed
}

fn credits_text(value: u32) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(f64::from(value))
}

/// The width comes from nothing when the period has just changed.
fn growing_of(fill: Look, grows: bool, delay_ms: u64) -> Look {
    if !grows {
        return fill;
    }
    fill.transition(Moves::SIZE, GROW_MS, Curve::OutStrong)
        .transition_delay(delay_ms)
        .starting(|look| look.w(relative(0.0)))
}

struct LayerFill {
    key: Key,
    layer: Layer,
    grows: bool,
}

component!(LayerFill);

impl LayerFill {
    #[track_caller]
    pub fn new(layer: Layer) -> Self {
        Self {
            key: Key::here(),
            layer,
            grows: false,
        }
    }

    pub fn grows(mut self, grows: bool) -> Self {
        self.grows = grows;
        self
    }
}

impl RenderOnce for LayerFill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { layer, grows, .. } = self;

        let share = layer.share as f32;
        let fill = Look::new()
            .bg(layer.color)
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(relative(share));
        div().look(growing_of(fill, grows, layer.delay_ms))
    }
}

pub struct UsageBar {
    key: Key,
    period_id: PeriodId,
    limit: u32,
    used: u32,
    by_model: ByModel,
    has_changed: bool,
}

component!(UsageBar);

#[allow(dead_code)]
impl UsageBar {
    #[track_caller]
    pub fn new(period_id: PeriodId, by_model: ByModel) -> Self {
        Self {
            key: Key::here(),
            period_id,
            limit: 0,
            used: 0,
            by_model,
            has_changed: false,
        }
    }

    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = limit;
        self
    }

    pub fn used(mut self, used: u32) -> Self {
        self.used = used;
        self
    }

    pub fn has_changed(mut self, has_changed: bool) -> Self {
        self.has_changed = has_changed;
        self
    }
}

impl RenderOnce for UsageBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            period_id,
            limit,
            used,
            by_model,
            has_changed,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let layers = layers_of(&by_model, limit);
        let grows = grows_of(has_changed, should_reduce_motion());
        let used_text = credits_text(used);
        let limit_text = credits_text(limit);
        let label = format!("{used_text} of {limit_text} credits used");
        let period_key = period_id.key();
        div()
            .look(Look::new().relative().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_baseline()
                            .justify_end()
                            .gap_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Limit")
                    .child(
                        MotionNumber::new()
                            .look(Look::new().text_color(theme().foreground))
                            .value(f64::from(limit)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.06))
                                    .relative()
                                    .h_3()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .role(Role::Image)
                            .aria_label(label)
                            .children(layers.into_iter().map(|layer| {
                                LayerFill::new(layer)
                                    .key(format!("{period_key}-{}", layer.name))
                                    .grows(grows)
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.4))
                                    .absolute()
                                    .right_0()
                                    .top_neg_1()
                                    .bottom_neg_1()
                                    .w_px(),
                            )
                            .data("aria-hidden", true),
                    ),
            )
    }
}

fn dot_style_of(series: SeriesSlot) -> Look {
    let color = series_color_of(series);
    Look::new().bg(color)
}

pub struct ModelLegend {
    key: Key,
    by_model: ByModel,
}

component!(ModelLegend);

#[allow(dead_code)]
impl ModelLegend {
    #[track_caller]
    pub fn new(by_model: ByModel) -> Self {
        Self {
            key: Key::here(),
            by_model,
        }
    }
}

impl RenderOnce for ModelLegend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { by_model, .. } = self;

        div()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(2)
                    .gap_x_4()
                    .gap_y_2()
                    .at_container(px(576.0), |look| look.grid_cols(4)),
            )
            .role(Role::List)
            .children(MODELS.into_iter().enumerate().map(|(index, model)| {
                div()
                    .id(model.name)
                    .look(Look::new().flex().min_w_0().items_center().gap_2())
                    .child(
                        div()
                            .look(cn([
                                dot_style_of(model.series),
                                Look::new().size_2().flex_shrink_0().rounded_full(),
                            ]))
                            .data("aria-hidden", true),
                    )
                    .child(BrandTile::new().brand(model.brand).size(BrandTileSize::Sm))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0)),
                            )
                            .child(model.name),
                    )
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .value(f64::from(by_model[index])),
                    )
            }))
    }
}
