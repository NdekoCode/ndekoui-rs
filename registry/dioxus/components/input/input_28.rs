use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};
use ndekoui_dioxus::number_field::{
    NumberField, NumberFieldChangeReason, NumberFieldDecrement, NumberFieldGroup,
    NumberFieldIncrement, NumberFieldInput,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::field::{Field, FieldLabel};

const INITIAL_STORAGE: f64 = 2048.0;

const DIGIT_SHIFT_PX: f64 = 8.0;

const STEP_SLIDE_MS: u32 = 180;

const STEP_SLIDE_EASING: &str = "cubic-bezier(0.2, 0, 0, 1)";

const GROUP_LOOK: &str = "flex h-8 items-stretch overflow-hidden";

const GROUP_FOCUS: &str = "focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const GROUP_DISABLED: &str = "data-disabled:pointer-events-none data-disabled:opacity-50";

const STEP_BUTTON: &str = "text-muted-foreground hover:bg-foreground/[0.03] hover:text-foreground flex aspect-square h-full shrink-0 cursor-pointer items-center justify-center outline-none transition-colors select-none data-disabled:pointer-events-none data-disabled:opacity-50";

const SEPARATOR: &str = "bg-foreground/12 dark:bg-foreground/15 w-(--hairline) shrink-0";

const INPUT: &str =
    "h-full min-w-0 flex-1 bg-transparent px-2.5 text-center tabular-nums outline-none";

/// Plays the slide on the input whose mark arrives, unless the slide of the
/// last step still plays there. The keyframes and the options arrive as
/// JSON.
const STEP_SLIDE: &str = r#"
const [mark, keyframes, options] = await dioxus.recv();
const input = document.querySelector(`[data-ndekoui-step-slide="${mark}"]`);
if (input) {
  const isSliding = input.ndekouiStepSlide?.playState === "running";
  if (!isSliding) {
    input.ndekouiStepSlide = input.animate(JSON.parse(keyframes), JSON.parse(options));
  }
}
"#;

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

/// The input's mark, and the slide it plays when a step changes its value.
#[derive(Clone, Copy)]
struct StepSlide {
    previous_value: CopyValue<Option<f64>>,
    should_reduce_motion: ReadSignal<bool>,
    is_mounted: Signal<bool>,
}

impl StepSlide {
    /// The input's `data-ndekoui-step-slide`: it comes once the page has the
    /// input, so the server render matches React's.
    fn mark_of(self, mark: &str) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        Some(mark.to_string())
    }

    /// The number slides in from above or below when a stepper or an arrow
    /// key changes it, and not while the last slide still plays.
    fn slide_on_step(self, mark: &str, value: Option<f64>, reason: NumberFieldChangeReason) {
        let mut previous_value = self.previous_value;
        let previous = previous_value.cloned();
        previous_value.set(value);
        let is_step = is_step_reason(reason);
        if !is_step {
            return;
        }
        let direction = direction_of(previous, value);
        let should_reduce_motion = *self.should_reduce_motion.peek();
        let entering = entering_frame_of(direction, should_reduce_motion);
        let settled = settled_frame_of(should_reduce_motion);
        let keyframes = format!("[{entering},{settled}]");
        let options = format!(r#"{{"duration":{STEP_SLIDE_MS},"easing":"{STEP_SLIDE_EASING}"}}"#);
        let script = document::eval(STEP_SLIDE);
        let _ = script.send((mark, keyframes, options));
    }
}

fn use_step_slide(initial_value: f64) -> StepSlide {
    let previous_value = use_hook(|| CopyValue::new(Some(initial_value)));
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_mounted = use_signal(|| false);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || is_mounted.set(true));
    StepSlide {
        previous_value,
        should_reduce_motion,
        is_mounted,
    }
}

/// A number field for a storage size in gigabytes, with a stepper on each
/// side. A step slides the number up or down.
#[component]
pub fn Input28() -> Element {
    let mark = use_id();
    let step_slide = use_step_slide(INITIAL_STORAGE);
    let input_mark = step_slide.mark_of(&mark);
    let group_class = cn(&[CONTROL_RECIPE, GROUP_LOOK, GROUP_FOCUS, GROUP_DISABLED]);
    let slide_on_step = move |(value, reason): (Option<f64>, NumberFieldChangeReason)| {
        step_slide.slide_on_step(&mark, value, reason);
    };
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Storage in GB" }
            NumberField {
                default_value: INITIAL_STORAGE,
                min: 0.0,
                on_value_change: slide_on_step,
                NumberFieldGroup { class: group_class,
                    NumberFieldDecrement { class: STEP_BUTTON, aria_label: "Decrease storage",
                        MinusIcon { class: "size-4" }
                    }
                    span { class: SEPARATOR, aria_hidden: "true" }
                    NumberFieldInput { class: INPUT, "data-ndekoui-step-slide": input_mark }
                    span { class: SEPARATOR, aria_hidden: "true" }
                    NumberFieldIncrement { class: STEP_BUTTON, aria_label: "Increase storage",
                        PlusIcon { class: "size-4" }
                    }
                }
            }
        }
    }
}
