use dioxus::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

/// A dimmed slider and label that cannot be moved.
#[component]
pub fn Slider02() -> Element {
    let default_value = vec![25.0];
    let thumb_labels = vec!["Brightness".to_string()];
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            Label { class: "opacity-50", "Brightness" }
            Slider { default_value, disabled: true, thumb_labels }
        }
    }
}
