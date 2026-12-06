use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::RotateCcwIcon;
use ndekoui_leptos::use_id;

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
fn AxisSlider(name: &'static str, start_offset: Vec<f64>) -> impl IntoView {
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
    let offset_text = Signal::derive(move || input_values.with(|values| first_text_of(values)));
    let thumb_labels = vec![format!("{name} position")];
    let commit_offset = move || {
        let typed = input_values.with_untracked(|values| first_text_of(values));
        slider.validate_and_update_value(&typed, 0);
    };
    let commit_on_enter = move |event: ev::KeyboardEvent| {
        if event.key() != "Enter" {
            return;
        }
        commit_offset();
    };
    view! {
        <div class="flex items-center gap-3">
            <Label attr:r#for=input_id.clone() class="text-muted-foreground w-3 text-xs">
                {name}
            </Label>
            <Slider
                class="grow **:data-index:rounded-[5px]"
                value=slider_value
                on_value_change=change_slider
                min=MIN_OFFSET
                max=MAX_OFFSET
                thumb_labels=thumb_labels
            />
            <Input
                id=input_id
                class="w-12 shrink-0 tabular-nums"
                attr:r#type="text"
                attr:inputmode="decimal"
                value=offset_text
                on:input=move |event| slider.handle_input_change(&event, 0)
                on:blur=move |_| commit_offset()
                on:keydown=commit_on_enter
            />
        </div>
    }
}

/// Three axis sliders, each with its field, and a button that puts them
/// all back at zero.
#[component]
pub fn Slider25() -> impl IntoView {
    let reset_count = RwSignal::new(0);
    let reset_position = move |_: ev::MouseEvent| reset_count.update(|count| *count += 1);
    // A reset draws the sliders again, as React's key change remounts them.
    let axes = move || {
        let has_been_reset = reset_count.get() > 0;
        let axes = AXES.iter().map(move |axis| {
            let start_offset = start_offset_of(axis, has_been_reset);
            view! { <AxisSlider name=axis.name start_offset=start_offset /> }
        });
        axes.collect_view()
    };
    view! {
        <fieldset class="flex w-full max-w-xs flex-col gap-4">
            <legend class="mb-4 text-[13px] font-medium">"Object position"</legend>
            <div class="flex flex-col gap-2">{axes}</div>
            <Button variant=ButtonVariant::Outline class="w-full" on_click=reset_position>
                <RotateCcwIcon class="-ms-1 opacity-60" />
                "Reset position"
            </Button>
        </fieldset>
    }
}
