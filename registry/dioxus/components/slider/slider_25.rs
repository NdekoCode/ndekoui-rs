use dioxus::prelude::*;
use ndekoui_dioxus::icons::RotateCcwIcon;
use ndekoui_dioxus::use_id;

use crate::components::hooks::use_slider_with_input::{
    SliderWithInputOptions, use_slider_with_input,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

struct Axis {
    name: &'static str,
    initial_offset: f64,
}

const AXES: [Axis; 3] = [
    Axis {
        name: "X",
        initial_offset: -2.0,
    },
    Axis {
        name: "Y",
        initial_offset: 4.0,
    },
    Axis {
        name: "Z",
        initial_offset: 2.0,
    },
];

const MIN_OFFSET: f64 = -10.0;

const MAX_OFFSET: f64 = 10.0;

const DEFAULT_OFFSET: f64 = 0.0;

/// Where an axis starts: its own offset at first, the default once the
/// position has been reset.
fn start_offset_of(axis: &Axis, has_been_reset: bool) -> Vec<f64> {
    if has_been_reset {
        return vec![DEFAULT_OFFSET];
    }
    vec![axis.initial_offset]
}

fn first_text_of(values: &[String]) -> String {
    let first = values.first();
    first.cloned().unwrap_or_default()
}

/// One axis: its name, a slider and a field kept in step.
#[component]
fn AxisSlider(name: &'static str, start_offset: Vec<f64>) -> Element {
    let input_id = use_id();
    let slider = use_slider_with_input(SliderWithInputOptions {
        min_value: MIN_OFFSET,
        max_value: MAX_OFFSET,
        initial_value: Some(start_offset),
        default_value: Some(vec![DEFAULT_OFFSET]),
    });
    let slider_value = slider.slider_value;
    let input_values = slider.input_values;
    let change_slider = move |value: Vec<f64>| slider.handle_slider_change(value);
    let offset_text = first_text_of(&input_values());
    let thumb_labels = vec![format!("{name} position")];
    let commit_offset = move || {
        let typed = first_text_of(&input_values());
        slider.validate_and_update_value(&typed, 0);
    };
    let commit_on_enter = move |event: KeyboardEvent| {
        if event.key().to_string() != "Enter" {
            return;
        }
        commit_offset();
    };
    rsx! {
        div { class: "flex items-center gap-3",
            Label {
                r#for: "{input_id}",
                class: "text-muted-foreground w-3 text-xs",
                "{name}"
            }
            Slider {
                class: "grow **:data-index:rounded-[5px]",
                value: slider_value(),
                on_value_change: change_slider,
                min: MIN_OFFSET,
                max: MAX_OFFSET,
                thumb_labels,
            }
            Input {
                id: "{input_id}",
                class: "w-12 shrink-0 tabular-nums",
                r#type: "text",
                inputmode: "decimal",
                value: offset_text,
                oninput: move |event: FormEvent| slider.handle_input_change(&event, 0),
                onblur: move |_| commit_offset(),
                onkeydown: commit_on_enter,
            }
        }
    }
}

/// Three axis sliders, each with its field, and a button that puts them
/// all back at zero.
#[component]
pub fn Slider25() -> Element {
    let mut reset_count = use_signal(|| 0);
    let count = reset_count();
    let has_been_reset = count > 0;
    let reset_position = move |_: MouseEvent| reset_count += 1;
    rsx! {
        fieldset { class: "flex w-full max-w-xs flex-col gap-4",
            legend { class: "mb-4 text-[13px] font-medium", "Object position" }
            div { class: "flex flex-col gap-2",
                for axis in AXES.iter() {
                    AxisSlider {
                        key: "{axis.name}-{count}",
                        name: axis.name,
                        start_offset: start_offset_of(axis, has_been_reset),
                    }
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                class: "w-full",
                onclick: reset_position,
                RotateCcwIcon { class: "-ms-1 opacity-60" }
                "Reset position"
            }
        }
    }
}
