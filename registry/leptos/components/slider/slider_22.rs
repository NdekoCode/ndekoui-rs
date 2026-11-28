use leptos::prelude::*;
use ndekoui_leptos::Orientation;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

/// One thumb on an upright track.
#[component]
pub fn Slider22() -> impl IntoView {
    let default_value = vec![5.0];
    let thumb_labels = vec!["Gain".to_string()];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Gain"</Label>
            <div class="flex h-40 justify-center">
                <Slider
                    default_value=default_value
                    max=10.0
                    orientation=Orientation::Vertical
                    thumb_labels=thumb_labels
                />
            </div>
        </div>
    }
}
