use gpui::KeyDownEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{Orientation, html};

use crate::components::hooks::use_slider_with_input::{
    SliderWithInputOptions, use_slider_with_input,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const MIN_LEVEL: i32 = 0;

const MAX_LEVEL: i32 = 100;

pub struct Slider23 {
    key: Key,
}

component!(Slider23);
ndekoui_gpui::default_new!(Slider23);

#[allow(dead_code)]
impl Slider23 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider23 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input_id = use_id(window, cx);
        let slider = use_slider_with_input(
            window,
            cx,
            SliderWithInputOptions {
                min_value: f64::from(MIN_LEVEL),
                max_value: f64::from(MAX_LEVEL),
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
        let min_level_value = f64::from(MIN_LEVEL);
        let max_level_value = f64::from(MAX_LEVEL);
        let thumb_labels = vec!["Tank level".to_string()];
        let value_2 = input_values()[0].clone();
        let commit_level = {
            let slider = slider.clone();
            move || slider.validate_and_update_value(&input_values()[0], 0)
        };
        let commit_on_enter = {
            let commit_level = commit_level.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event).to_string() != "Enter" {
                    return;
                }
                commit_level();
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().r#for(input_id.clone()).child("Tank level"))
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_center().gap_4())
                    .child(
                        div()
                            .look(Look::new().flex().h_40().justify_center())
                            .child(
                                Slider::new()
                                    .value(value)
                                    .on_value_change(value_change_handler)
                                    .min(min_level_value)
                                    .max(max_level_value)
                                    .orientation(Orientation::Vertical)
                                    .thumb_labels(thumb_labels),
                            ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().w_12().text_center().tabular())
                            .id(input_id)
                            .r#type("text")
                            .value(value_2)
                            .on_input(move |event: FormEvent| slider.handle_input_change(&event, 0))
                            .on_blur(move |_| commit_level())
                            .on_key_down(commit_on_enter),
                    ),
            )
    }
}
