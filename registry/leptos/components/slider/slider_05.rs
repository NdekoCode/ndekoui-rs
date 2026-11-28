use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const NARROW_THUMB: &str = concat!(
    "**:data-index:h-6 **:data-index:w-2.5 **:data-index:rounded-full ",
    "**:data-index:border-[3px] **:data-index:border-card **:data-index:bg-primary **:data-index:shadow-none",
);

/// A tall, narrow brand thumb carved out of the surface.
#[component]
pub fn Slider05() -> impl IntoView {
    let default_value = vec![25.0];
    let thumb_labels = vec!["Blur radius".to_string()];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Blur radius"</Label>
            <Slider default_value=default_value thumb_labels=thumb_labels class=NARROW_THUMB />
        </div>
    }
}
