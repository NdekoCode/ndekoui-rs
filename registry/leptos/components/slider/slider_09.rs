use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

/// Low and high written above the two ends of the track.
#[component]
pub fn Slider09() -> impl IntoView {
    let default_value = vec![50.0];
    let thumb_labels = vec!["Image quality".to_string()];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Image quality"</Label>
            <div class="flex flex-col gap-2">
                <span
                    class="text-muted-foreground flex w-full items-center justify-between gap-2 text-xs font-medium"
                    aria-hidden="true"
                >
                    <span>"Low"</span>
                    <span>"High"</span>
                </span>
                <Slider default_value=default_value step=10.0 thumb_labels=thumb_labels />
            </div>
        </div>
    }
}
