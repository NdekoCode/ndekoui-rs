use gpui::Role;
use ndekoui_gpui::icons::RotateCcwIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::copy_button::CopyButton;

use super::parts::surface::{card_look, fill_style_of, owned};

const SWATCHES: [&str; 7] = [
    "#1E293B", "#2563EB", "#0D9488", "#65A30D", "#EAB308", "#EA580C", "#DB2777",
];

fn compare_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .flex()
        .h(rems(3.5))
        .overflow_hidden()
        .rounded(theme().radius_lg)
}

fn half_look() -> Look {
    Look::new()
        .flex()
        .flex_1()
        .items_end()
        .p_1p5()
        .text_size(px(11.0))
}

fn half_name_look() -> Look {
    Look::new()
        .rounded(theme().radius_md)
        .bg(black().opacity(0.6))
        .px_1p5()
        .py_0p5()
        .text_color(white())
}

fn first_color() -> Color {
    Color::from_rgb(13, 148, 136).with_alpha(0.85)
}

pub struct ColorPicker03 {
    key: Key,
}

component!(ColorPicker03);
ndekoui_gpui::default_new!(ColorPicker03);

#[allow(dead_code)]
impl ColorPicker03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColorPicker03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = use_signal(window, cx, first_color);
        let current = color();
        let is_same = current == first_color();
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_4()
                    .p_4(),
            ]))
            .role(Role::Region)
            .aria_label("Color panel")
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_between())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Fill"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(is_same)
                            .on_click({
                                let color = color.clone();
                                move |_| color.set(first_color())
                            })
                            .child(RotateCcwIcon::new())
                            .child("Reset"),
                    ),
            )
            .child(
                div()
                    .look(compare_look())
                    .child(
                        div()
                            .look(cn([half_look(), fill_style_of(first_color())]))
                            .child(div().look(half_name_look()).child("Before")),
                    )
                    .child(
                        div()
                            .look(cn([half_look(), fill_style_of(current)]))
                            .child(div().look(half_name_look()).child("Now")),
                    ),
            )
            .child(
                ColorPicker::new()
                    .value(current)
                    .on_value_change(move |next| color.set(next))
                    .swatches(owned(&SWATCHES)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(theme().radius_md)
                            .py_1()
                            .pr_1()
                            .pl_2p5(),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            ]))
                            .child(current.css()),
                    )
                    .child(
                        CopyButton::new()
                            .text(current.css())
                            .label("Copy the CSS value"),
                    ),
            )
    }
}
