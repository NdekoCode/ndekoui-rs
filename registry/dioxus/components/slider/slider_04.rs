use dioxus::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

/// A thumb filled with the brand colour of the track.
#[component]
pub fn Slider04() -> Element {
    let default_value = vec![25.0];
    let thumb_labels = vec!["Saturation".to_string()];
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            Label { "Saturation" }
            Slider {
                default_value,
                thumb_labels,
                class: "**:data-index:bg-primary",
            }
        }
    }
}
