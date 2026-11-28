use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

/// One thumb on a thin track, with a label above.
#[component]
pub fn Slider01() -> impl IntoView {
    let default_value = vec![25.0];
    let thumb_labels = vec!["Opacity".to_string()];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Opacity"</Label>
            <Slider default_value=default_value thumb_labels=thumb_labels />
        </div>
    }
}
