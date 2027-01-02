use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;

use super::data::{Figure, Reading};

fn cell_look() -> Look {
    Look::new()
        .group("figure")
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .min_w_0()
        .flex_col()
        .justify_between()
        .gap_8()
        .rounded(theme().radius_2xl)
        .p_5()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("lit=true", |look| look.bg(theme().foreground.opacity(0.05)))
        .at_container(px(672.0), |look| look.p_6())
}

fn detail_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("figure", |look| look.opacity(0.0))
        .group_focus_visible("figure", |look| look.opacity(0.0))
        .group_data("figure", "lit=true", |look| look.opacity(0.0))
}

fn context_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("figure", |look| look.opacity(1.0))
        .group_focus_visible("figure", |look| look.opacity(1.0))
        .group_data("figure", "lit=true", |look| look.opacity(1.0))
}

fn format_of(fraction_digits: u8) -> NumberFormatOptions {
    NumberFormatOptions {
        minimum_fraction_digits: Some(fraction_digits),
        maximum_fraction_digits: Some(fraction_digits),
        ..NumberFormatOptions::new()
    }
}

pub struct FigureCell {
    key: Key,
    figure: Figure,
    reading: Reading,
    is_lit: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(FigureCell);

#[allow(dead_code)]
impl FigureCell {
    #[track_caller]
    pub fn new(figure: Figure, reading: Reading) -> Self {
        Self {
            key: Key::here(),
            figure,
            reading,
            is_lit: false,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn is_lit(mut self, is_lit: bool) -> Self {
        self.is_lit = is_lit;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for FigureCell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FigureCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            figure,
            reading,
            is_lit,
            look,
            children,
            ..
        } = self;

        let format = format_of(figure.fraction_digits);
        let looks = cn([cell_look(), look]);
        html::tag()
            .look(looks)
            .role(Role::Group)
            .tabindex(0)
            .data("lit", is_lit)
            .data("lit=true", is_lit)
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(figure.label),
                    )
                    .child(
                        div().look(Look::new().flex()).child(
                            MotionNumber::new()
                                .look(
                                    Look::new()
                                        .text_size(rems(2.25))
                                        .line_height(rems(2.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .at_container(px(1024.0), |look| {
                                            look.text_size(rems(3.0)).line_height(relative(1.0))
                                        }),
                                )
                                .value(reading.value)
                                .format(format)
                                .suffix(figure.suffix),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .children_look(|look| look.col_start(1).row_start(1)),
                            )
                            .child(div().look(detail_look()).child(figure.detail))
                            .child(div().look(context_look()).child(reading.context)),
                    ),
            )
            .children(children)
    }
}
