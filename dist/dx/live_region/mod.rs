use dioxus::prelude::*;

/// A line only screen readers hear: each new `message` is read out once,
/// whole, without moving focus.
#[component]
pub fn LiveRegion(
    /// What screen readers say.
    #[props(into)]
    message: String,
) -> Element {
    rsx! {
        p { "aria-live": "polite", "aria-atomic": "true", class: "sr-only", "{message}" }
    }
}
