use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;

use super::model::{COUNTS, Picture, Studio};
use super::picture::{PALETTES, RATIOS, STYLES, Style};
use super::picture_view::Drawing;

fn choice_look() -> Look {
    Look::new()
        .cursor_pointer()
        .rounded(theme().radius_lg)
        .p_1()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn group_title_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

const SAMPLE_SEED: u32 = 58;

fn choice_look_of(is_chosen: bool) -> Look {
    if is_chosen {
        return Look::new()
            .bg(theme().primary.opacity(0.1))
            .text_color(theme().primary_ink);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
}

fn ratio_segments() -> Vec<Segment> {
    let ratios = RATIOS.into_iter();
    let segments = ratios.map(|ratio| Segment::new(ratio.id(), ratio.id()));
    segments.collect()
}

fn count_segments() -> Vec<Segment> {
    let counts = COUNTS.into_iter();
    let segments = counts.map(|count| Segment::new(count.to_string(), count.to_string()));
    segments.collect()
}

fn sample_of(studio: &Studio, style: Style) -> Picture {
    let mut recipe = studio.recipe;
    recipe.style = style;
    recipe.ratio = RATIOS[1];
    Picture {
        id: 0,
        seed: SAMPLE_SEED,
        prompt: String::new(),
        recipe,
        progress: 100,
        is_saved: false,
    }
}

fn swatch_of(color: &str) -> Look {
    Look::new().bg(css_color(color))
}

struct StyleChoices {
    key: Key,
    studio: Signal<Studio>,
}

component!(StyleChoices);

impl StyleChoices {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for StyleChoices {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let current = studio.read().recipe.style;
        div()
            .look(Look::new().grid().grid_cols(2).gap_1())
            .role(Role::Group)
            .aria_label("Style")
            .children(STYLES.into_iter().map(|style| {
                html::button()
                    .key(style.label())
                    .look(cn([
                        choice_look(),
                        choice_look_of(style == current),
                        Look::new().flex().flex_col(),
                    ]))
                    .aria_pressed(style == current)
                    .on_click({
                        let studio = studio.clone();
                        let style = style.clone();
                        move |_| studio.write().change_style(style.label())
                    })
                    .child(
                        Drawing::new(sample_of(&studio.read(), style))
                            .look(Look::new().block().w_full().rounded(theme().radius_md)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .block()
                                    .px_1()
                                    .pt_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(style.label()),
                    )
            }))
    }
}

struct PaletteChoices {
    key: Key,
    studio: Signal<Studio>,
}

component!(PaletteChoices);

impl PaletteChoices {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for PaletteChoices {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let current = studio.read().recipe.palette;
        div()
            .look(Look::new().grid().grid_cols(2).gap_1())
            .role(Role::Group)
            .aria_label("Palette")
            .children(PALETTES.iter().enumerate().map(|(index, palette)| {
                html::button()
                    .key(index)
                    .look(cn([
                        choice_look(),
                        choice_look_of(index == current),
                        Look::new().flex().items_center().gap_2().px_2().py_1p5(),
                    ]))
                    .aria_pressed(index == current)
                    .on_click({
                        let studio = studio.clone();
                        move |_| studio.write().change_palette(index)
                    })
                    .child(
                        div()
                            .look(Look::new().flex().overflow_hidden().rounded_full())
                            .data("aria-hidden", true)
                            .children(palette.1.into_iter().map(|color| {
                                div()
                                    .id(color)
                                    .look(cn([Look::new().h_4().w_2(), swatch_of(color)]))
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(palette.0),
                    )
            }))
    }
}

pub struct SettingsPanel {
    key: Key,
    studio: Signal<Studio>,
}

component!(SettingsPanel);

#[allow(dead_code)]
impl SettingsPanel {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for SettingsPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let ratio = studio.read().recipe.ratio;
        let detail = studio.read().recipe.detail;
        let count = studio.read().count;
        div()
            .look(Look::new().flex().flex_col().gap_6().p_4())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(div().look(group_title_look()).child("Style"))
                    .child(StyleChoices::new(studio)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(div().look(group_title_look()).child("Palette"))
                    .child(PaletteChoices::new(studio)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(div().look(group_title_look()).child("Shape"))
                    .child(
                        Segments::new()
                            .look(Look::new().w_full())
                            .label("Shape")
                            .value(ratio.id())
                            .segments(ratio_segments())
                            .on_value_change({
                                let studio = studio.clone();
                                move |id: String| studio.write().change_ratio(&id)
                            })
                            .item_look(Look::new().flex_1()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().justify_between())
                            .child(div().look(group_title_look()).child("Detail"))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("{detail} of 9")),
                            ),
                    )
                    .child(
                        Slider::new()
                            .value(vec![f64::from(detail)])
                            .min(1.0)
                            .max(9.0)
                            .step(1.0)
                            .thumb_labels(vec!["Detail".to_string()])
                            .on_value_change({
                                let studio = studio.clone();
                                move |values: Vec<f64>| {
                                    if let Some(value) = values.first() {
                                        studio.write().change_detail(*value);
                                    }
                                }
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(div().look(group_title_look()).child("Pictures"))
                    .child(
                        Segments::new()
                            .look(Look::new().w_full())
                            .label("Pictures")
                            .value(count.to_string())
                            .segments(count_segments())
                            .on_value_change(move |id: String| studio.write().change_count(&id))
                            .item_look(Look::new().flex_1()),
                    ),
            )
    }
}
