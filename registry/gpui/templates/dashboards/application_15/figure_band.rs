use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{Icon, TrendingDownIcon, TrendingUpIcon};
use ndekoui_gpui::prelude::*;

use super::count_up::CountUp;
use super::data::{Direction, FIGURES, Figure};

fn trend_icon_look() -> Look {
    Look::new().size_3p5().flex_shrink_0()
}

fn trend_icon_of(direction: Direction) -> Icon {
    match direction {
        Direction::Up => TrendingUpIcon,
        Direction::Down => TrendingDownIcon,
    }
}

struct FigureCell {
    key: Key,
    figure: Figure,
    is_loaded: bool,
}

component!(FigureCell);

impl FigureCell {
    #[track_caller]
    pub fn new(figure: Figure) -> Self {
        Self {
            key: Key::here(),
            figure,
            is_loaded: false,
        }
    }

    pub fn is_loaded(mut self, is_loaded: bool) -> Self {
        self.is_loaded = is_loaded;
        self
    }
}

impl RenderOnce for FigureCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            figure, is_loaded, ..
        } = self;

        let trend_icon = trend_icon_of(figure.direction);
        let suffix = figure.suffix.unwrap_or_default();
        div()
            .look(Look::new().flex().min_w_0().flex_col().gap_1())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(figure.label),
            )
            .child(
                CountUp::new(figure.format)
                    .look(
                        Look::new()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .value(figure.value)
                    .suffix(suffix)
                    .is_loaded(is_loaded),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(trend_icon.draw().look(trend_icon_look()).into_any_element())
                    .child(div().look(Look::new().min_w_0()).child(figure.change)),
            )
    }
}

pub struct FigureBand {
    key: Key,
    is_loaded: bool,
}

component!(FigureBand);
ndekoui_gpui::default_new!(FigureBand);

#[allow(dead_code)]
impl FigureBand {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_loaded: false,
        }
    }

    pub fn is_loaded(mut self, is_loaded: bool) -> Self {
        self.is_loaded = is_loaded;
        self
    }
}

impl RenderOnce for FigureBand {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { is_loaded, .. } = self;

        html::tag()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .grid()
                    .gap_5()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .at_container_named("page", px(512.0), |look| look.grid_cols(3).gap_6())
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .role(Role::Region)
            .data("section=overview", true)
            .aria_label("Key figures")
            .children(FIGURES.iter().map(|figure| {
                FigureCell::new(*figure)
                    .key(figure.label)
                    .is_loaded(is_loaded)
            }))
    }
}
