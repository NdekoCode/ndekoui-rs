use gpui::KeyDownEvent;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::hooks::use_slider_with_input::{
    SliderWithInputOptions, use_slider_with_input,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const MIN_COMPRESSION: i32 = 0;

const MAX_COMPRESSION: i32 = 100;

pub struct Slider16 {
    key: Key,
}

component!(Slider16);
ndekoui_gpui::default_new!(Slider16);

#[allow(dead_code)]
impl Slider16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input_id = use_id(window, cx);
        let slider = use_slider_with_input(
            window,
            cx,
            SliderWithInputOptions {
                min_value: f64::from(MIN_COMPRESSION),
                max_value: f64::from(MAX_COMPRESSION),
                initial_value: Some(vec![25.0]),
                default_value: None,
            },
        );
        let slider_value = slider.slider_value;
        let input_values = slider.input_values;
        let value_change_handler = {
            let slider = slider.clone();
            move |value: Vec<f64>| slider.handle_slider_change(value)
        };
        let value = slider_value();
        let min_compression_value = f64::from(MIN_COMPRESSION);
        let max_compression_value = f64::from(MAX_COMPRESSION);
        let thumb_labels = vec!["Compression".to_string()];
        let value_2 = input_values()[0].clone();
        let commit_compression = {
            let slider = slider.clone();
            move || slider.validate_and_update_value(&input_values()[0], 0)
        };
        let commit_on_enter = {
            let commit_compression = commit_compression.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event).to_string() != "Enter" {
                    return;
                }
                commit_compression();
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().r#for(input_id.clone()).child("Compression"))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_4())
                    .child(
                        Slider::new()
                            .look(Look::new().flex_grow_1())
                            .value(value)
                            .on_value_change(value_change_handler)
                            .min(min_compression_value)
                            .max(max_compression_value)
                            .thumb_labels(thumb_labels),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().w_12().flex_shrink_0().tabular())
                            .id(input_id)
                            .r#type("text")
                            .value(value_2)
                            .on_input(move |event: FormEvent| slider.handle_input_change(&event, 0))
                            .on_blur(move |_| commit_compression())
                            .on_key_down(commit_on_enter),
                    ),
            )
    }
}
