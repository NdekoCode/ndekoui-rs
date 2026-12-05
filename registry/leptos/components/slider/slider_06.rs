use leptos::prelude::*;
use ndekoui_leptos::number_format::{MeasureUnit, NumberFormatOptions, NumberStyle};

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const GIGABYTES: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Unit(MeasureUnit::Gigabyte),
    ..NumberFormatOptions::new()
};

/// A storage limit with its minimum, middle and maximum below.
#[component]
pub fn Slider06() -> impl IntoView {
    let default_value = vec![15.0];
    let thumb_labels = vec!["Storage limit".to_string()];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Storage limit"</Label>
            <div class="flex flex-col gap-2">
                <Slider
                    default_value=default_value
                    min=5.0
                    max=35.0
                    format=GIGABYTES
                    thumb_labels=thumb_labels
                />
                <span
                    class="text-muted-foreground flex w-full items-center justify-between gap-1 text-xs font-medium tabular-nums"
                    aria-hidden="true"
                >
                    <span>"5 GB"</span>
                    <span>"20 GB"</span>
                    <span>"35 GB"</span>
                </span>
            </div>
        </div>
    }
}
