use dioxus::prelude::*;

#[component]
pub fn ByWidth(narrow: Element, wide: Element) -> Element {
    rsx! {
        div { class: "@container w-full",
            div { class: "@xl:hidden", {narrow} }
            div { class: "@max-xl:hidden", {wide} }
        }
    }
}
