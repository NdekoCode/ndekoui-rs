//! The headless separator: Base UI's `Separator`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::Orientation;
//! use ndekoui_leptos::separator::Separator as SeparatorPrimitive;
//!
//! view! { <SeparatorPrimitive orientation=Orientation::Vertical /> }
//! ```

use leptos::prelude::*;
use ndekoui_core::Orientation;

/// Base UI's `Separator`: a `<div>` that screen readers announce as a
/// separator, with its orientation in `aria-orientation` and
/// `data-orientation`. Other attributes reach it through `attr:`.
#[component]
pub fn Separator(
    /// Which way the line lies.
    #[prop(into, optional)]
    orientation: Signal<Orientation>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let orientation_name = move || {
        let current = orientation.get();
        current.as_str()
    };

    view! {
        <div
            role="separator"
            aria-orientation=orientation_name
            data-orientation=orientation_name
            class=move || class.get()
        ></div>
    }
}
