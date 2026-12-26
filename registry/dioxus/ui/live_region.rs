use dioxus::prelude::*;

#[component]
pub fn LiveRegion(#[props(into)] message: String) -> Element {
    rsx! {
        p { "aria-live": "polite", "aria-atomic": "true", class: "sr-only", "{message}" }
    }
}
