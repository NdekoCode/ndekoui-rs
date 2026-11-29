use leptos::prelude::*;

use crate::components::hooks::use_slider_with_input::{
    SliderWithInputOptions, use_slider_with_input,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const MIN_DISTANCE: i32 = 0;

const MAX_DISTANCE: i32 = 200;

/// A distance range with a number field at each end.
#[component]
pub fn Slider19() -> impl IntoView {
    let slider = use_slider_with_input(SliderWithInputOptions {
        min_value: f64::from(MIN_DISTANCE),
        max_value: f64::from(MAX_DISTANCE),
        initial_value: Some(vec![50.0, 150.0]),
        default_value: None,
    });
    let slider_value = slider.slider_value;
    let input_values = slider.input_values;
    let value_change_handler = move |value: Vec<f64>| slider.handle_slider_change(value);
    let value = Signal::derive(move || input_values.get()[0].clone());
    let min_distance_value = f64::from(MIN_DISTANCE);
    let max_distance_value = f64::from(MAX_DISTANCE);
    let thumb_labels = vec![
        "Minimum distance".to_string(),
        "Maximum distance".to_string(),
    ];
    let value_2 = Signal::derive(move || input_values.get()[1].clone());
    let commit_input = move |index: usize| {
        slider.validate_and_update_value(&input_values.get_untracked()[index], index)
    };
    let commit_on_enter = move |event: leptos::ev::KeyboardEvent, index: usize| {
        if event.key() != "Enter" {
            return;
        }
        commit_input(index);
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Distance in km"</Label>
            <div class="flex items-center gap-4">
                <Input
                    class="w-12 shrink-0 tabular-nums"
                    attr:r#type="text"
                    attr:inputmode="decimal"
                    value=value
                    on:input=move |event| slider.handle_input_change(&event, 0)
                    on:blur=move |_| commit_input(0)
                    on:keydown=move |event: leptos::ev::KeyboardEvent| commit_on_enter(event, 0)
                    attr:aria-label="Minimum distance"
                />
                <Slider
                    class="grow"
                    value=slider_value
                    on_value_change=value_change_handler
                    min=min_distance_value
                    max=max_distance_value
                    thumb_labels=thumb_labels
                />
                <Input
                    class="w-12 shrink-0 tabular-nums"
                    attr:r#type="text"
                    attr:inputmode="decimal"
                    value=value_2
                    on:input=move |event| slider.handle_input_change(&event, 1)
                    on:blur=move |_| commit_input(1)
                    on:keydown=move |event: leptos::ev::KeyboardEvent| commit_on_enter(event, 1)
                    attr:aria-label="Maximum distance"
                />
            </div>
        </div>
    }
}
