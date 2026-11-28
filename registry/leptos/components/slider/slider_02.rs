use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

/// A dimmed slider and label that cannot be moved.
#[component]
pub fn Slider02() -> impl IntoView {
    let default_value = vec![25.0];
    let thumb_labels = vec!["Brightness".to_string()];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label class="opacity-50">"Brightness"</Label>
            <Slider default_value=default_value disabled=true thumb_labels=thumb_labels />
        </div>
    }
}
