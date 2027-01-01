use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};

use super::parts::surface::{card_look, chip_look, fill_style_of, grade_of, ratio_text_of};

const STEPS: [(u32, f64); 11] = [
    (50, 0.97),
    (100, 0.93),
    (200, 0.86),
    (300, 0.76),
    (400, 0.65),
    (500, 0.55),
    (600, 0.46),
    (700, 0.38),
    (800, 0.30),
    (900, 0.22),
    (950, 0.14),
];

fn base_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .h_8()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_size(px(13.0))
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
}

fn step_look() -> Look {
    Look::new()
        .flex()
        .h_20()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .flex_col()
        .justify_between()
        .p_1p5()
        .text_left()
        .text_size(px(11.0))
        .tabular()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.6)).z(10))
        .when_data("aria-pressed", |look| look.flex_grow(2.0))
        .max_sm(|look| look.h_10().flex_none().flex_row().items_center().px_3())
}

const WHITE: Color = Color::new(0.0, 0.0, 1.0);

const BLACK: Color = Color::new(0.0, 0.0, 0.0);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Shade {
    step: u32,
    color: Color,
}

fn softened(saturation: f64, lightness: f64) -> f64 {
    let distance = (lightness - 0.5).abs() / 0.5;
    saturation * (1.0 - distance * 0.25)
}

fn palette_of(base: Color) -> Vec<Shade> {
    let [hue, saturation, _] = base.hsl();
    let steps = STEPS.into_iter();
    steps
        .map(|(step, lightness)| Shade {
            step,
            color: Color::from_hsl(hue, softened(saturation, lightness), lightness),
        })
        .collect()
}

fn shade_at(base: Color, step: u32) -> Shade {
    let palette = palette_of(base);
    let found = palette.iter().find(|shade| shade.step == step).copied();
    found.unwrap_or(Shade { step, color: base })
}

fn step_style_of(shade: Shade) -> Look {
    let fill = fill_style_of(shade.color);
    let ink = shade.color.ink();
    cn([fill, Look::new().text_color(css_color(ink))])
}

fn variables_of(base: Color) -> String {
    let palette = palette_of(base);
    let lines: Vec<String> = palette
        .iter()
        .map(|shade| {
            let step = shade.step;
            let hex = shade.color.hex();
            format!("--brand-{step}: {hex};")
        })
        .collect();
    lines.join("\n")
}

fn comparisons_of(color: Color) -> [(&'static str, Color, f64); 2] {
    [
        ("On white", WHITE, color.contrast_with(WHITE)),
        ("On black", BLACK, color.contrast_with(BLACK)),
    ]
}

fn sample_style_of(ink: Color, ground: Color) -> Look {
    let fill = fill_style_of(ground);
    let hex = ink.hex();
    cn([fill, Look::new().text_color(css_color(&hex))])
}

pub struct ColorPicker05 {
    key: Key,
}

component!(ColorPicker05);
ndekoui_gpui::default_new!(ColorPicker05);

#[allow(dead_code)]
impl ColorPicker05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColorPicker05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let base = use_signal(window, cx, || Color::from_rgb(15, 118, 110));
        let step = use_signal(window, cx, || 600_u32);
        let shade = shade_at(base(), step());
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(48.0))
                    .flex_col()
                    .gap_4()
                    .p_4(),
            ]))
            .role(Role::Region)
            .aria_label("Palette from one color")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        Popover::new()
                            .child(
                                PopoverTrigger::new()
                                    .look(base_look())
                                    .aria_label(format!("Base color {}", base().hex()))
                                    .child(div().look(cn([
                                        cn([chip_look(), Look::new().size_4().rounded(px(4.0))]),
                                        fill_style_of(base()),
                                    ])))
                                    .child(base().hex())
                                    .child(ChevronDownIcon::new().look(
                                        Look::new().text_color(theme().muted_foreground).size_3p5(),
                                    )),
                            )
                            .child(
                                PopoverContent::new().look(Look::new().w_72().p_3()).child(
                                    ColorPicker::new()
                                        .value(base())
                                        .on_value_change({
                                            let base = base.clone();
                                            move |next| base.set(next)
                                        })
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
                            .child("Base color"),
                    )
                    .child(
                        CopyButton::new()
                            .look(Look::new().ml_auto())
                            .text(variables_of(base()))
                            .label("Copy the palette as CSS variables"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .ring(theme().hairline, theme().foreground.opacity(0.1))
                            .flex()
                            .overflow_hidden()
                            .rounded(theme().radius_lg)
                            .max_sm(|look| look.flex_col()),
                    )
                    .children(palette_of(base()).into_iter().map(|shade| {
                        html::button()
                            .key(shade.step.to_string())
                            .look(cn([step_look(), step_style_of(shade)]))
                            .aria_pressed(shade.step == step())
                            .aria_label(format!("Step {}, {}", shade.step, shade.color.hex()))
                            .on_click({
                                let shade = shade.clone();
                                let step = step.clone();
                                move |_| step.set(shade.step)
                            })
                            .child(div().child(shade.step.to_string()))
                            .child(
                                div()
                                    .look(Look::new().sm(|look| look.sr_only()))
                                    .child(shade.color.hex()),
                            )
                    })),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_2().sm(|look| {
                        look.grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Fr(1.0)])
                    }))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w(rems(9.0))
                                    .items_center()
                                    .gap_2p5()
                                    .p_2(),
                            )
                            .child(div().look(cn([
                                cn([chip_look(), Look::new().size_9()]),
                                fill_style_of(shade.color),
                            ])))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(format!("Step {}", shade.step)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(shade.color.hex()),
                                    ),
                            ),
                    )
                    .children(comparisons_of(shade.color).into_iter().map(
                        |(label, ground, ratio)| {
                            div()
                                .id(label)
                                .look(cn([
                                    Look::new()
                                        .ring(theme().hairline, theme().foreground.opacity(0.1))
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .rounded(theme().radius_lg)
                                        .px_3()
                                        .py_2(),
                                    sample_style_of(shade.color, ground),
                                ]))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(label),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_col()
                                                .text_right()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(div().child(ratio_text_of(ratio)))
                                        .child(div().child(grade_of(ratio))),
                                )
                        },
                    )),
            )
    }
}
