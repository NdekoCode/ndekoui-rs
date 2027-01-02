use gpui::Role;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::progress::Progress;
use crate::components::ui::settle::SettleItem;
use crate::components::ui::slider::Slider;

use super::data::{DEFAULT_SPEND, PERKS, PERKS_ANCHOR, PERKS_SECTION, Perk, SPEND_RANGE};
use super::money::money_of;
use super::perks_path::spend_path;
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;

const LOOP_AFTER_MS: f64 = 1800.0;

fn row_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .transition(Moves::COLORS, 300, Curve::Default)
}

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .justify_between()
        .gap_6()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn share_of(spend: f64, perk: &Perk) -> f64 {
    let share = spend / perk.threshold;
    share.min(1.0)
}

fn tone_of(is_unlocked: bool) -> Look {
    if is_unlocked {
        return Look::new().bg(theme().card);
    }
    Look::new().bg(transparent_black())
}

fn tour_steps_of(spend: Signal<f64>) -> Vec<AutoplayStep> {
    let path = spend_path();
    let mut steps = Vec::new();
    for step in path {
        let value = step.value;
        let tour_step = AutoplayStep::new(step.after, move || spend.set(value));
        steps.push(tour_step);
    }
    steps
}

struct PerkStatus {
    key: Key,
    index: usize,
    spend: f64,
}

component!(PerkStatus);

impl PerkStatus {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            spend: 0.0,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn spend(mut self, spend: f64) -> Self {
        self.spend = spend;
        self
    }
}

impl RenderOnce for PerkStatus {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { index, spend, .. } = self;

        let perk = &PERKS[index];
        let has_rendered = use_hook(window, cx, || CopyValue::new(false));
        use_effect(window, cx, move || has_rendered.set(true));
        let starts_at_rest = !has_rendered.cloned();
        let is_unlocked = spend >= perk.threshold;
        let remaining = perk.threshold - spend;
        let remaining_cents = remaining * 100.0;
        let to_go = money_of(remaining_cents);
        div()
            .look(
                Look::new()
                    .flex()
                    .h_5()
                    .w_24()
                    .flex_shrink_0()
                    .items_center()
                    .justify_end()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular(),
            )
            .map(|parent| {
                if is_unlocked {
                    return parent
                        .child(
                            DrawnCheck::new()
                                .tone(DrawnCheckTone::Success)
                                .label("Reached")
                                .starts_at_rest(starts_at_rest),
                        )
                        .child(
                            div()
                                .look(Look::new().text_color(theme().success_foreground))
                                .child("Reached"),
                        );
                }
                parent.child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child(format!("{to_go} to go")),
                )
            })
    }
}

struct PerkRow {
    key: Key,
    index: usize,
    spend: f64,
}

component!(PerkRow);

impl PerkRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            spend: 0.0,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn spend(mut self, spend: f64) -> Self {
        self.spend = spend;
        self
    }
}

impl RenderOnce for PerkRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, spend, .. } = self;

        let perk = &PERKS[index];
        let is_unlocked = spend >= perk.threshold;
        let tone = tone_of(is_unlocked);
        let look = cn([row_look(), tone]);
        let share = share_of(spend, perk);
        let progress = share * 100.0;
        let label = format!("Progress to {}", perk.title);
        div()
            .look(look)
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_9()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(
                        (perk.icon)
                            .draw()
                            .look(Look::new().size_4())
                            .into_any_element(),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(perk.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(perk.description),
                            ),
                    )
                    .child(
                        Progress::new()
                            .look(Look::new().gap_0())
                            .value(progress)
                            .aria_label(label),
                    ),
            )
            .child(PerkStatus::new().index(index).spend(spend))
    }
}

pub struct Perks {
    key: Key,
}

component!(Perks);
ndekoui_gpui::default_new!(Perks);

#[allow(dead_code)]
impl Perks {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Perks {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let spend = use_signal(window, cx, || DEFAULT_SPEND);
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || spend.set(DEFAULT_SPEND));
        let steps = tour_steps_of(spend);
        let autoplay = use_autoplay(window, cx, steps, options);
        let current = spend();
        let current_cents = current * 100.0;
        let spend_text = money_of(current_cents);
        div()
            .look(
                Look::new()
                    .relative()
                    .overflow_x_clip()
                    .px_4()
                    .py_16()
                    .at_container(px(384.0), |look| look.px_6().py_20())
                    .at_container(px(1024.0), |look| look.px_8()),
            )
            .child(page::name_place(PERKS_ANCHOR))
            .child(
                PopShape::new(ShapeKind::Ring, SeriesSlot::Four).look(
                    Look::new()
                        .top_10()
                        .left_6()
                        .size_10()
                        .at_container(px(768.0), |look| look.top_16().left_24().size_16()),
                ),
            )
            .child(
                Reveal::new()
                    .look(Look::new().mx_auto().max_w(rems(72.0)))
                    .group_look(Look::new().flex().flex_col().gap_8())
                    .child(
                        SettleItem::new()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(PERKS_SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(PERKS_SECTION.description),
                            ),
                    )
                    .child(
                        SettleItem::new().child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.03))
                                        .grid()
                                        .gap_2()
                                        .rounded(theme().radius_2xl)
                                        .p_2()
                                        .at_container(px(768.0), |look| {
                                            look.grid_columns(&[Track::Fr(2.0), Track::Fr(3.0)])
                                                .gap_3()
                                                .p_3()
                                        }),
                                )
                                .child(
                                    div()
                                        .look(panel_look())
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col().gap_1())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(PERKS_SECTION.spend_label),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_size(rems(2.25))
                                                                .line_height(rems(2.5))
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .tabular(),
                                                        )
                                                        .child(spend_text),
                                                ),
                                        )
                                        .child(
                                            Slider::new()
                                                .value(vec![current])
                                                .on_value_change(move |values: Vec<f64>| {
                                                    let Some(first) = values.first().copied()
                                                    else {
                                                        return;
                                                    };
                                                    spend.set(first);
                                                })
                                                .min(SPEND_RANGE.min)
                                                .max(SPEND_RANGE.max)
                                                .step(SPEND_RANGE.step)
                                                .thumb_labels(vec![
                                                    PERKS_SECTION.spend_label.to_string(),
                                                ]),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(PERKS_SECTION.note),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_2())
                                        .role(Role::List)
                                        .children(PERKS.iter().enumerate().map(|(index, perk)| {
                                            PerkRow::new().key(perk.id).index(index).spend(current)
                                        })),
                                )
                                .child(autoplay.probe()),
                        ),
                    ),
            )
    }
}
