use leptos::prelude::*;
use ndekoui_leptos::Orientation;
use ndekoui_leptos::use_id;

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
pub fn Slider23() -> impl IntoView {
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
    let min_level_value = f64::from(MIN_LEVEL);
    let max_level_value = f64::from(MAX_LEVEL);
    let thumb_labels = vec!["Tank level".to_string()];
    let value = Signal::derive(move || input_values.get()[0].clone());
    let commit_level =
        move || slider.validate_and_update_value(&input_values.get_untracked()[0], 0);
    let commit_on_enter = move |event: leptos::ev::KeyboardEvent| {
        if event.key() != "Enter" {
            return;
        }
        commit_level();
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label attr:r#for=input_id.clone()>"Tank level"</Label>
            <div class="flex flex-col items-center gap-4">
                <div class="flex h-40 justify-center">
                    <Slider
                        value=slider_value
                        on_value_change=value_change_handler
                        min=min_level_value
                        max=max_level_value
                        orientation=Orientation::Vertical
                        thumb_labels=thumb_labels
                    />
                </div>
                <Input
                    id=input_id.clone()
                    class="w-12 text-center tabular-nums"
                    attr:r#type="text"
                    attr:inputmode="decimal"
                    value=value
                    on:input=move |event| slider.handle_input_change(&event, 0)
                    on:blur=move |_| commit_level()
                    on:keydown=commit_on_enter
                />
            </div>
        </div>
    }
}
