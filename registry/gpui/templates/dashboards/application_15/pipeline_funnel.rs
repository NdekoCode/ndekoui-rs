use gpui::Role;
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::core::motion_number::MotionNumber;

use super::data::STAGES;
use super::morph_path::morph_path;

const VIEW_WIDTH: f64 = 1000.0;

const ROW_HEIGHT: f64 = 40.0;

const ROW_GAP: f64 = 4.0;

const MIN_SHARE: f64 = 0.12;

const NECK: f64 = 0.86;

const STAGE_COUNT: usize = STAGES.len();

const FUNNEL_HEIGHT: f64 = ROW_HEIGHT * STAGE_COUNT as f64;

const ROW_FILL: [fn() -> Look; STAGE_COUNT] = [
    || Look::new().fill(theme().primary.opacity(0.9)),
    || Look::new().fill(theme().primary.opacity(0.75)),
    || Look::new().fill(theme().primary.opacity(0.6)),
    || Look::new().fill(theme().primary.opacity(0.45)),
    || Look::new().fill(theme().success.opacity(0.8)),
];

fn rate_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .hidden()
        .w_9()
        .text_right()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .at_container_named("page", px(448.0), |look| look.block())
}

fn share_of(count: u32, first: u32) -> f64 {
    if first == 0 {
        return MIN_SHARE;
    }
    let share = f64::from(count) / f64::from(first);
    share.max(MIN_SHARE)
}

fn shares_of(counts: &[u32; STAGE_COUNT]) -> Vec<f64> {
    let first = counts[0];
    let shares = counts.iter().map(|count| share_of(*count, first));
    shares.collect()
}

fn bottom_share_of(index: usize, shares: &[f64]) -> f64 {
    let next = shares.get(index + 1);
    let Some(next) = next else {
        return shares[index] * NECK;
    };
    *next
}

fn row_path_of(index: usize, shares: &[f64]) -> String {
    let half = VIEW_WIDTH / 2.0;
    let top_half = shares[index] * half;
    let bottom_half = bottom_share_of(index, shares) * half;
    let position = index as f64;
    let top = position * ROW_HEIGHT + ROW_GAP / 2.0;
    let bottom = (position + 1.0) * ROW_HEIGHT - ROW_GAP / 2.0;
    let top_left = half - top_half;
    let top_right = half + top_half;
    let bottom_left = half - bottom_half;
    let bottom_right = half + bottom_half;
    format!(
        "M{top_left} {top} L{top_right} {top} L{bottom_right} {bottom} L{bottom_left} {bottom} Z"
    )
}

fn move_on_of(count: u32, before: u32) -> f64 {
    if before == 0 {
        return 0.0;
    }
    let ratio = f64::from(count) / f64::from(before);
    let percent = ratio * 100.0;
    percent.round()
}

fn before_of(counts: &[u32; STAGE_COUNT], index: usize) -> u32 {
    let Some(previous) = index.checked_sub(1) else {
        return 0;
    };
    counts[previous]
}

fn rate_at(counts: &[u32; STAGE_COUNT], index: usize) -> f64 {
    let before = before_of(counts, index);
    move_on_of(counts[index], before)
}

fn rates_of(counts: &[u32; STAGE_COUNT]) -> Vec<f64> {
    let rates = (0..STAGE_COUNT).map(|index| rate_at(counts, index));
    rates.collect()
}

fn rate_look_of(has_share: bool) -> Look {
    if has_share {
        return rate_look();
    }
    cn([rate_look(), Look::new().invisible()])
}

pub struct PipelineFunnel {
    key: Key,
    counts: [u32; STAGE_COUNT],
}

component!(PipelineFunnel);

#[allow(dead_code)]
impl PipelineFunnel {
    #[track_caller]
    pub fn new(counts: [u32; STAGE_COUNT]) -> Self {
        Self {
            key: Key::here(),
            counts,
        }
    }
}

impl RenderOnce for PipelineFunnel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { counts, .. } = self;

        let shares = shares_of(&counts);
        let rates = rates_of(&counts);
        let view_box = format!("0 0 {VIEW_WIDTH} {FUNNEL_HEIGHT}");
        let height_style = Look::new().h(px(FUNNEL_HEIGHT as f32));
        html::tag()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .data("section=pipeline", true)
            .child(
                div()
                    .look(Look::new().flex().flex_col().line_height(relative(1.25)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Pipeline"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Deals that reached each stage"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Rem(9.5), Track::Fr(1.0)])
                            .gap_x_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .aria_label("Deals by stage")
                            .children(STAGES.iter().zip(rates).enumerate().map(
                                |(index, (stage, rate))| {
                                    div()
                                        .id(stage.label)
                                        .look(
                                            Look::new()
                                                .flex()
                                                .h_10()
                                                .items_center()
                                                .gap_2()
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .min_w_0()
                                                        .flex_1()
                                                        .truncate(),
                                                )
                                                .child(stage.label),
                                        )
                                        .child(
                                            MotionNumber::new()
                                                .look(
                                                    Look::new()
                                                        .w_9()
                                                        .justify_end()
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .value(f64::from(counts[index])),
                                        )
                                        .child(
                                            div()
                                                .look(rate_look_of(index > 0))
                                                .child(format!("{rate}%"))
                                                .child(
                                                    div()
                                                        .look(Look::new().sr_only())
                                                        .child(" of the stage before"),
                                                ),
                                        )
                                },
                            )),
                    )
                    .child(
                        paint::vector_in(&view_box)
                            .look(cn([Look::new().w_full().overflow_visible(), height_style]))
                            .data("aria-hidden", true)
                            .stretched()
                            .shapes(STAGES.iter().enumerate().flat_map(|(index, _)| {
                                Shapes::new().shapes(morph_path(
                                    window,
                                    cx,
                                    row_path_of(index, &shares),
                                    (ROW_FILL[index])(),
                                ))
                            })),
                    ),
            )
    }
}
