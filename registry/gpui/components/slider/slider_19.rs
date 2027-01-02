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

const MIN_DISTANCE: i32 = 0;

const MAX_DISTANCE: i32 = 200;

pub struct Slider19 {
    key: Key,
}

component!(Slider19);
ndekoui_gpui::default_new!(Slider19);

#[allow(dead_code)]
impl Slider19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let slider = use_slider_with_input(
            window,
            cx,
            SliderWithInputOptions {
                min_value: f64::from(MIN_DISTANCE),
                max_value: f64::from(MAX_DISTANCE),
                initial_value: Some(vec![50.0, 150.0]),
                default_value: None,
            },
        );
        let slider_value = slider.slider_value;
        let input_values = slider.input_values;
        let value_change_handler = {
            let slider = slider.clone();
            move |value: Vec<f64>| slider.handle_slider_change(value)
        };
        let value = input_values()[0].clone();
        let value_2 = slider_value();
        let min_distance_value = f64::from(MIN_DISTANCE);
        let max_distance_value = f64::from(MAX_DISTANCE);
        let thumb_labels = vec![
            "Minimum distance".to_string(),
            "Maximum distance".to_string(),
        ];
        let value_3 = input_values()[1].clone();
        let commit_input = {
            let slider = slider.clone();
            move |index: usize| slider.validate_and_update_value(&input_values()[index], index)
        };
        let commit_on_enter = {
            let commit_input = commit_input.clone();
            move |event: KeyDownEvent, index: usize| {
                if html::key_of(&event).to_string() != "Enter" {
                    return;
                }
                commit_input(index);
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Distance in km"))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_4())
                    .child(
                        Input::new()
                            .look(Look::new().w_12().flex_shrink_0().tabular())
                            .r#type("text")
                            .value(value)
                            .on_input({
                                let slider = slider.clone();
                                move |event: FormEvent| slider.handle_input_change(&event, 0)
                            })
                            .on_blur({
                                let commit_input = commit_input.clone();
                                move |_| commit_input(0)
                            })
                            .on_key_down({
                                let commit_on_enter = commit_on_enter.clone();
                                move |event: KeyDownEvent| commit_on_enter(event, 0)
                            })
                            .aria_label("Minimum distance"),
                    )
                    .child(
                        Slider::new()
                            .look(Look::new().flex_grow_1())
                            .value(value_2)
                            .on_value_change(value_change_handler)
                            .min(min_distance_value)
                            .max(max_distance_value)
                            .thumb_labels(thumb_labels),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().w_12().flex_shrink_0().tabular())
                            .r#type("text")
                            .value(value_3)
                            .on_input(move |event: FormEvent| slider.handle_input_change(&event, 1))
                            .on_blur(move |_| commit_input(1))
                            .on_key_down(move |event: KeyDownEvent| commit_on_enter(event, 1))
                            .aria_label("Maximum distance"),
                    ),
            )
    }
}
