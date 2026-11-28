use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

/// A thumb filled with the brand colour of the track.
#[component]
pub fn Slider04() -> impl IntoView {
    let default_value = vec![25.0];
    let thumb_labels = vec!["Saturation".to_string()];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Saturation"</Label>
            <Slider
                default_value=default_value
                thumb_labels=thumb_labels
                class="**:data-index:bg-primary"
            />
        </div>
    }
}
