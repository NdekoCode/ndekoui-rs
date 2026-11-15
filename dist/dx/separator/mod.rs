use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::separator::Separator as SeparatorPrimitive;

const SEPARATOR: &str = "bg-border shrink-0 data-[orientation=horizontal]:h-(--hairline) data-[orientation=horizontal]:w-full data-[orientation=vertical]:w-(--hairline) data-[orientation=vertical]:self-stretch";

/// A line one device pixel thick, across the page or down it. Its other
/// attributes reach the `<div>` through `attributes`.
#[component]
pub fn Separator(
    #[props(default)] orientation: Orientation,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SEPARATOR, &caller_classes]);

    rsx! {
        SeparatorPrimitive {
            orientation,
            class: classes,
            attributes,
            "data-slot": "separator",
        }
    }
}
