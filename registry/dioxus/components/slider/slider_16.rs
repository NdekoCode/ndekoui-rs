use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::hooks::use_slider_with_input::{
    SliderWithInputOptions, use_slider_with_input,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const MIN_COMPRESSION: i32 = 0;

const MAX_COMPRESSION: i32 = 100;

/// A slider and a number field that follow each other.
#[component]
pub fn Slider16() -> Element {
    let input_id = use_id();
    let slider = use_slider_with_input(SliderWithInputOptions {
        min_value: f64::from(MIN_COMPRESSION),
        max_value: f64::from(MAX_COMPRESSION),
        initial_value: Some(vec![25.0]),
        default_value: None,
    });
    let slider_value = slider.slider_value;
    let input_values = slider.input_values;
    let value_change_handler = move |value: Vec<f64>| slider.handle_slider_change(value);
    let value = slider_value();
    let min_compression_value = f64::from(MIN_COMPRESSION);
    let max_compression_value = f64::from(MAX_COMPRESSION);
    let thumb_labels = vec!["Compression".to_string()];
    let value_2 = input_values()[0].clone();
    let commit_compression = move || slider.validate_and_update_value(&input_values()[0], 0);
    let commit_on_enter = move |event: KeyboardEvent| {
        if event.key().to_string() != "Enter" {
            return;
        }
        commit_compression();
    };
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            Label { r#for: "{input_id}", "Compression" }
            div { class: "flex items-center gap-4",
                Slider {
                    class: "grow",
                    value,
                    on_value_change: value_change_handler,
                    min: min_compression_value,
                    max: max_compression_value,
                    thumb_labels,
                }
                Input {
                    id: "{input_id}",
                    class: "w-12 shrink-0 tabular-nums",
                    r#type: "text",
                    inputmode: "decimal",
                    value: value_2,
                    oninput: move |event: FormEvent| slider.handle_input_change(&event, 0),
                    onblur: move |_| commit_compression(),
                    onkeydown: commit_on_enter,
                }
            }
        }
    }
}
