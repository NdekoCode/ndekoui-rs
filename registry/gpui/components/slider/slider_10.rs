use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::{Slider, SliderThumbValue};

fn bubble_look() -> Look {
    Look::new()
        .mb_2p5()
        .rounded(theme().radius_lg)
        .bg(transparent_black())
        .px_2()
        .py_1()
        .text_color(theme().popover_foreground)
        .var("bubble-top", theme().popover)
        .var("bubble-bottom", mix(theme().popover, theme().primary, 0.91))
        .gradient(
            180.0,
            &[
                (theme().popover, 0.0),
                (mix(theme().popover, theme().primary, 0.91), 1.0),
            ],
        )
        .ring(theme().hairline, theme().border)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.06))
                .blur_radius(px(6.0))
                .spread_radius(px(-1.0)),
            BoxShadow::new(px(0.0), px(2.0), black().opacity(0.06))
                .blur_radius(px(4.0))
                .spread_radius(px(-2.0)),
        ])
}

const INITIAL_STRENGTH: f64 = 50.0;

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

pub struct Slider10 {
    key: Key,
}

component!(Slider10);
ndekoui_gpui::default_new!(Slider10);

#[allow(dead_code)]
impl Slider10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let strength = use_signal(window, cx, || INITIAL_STRENGTH);
        let slider_value = vec![strength()];
        let thumb_labels = vec!["Noise reduction".to_string()];
        let change_strength = {
            let strength = strength.clone();
            move |values: Vec<f64>| {
                let next_strength = first_value_of(&values);
                strength.set(next_strength);
            }
        };
        let render_strength = move |_index: usize| {
            SliderThumbValue::new()
                .look(bubble_look())
                .child(strength.to_string())
                .into_any_element()
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Noise reduction"))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .data("aria-hidden", true)
                            .child(div().child("Low"))
                            .child(div().child("High")),
                    )
                    .child(
                        Slider::new()
                            .value(slider_value)
                            .on_value_change(change_strength)
                            .step(10.0)
                            .thumb_labels(thumb_labels)
                            .thumb_content(Callback::new(render_strength)),
                    ),
            )
    }
}
