use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

/// Two thumbs that pick a minimum and a maximum.
#[component]
pub fn Slider11() -> impl IntoView {
    let default_value = vec![20.0, 70.0];
    let thumb_labels = vec!["Minimum age".to_string(), "Maximum age".to_string()];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Age range"</Label>
            <Slider default_value=default_value step=10.0 thumb_labels=thumb_labels />
        </div>
    }
}
