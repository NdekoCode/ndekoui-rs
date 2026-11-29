use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;
use ndekoui_dioxus::use_id;

use crate::components::hooks::use_slider_with_input::{
    SliderWithInputOptions, use_slider_with_input,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const MIN_LEVEL: i32 = 0;

const MAX_LEVEL: i32 = 100;

/// An upright level with a number field below it.
#[component]
pub fn Slider23() -> Element {
    let input_id = use_id();
    let slider = use_slider_with_input(SliderWithInputOptions {
        min_value: f64::from(MIN_LEVEL),
        max_value: f64::from(MAX_LEVEL),
        initial_value: Some(vec![25.0]),
        default_value: None,
    });
    let slider_value = slider.slider_value;
    let input_values = slider.input_values;
    let value_change_handler = move |value: Vec<f64>| slider.handle_slider_change(value);
    let value = slider_value();
    let min_level_value = f64::from(MIN_LEVEL);
    let max_level_value = f64::from(MAX_LEVEL);
    let thumb_labels = vec!["Tank level".to_string()];
    let value_2 = input_values()[0].clone();
    let commit_level = move || slider.validate_and_update_value(&input_values()[0], 0);
    let commit_on_enter = move |event: KeyboardEvent| {
        if event.key().to_string() != "Enter" {
            return;
        }
        commit_level();
    };
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            Label { r#for: "{input_id}", "Tank level" }
            div { class: "flex flex-col items-center gap-4",
                div { class: "flex h-40 justify-center",
                    Slider {
                        value,
                        on_value_change: value_change_handler,
                        min: min_level_value,
                        max: max_level_value,
                        orientation: Orientation::Vertical,
                        thumb_labels,
                    }
                }
                Input {
                    id: "{input_id}",
                    class: "w-12 text-center tabular-nums",
                    r#type: "text",
                    inputmode: "decimal",
                    value: value_2,
                    oninput: move |event: FormEvent| slider.handle_input_change(&event, 0),
                    onblur: move |_| commit_level(),
                    onkeydown: commit_on_enter,
                }
            }
        }
    }
}
