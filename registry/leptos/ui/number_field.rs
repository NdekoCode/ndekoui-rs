#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};
use ndekoui_leptos::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};
use ndekoui_leptos::number_field::{
    NumberField as NumberFieldPrimitive, NumberFieldChangeReason, NumberFieldDecrement,
    NumberFieldGroup, NumberFieldIncrement, NumberFieldInput,
};
pub use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};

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
    #[prop(into)] label: String,
    #[prop(into, optional)] description: MaybeProp<String>,
    #[prop(into, optional)] error: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<f64>,
    #[prop(optional)] default_value: f64,
    #[prop(optional)] min: Option<f64>,
    #[prop(optional)] max: Option<f64>,
    #[prop(optional, default = 1.0)] step: f64,
    #[prop(optional)] format: NumberFormatOptions,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_value_change: Option<Callback<Option<f64>>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let own_value = RwSignal::new(Some(default_value));
    let current = Signal::derive(move || {
        let held = value.get();
        held.or_else(|| own_value.get())
    });
    let start = StoredValue::new(0.0_f64);
    let commit = Callback::new(move |next: Option<f64>| {
        own_value.set(next);
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    });
    let on_start = move |_: PanInfo| {
        let held = current.get_untracked();
        start.set_value(held.or(min).unwrap_or_default());
    };
    let on_drag = move |info: PanInfo| {
        if disabled.get_untracked() {
            return;
        }
        let scrubbed = scrubbed_of(start.get_value(), info.offset.x, step);
        let next = within(scrubbed, min, max);
        let is_new = current.get_untracked() != Some(next);
        if is_new {
            commit.run(Some(next));
        }
    };
    let drag = use_drag(DragOptions {
        limits: STILL,
        elastic: DragElastic::Off,
        has_momentum: false,
        on_start: Some(Callback::new(on_start)),
        on_drag: Some(Callback::new(on_drag)),
        ..DragOptions::new(Some(DragDirection::X))
    });
    let has_error = Signal::derive(move || error.get().is_some());
    let group_class = cn(&[CONTROL_RECIPE, GROUP, GROUP_FOCUS]);
    let more_label = format!("Increase {label}");
    let less_label = format!("Decrease {label}");
    let change = move |(next, _reason): (Option<f64>, NumberFieldChangeReason)| commit.run(next);
    let description_line = move || {
        let text = description.get()?;
        let line = view! { <FieldDescription>{text}</FieldDescription> };
        Some(line)
    };
    let error_line = move || {
        let text = error.get()?;
        let line = view! {
            <p role="alert" class=ERROR>
                {text}
            </p>
        };
        Some(line)
    };
    let held_value = MaybeProp::derive(move || current.get());
    view! {
        <Field class=class disabled=disabled invalid=has_error>
            <FieldLabel>
                <span node_ref=drag.node() class=SCRUB>
                    {label}
                </span>
            </FieldLabel>
            <NumberFieldPrimitive
                value=held_value
                nostrip:min=min
                nostrip:max=max
                step=step
                format=format
                on_value_change=change
            >
                <NumberFieldGroup class=group_class>
                    <NumberFieldDecrement class=STEP_BUTTON aria_label=less_label>
                        <MinusIcon class="size-4" />
                    </NumberFieldDecrement>
                    <span class=SEPARATOR aria-hidden="true"></span>
                    <NumberFieldInput class=INPUT />
                    <span class=SEPARATOR aria-hidden="true"></span>
                    <NumberFieldIncrement class=STEP_BUTTON aria_label=more_label>
                        <PlusIcon class="size-4" />
                    </NumberFieldIncrement>
                </NumberFieldGroup>
            </NumberFieldPrimitive>
            {description_line}
            {error_line}
        </Field>
    }
}
