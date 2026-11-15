//! The headless separator: Base UI's `Separator`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::Orientation;
//! use ndekoui_dioxus::separator::Separator as SeparatorPrimitive;
//!
//! rsx! { SeparatorPrimitive { orientation: Orientation::Vertical } }
//! ```

use dioxus::prelude::*;
use ndekoui_core::Orientation;

/// Base UI's `Separator`: a `<div>` that screen readers announce as a
/// separator, with its orientation in `aria-orientation` and
/// `data-orientation`. Other attributes reach it through `attributes`.
#[component]
pub fn Separator(
    /// Which way the line lies.
    #[props(default)]
    orientation: Orientation,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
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
