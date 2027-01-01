use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};

use super::parts::surface::{chip_look, fill_style_of, owned};

const SWATCHES: [&str; 7] = [
    "#4F46E5", "#0E7490", "#15803D", "#B45309", "#BE123C", "#7E22CE", "#475569",
];

fn field_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .h_9()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_left()
        .text_sm()
        .line_height(rems(1.25))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
}

fn first_color() -> Color {
    Color::from_rgb(79, 70, 229)
}

pub struct ColorPicker01 {
    key: Key,
}

component!(ColorPicker01);
ndekoui_gpui::default_new!(ColorPicker01);

#[allow(dead_code)]
impl ColorPicker01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColorPicker01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = use_signal(window, cx, first_color);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Label color"),
            )
            .child(
                Popover::new()
                    .child(
                        PopoverTrigger::new()
                            .look(field_look())
                            .child(div().look(cn([
                                cn([chip_look(), Look::new().size_5()]),
                                fill_style_of(color()),
                            ])))
                            .child(
                                div()
                                    .look(Look::new().flex_1().truncate().tabular())
                                    .child(color().hex()),
                            )
                            .child(
                                ChevronDownIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_4(),
                                ),
                            ),
                    )
                    .child(
                        PopoverContent::new().look(Look::new().w_72().p_3()).child(
                            ColorPicker::new()
                                .value(color())
                                .on_value_change(move |next| color.set(next))
                                .swatches(owned(&SWATCHES))
                                .show_alpha(false),
                        ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Used on the calendar and in the sidebar."),
            )
    }
}
