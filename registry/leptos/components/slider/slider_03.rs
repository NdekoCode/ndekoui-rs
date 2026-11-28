use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

/// A slider that steps by ten with a softly squared thumb.
#[component]
pub fn Slider03() -> impl IntoView {
    let default_value = vec![20.0];
    let thumb_labels = vec!["Grid spacing".to_string()];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Grid spacing"</Label>
            <Slider
                default_value=default_value
                max=100.0
                step=10.0
                thumb_labels=thumb_labels
                class="**:data-index:rounded-[5px]"
            />
        </div>
    }
}
