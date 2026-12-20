use dioxus::prelude::*;
use ndekoui_core::Orientation;

#[component]
pub fn Separator(
    #[props(default)] orientation: Orientation,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let orientation_name = orientation.as_str();

    rsx! {
        div {
            role: "separator",
            "aria-orientation": orientation_name,
            "data-orientation": orientation_name,
            class,
            ..attributes,
        }
    }
}
