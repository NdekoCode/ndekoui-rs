#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};
use ndekoui_dioxus::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};
use ndekoui_dioxus::number_field::{
    NumberField as NumberFieldPrimitive, NumberFieldChangeReason, NumberFieldDecrement,
    NumberFieldGroup, NumberFieldIncrement, NumberFieldInput,
};
pub use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};

const GROUP: &str = "flex h-8 items-stretch overflow-hidden data-disabled:pointer-events-none data-disabled:opacity-50";

const GROUP_FOCUS: &str = "focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const STEP_BUTTON: &str = "text-muted-foreground hover:bg-foreground/[0.03] hover:text-foreground flex aspect-square h-full shrink-0 cursor-pointer items-center justify-center outline-none transition-colors select-none active:bg-foreground/[0.06] data-disabled:pointer-events-none data-disabled:opacity-50";

const SEPARATOR: &str = "bg-foreground/12 dark:bg-foreground/15 w-(--hairline) shrink-0";

const INPUT: &str =
    "h-full min-w-0 flex-1 bg-transparent px-2.5 text-center tabular-nums outline-none";

const SCRUB: &str = "cursor-ew-resize touch-none select-none decoration-foreground/30 decoration-dotted underline-offset-4 hover:underline";

const ERROR: &str = "text-destructive-ink text-xs transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-0.5 starting:opacity-0 motion-reduce:transition-none";

const PIXELS_PER_STEP: f64 = 4.0;

const PRECISION: f64 = 1_000_000.0;

const STILL: DragLimits = DragLimits::Sides(BoxSides {
    left: Some(0.0),
    right: Some(0.0),
    top: None,
    bottom: None,
});

fn within(value: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let raised = min.map_or(value, |min| value.max(min));
    max.map_or(raised, |max| raised.min(max))
}

fn scrubbed_of(start: f64, offset: f64, step: f64) -> f64 {
    let steps = (offset / PIXELS_PER_STEP).round();
    let moved = start + steps * step;
    (moved * PRECISION).round() / PRECISION
}

#[component]
pub fn NumberField(
    #[props(into)] label: String,
    #[props(into)] description: Option<String>,
    #[props(into)] error: Option<String>,
    value: Option<f64>,
    #[props(default)] default_value: f64,
    min: Option<f64>,
    max: Option<f64>,
    #[props(default = 1.0)] step: f64,
    #[props(default)] format: NumberFormatOptions,
    #[props(default)] disabled: bool,
    on_value_change: Option<EventHandler<Option<f64>>>,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut own_value = use_signal(|| Some(default_value));
    let current = value.or(own_value());
    let mut latest = use_hook(|| CopyValue::new(current));
    latest.set(current);
    let mut start = use_hook(|| CopyValue::new(0.0_f64));
    let commit = use_callback(move |next: Option<f64>| {
        own_value.set(next);
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(next);
        }
    });
    let on_start = use_callback(move |_: PanInfo| {
        let held = latest.cloned();
        start.set(held.or(min).unwrap_or_default());
    });
    let on_drag = use_callback(move |info: PanInfo| {
        if disabled {
            return;
        }
        let scrubbed = scrubbed_of(start.cloned(), info.offset.x, step);
        let next = within(scrubbed, min, max);
        let is_new = latest.cloned() != Some(next);
        if is_new {
            commit.call(Some(next));
        }
    });
    let drag = use_drag(DragOptions {
        limits: STILL,
        elastic: DragElastic::Off,
        has_momentum: false,
        on_start: Some(on_start),
        on_drag: Some(on_drag),
        ..DragOptions::new(Some(DragDirection::X))
    });
    let has_error = error.is_some();
    let group_class = cn(&[CONTROL_RECIPE, GROUP, GROUP_FOCUS]);
    let more_label = format!("Increase {label}");
    let less_label = format!("Decrease {label}");
    let change = move |(next, _reason): (Option<f64>, NumberFieldChangeReason)| commit.call(next);
    rsx! {
        Field { class, disabled, invalid: has_error,
            FieldLabel {
                span {
                    "data-ndekoui-drag": drag.mark(),
                    onmounted: move |event| drag.on_mounted(event),
                    class: SCRUB,
                    "{label}"
                }
            }
            NumberFieldPrimitive {
                value: current,
                min,
                max,
                step,
                format,
                on_value_change: change,
                NumberFieldGroup { class: group_class,
                    NumberFieldDecrement { class: STEP_BUTTON, aria_label: less_label,
                        MinusIcon { class: "size-4" }
                    }
                    span { class: SEPARATOR, "aria-hidden": "true" }
                    NumberFieldInput { class: INPUT }
                    span { class: SEPARATOR, "aria-hidden": "true" }
                    NumberFieldIncrement { class: STEP_BUTTON, aria_label: more_label,
                        PlusIcon { class: "size-4" }
                    }
                }
            }
            if let Some(description) = description {
                FieldDescription { "{description}" }
            }
            if let Some(error) = error {
                p { role: "alert", class: ERROR, "{error}" }
            }
        }
    }
}
