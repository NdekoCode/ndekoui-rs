use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};
use ndekoui_leptos::number_field::{
    NumberField, NumberFieldChangeReason, NumberFieldDecrement, NumberFieldGroup,
    NumberFieldIncrement, NumberFieldInput,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::field::{Field, FieldLabel};

const INITIAL_STORAGE: f64 = 2048.0;

const DIGIT_SHIFT_PX: f64 = 8.0;

const STEP_SLIDE_MS: u32 = 180;

const STEP_SLIDE_EASING: &str = "cubic-bezier(0.2, 0, 0, 1)";

const RUNNING: &str = "running";

const GROUP_LOOK: &str = "flex h-8 items-stretch overflow-hidden";

const GROUP_FOCUS: &str = "focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const GROUP_DISABLED: &str = "data-disabled:pointer-events-none data-disabled:opacity-50";

const STEP_BUTTON: &str = "text-muted-foreground hover:bg-foreground/[0.03] hover:text-foreground flex aspect-square h-full shrink-0 cursor-pointer items-center justify-center outline-none transition-colors select-none data-disabled:pointer-events-none data-disabled:opacity-50";

const SEPARATOR: &str = "bg-foreground/12 dark:bg-foreground/15 w-(--hairline) shrink-0";

const INPUT: &str =
    "h-full min-w-0 flex-1 bg-transparent px-2.5 text-center tabular-nums outline-none";

fn is_step_reason(reason: NumberFieldChangeReason) -> bool {
    let is_increment = reason == NumberFieldChangeReason::IncrementPress;
    let is_decrement = reason == NumberFieldChangeReason::DecrementPress;
    let is_keyboard = reason == NumberFieldChangeReason::Keyboard;
    is_increment || is_decrement || is_keyboard
}

fn direction_of(previous: Option<f64>, next: Option<f64>) -> f64 {
    let (Some(previous), Some(next)) = (previous, next) else {
        return 1.0;
    };
    if next < previous {
        return -1.0;
    }
    1.0
}

/// The first keyframe, written as JSON.
fn entering_frame_of(direction: f64, should_reduce_motion: bool) -> String {
    if should_reduce_motion {
        return r#"{"opacity":0}"#.to_string();
    }
    let offset = direction * DIGIT_SHIFT_PX;
    format!(r#"{{"opacity":0,"transform":"translateY({offset}px)"}}"#)
}

/// The last keyframe, written as JSON.
fn settled_frame_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return r#"{"opacity":1}"#;
    }
    r#"{"opacity":1,"transform":"translateY(0)"}"#
}

fn property_of(object: &JsValue, name: &str) -> Option<JsValue> {
    let key = JsValue::from_str(name);
    Reflect::get(object, &key).ok()
}

/// Whether the slide of the last step still plays.
fn is_running(slide: Option<&JsValue>) -> bool {
    let Some(slide) = slide else {
        return false;
    };
    let state = property_of(slide, "playState");
    let state = state.and_then(|state| state.as_string());
    state.as_deref() == Some(RUNNING)
}

/// `element.animate(keyframes, options)`, both written as JSON: the
/// animation it plays.
fn animate(element: &Element, keyframes: &str, options: &str) -> Option<JsValue> {
    let keyframes = JSON::parse(keyframes).ok()?;
    let options = JSON::parse(options).ok()?;
    let method = property_of(element, "animate")?;
    let method = method.dyn_into::<Function>().ok()?;
    method.call2(element, &keyframes, &options).ok()
}

/// The input, and the slide it plays when a step changes its value.
#[derive(Clone, Copy)]
struct StepSlide {
    input: NodeRef<html::Input>,
    slide: StoredValue<Option<JsValue>, LocalStorage>,
    previous_value: StoredValue<Option<f64>>,
    should_reduce_motion: Signal<bool>,
}

impl StepSlide {
    /// The number slides in from above or below when a stepper or an arrow
    /// key changes it, and not while the last slide still plays.
    fn slide_on_step(self, value: Option<f64>, reason: NumberFieldChangeReason) {
        let previous_value = self.previous_value.get_value();
        self.previous_value.set_value(value);
        let is_step = is_step_reason(reason);
        if !is_step {
            return;
        }
        let Some(input) = self.input.get_untracked() else {
            return;
        };
        let is_sliding = self.slide.with_value(|slide| is_running(slide.as_ref()));
        if is_sliding {
            return;
        }
        let direction = direction_of(previous_value, value);
        let should_reduce_motion = self.should_reduce_motion.get_untracked();
        let entering = entering_frame_of(direction, should_reduce_motion);
        let settled = settled_frame_of(should_reduce_motion);
        let keyframes = format!("[{entering},{settled}]");
        let options = format!(r#"{{"duration":{STEP_SLIDE_MS},"easing":"{STEP_SLIDE_EASING}"}}"#);
        let slide = animate(&input, &keyframes, &options);
        self.slide.set_value(slide);
    }
}

fn use_step_slide(initial_value: f64) -> StepSlide {
    StepSlide {
        input: NodeRef::new(),
        slide: StoredValue::new_local(None),
        previous_value: StoredValue::new(Some(initial_value)),
        should_reduce_motion: use_prefers_reduced_motion(),
    }
}

/// A number field for a storage size in gigabytes, with a stepper on each
/// side. A step slides the number up or down.
#[component]
pub fn Input28() -> impl IntoView {
    let step_slide = use_step_slide(INITIAL_STORAGE);
    let group_class = cn(&[CONTROL_RECIPE, GROUP_LOOK, GROUP_FOCUS, GROUP_DISABLED]);
    let slide_on_step = move |(value, reason): (Option<f64>, NumberFieldChangeReason)| {
        step_slide.slide_on_step(value, reason);
    };
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Storage in GB"</FieldLabel>
            <NumberField default_value=INITIAL_STORAGE min=0.0 on_value_change=slide_on_step>
                <NumberFieldGroup class=group_class>
                    <NumberFieldDecrement class=STEP_BUTTON aria_label="Decrease storage">
                        <MinusIcon class="size-4" />
                    </NumberFieldDecrement>
                    <span class=SEPARATOR aria-hidden="true"></span>
                    <NumberFieldInput node_ref=step_slide.input class=INPUT />
                    <span class=SEPARATOR aria-hidden="true"></span>
                    <NumberFieldIncrement class=STEP_BUTTON aria_label="Increase storage">
                        <PlusIcon class="size-4" />
                    </NumberFieldIncrement>
                </NumberFieldGroup>
            </NumberField>
        </Field>
    }
}
