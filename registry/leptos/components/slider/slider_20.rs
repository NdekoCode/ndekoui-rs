use leptos::prelude::*;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};
use ndekoui_leptos::slider::SliderChangeReason;

use super::parts::sliding_figure::{Readout, SlidingFigure, readout_after, readout_of, slides_on};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const MIN_CREDITS: f64 = 0.0;
const MAX_CREDITS: f64 = 200.0;
const CREDIT_STEP: f64 = 5.0;
const INITIAL_CREDITS: f64 = 100.0;

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn figure_text(value: f64) -> String {
    value.to_string()
}

fn stepped_readout(current: Readout, step: f64) -> Readout {
    let next_value = current.value + step;
    let credits = next_value.clamp(MIN_CREDITS, MAX_CREDITS);
    readout_after(current, credits, true)
}

/// Monthly credits set by dragging or by minus and plus buttons.
#[component]
pub fn Slider20() -> impl IntoView {
    let readout = RwSignal::new(readout_of(INITIAL_CREDITS));
    let is_at_min = Signal::derive(move || readout.get().value == MIN_CREDITS);
    let is_at_max = Signal::derive(move || readout.get().value == MAX_CREDITS);
    let slider_value = Signal::derive(move || vec![readout.get().value]);
    let thumb_labels = vec!["Credits a month".to_string()];
    let change_credits = move |(values, reason): (Vec<f64>, SliderChangeReason)| {
        let next_value = first_value_of(&values);
        let should_slide = slides_on(reason);
        readout.update(|current| *current = readout_after(*current, next_value, should_slide));
    };
    let decrease_credits =
        move |_| readout.update(|current| *current = stepped_readout(*current, -CREDIT_STEP));
    let increase_credits =
        move |_| readout.update(|current| *current = stepped_readout(*current, CREDIT_STEP));
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label class="gap-1 tabular-nums">
                <span class="relative flex" aria-hidden="true">
                    <SlidingFigure readout=readout class="flex" text=figure_text />
                </span>
                <span>"credits a month"</span>
            </Label>
            <div class="flex items-center gap-4">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Icon
                    on_click=decrease_credits
                    disabled=is_at_min
                    focusable_when_disabled=true
                    attr:aria-label="Remove 5 credits"
                >
                    <MinusIcon />
                </Button>
                <Slider
                    class="grow"
                    value=slider_value
                    on_value_change_details=change_credits
                    min=MIN_CREDITS
                    max=MAX_CREDITS
                    step=CREDIT_STEP
                    thumb_labels=thumb_labels
                />
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Icon
                    on_click=increase_credits
                    disabled=is_at_max
                    focusable_when_disabled=true
                    attr:aria-label="Add 5 credits"
                >
                    <PlusIcon />
                </Button>
            </div>
        </div>
    }
}
