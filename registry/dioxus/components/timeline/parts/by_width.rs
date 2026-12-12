use dioxus::prelude::*;

/// A timeline takes its orientation as a prop, so a piece that lies along
/// a line draws both and its own width decides which one shows: under
/// 576px four columns do not fit, and the list stacks.
#[component]
pub fn ByWidth(narrow: Element, wide: Element) -> Element {
    rsx! {
        div { class: "@container w-full",
            div { class: "@xl:hidden", {narrow} }
            div { class: "@max-xl:hidden", {wide} }
        }
    }
}
