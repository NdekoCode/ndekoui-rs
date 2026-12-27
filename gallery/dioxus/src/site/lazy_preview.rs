use dioxus::prelude::*;

use super::near_screen::use_near_screen;
use super::preview_stage::PreviewStage;

#[component]
pub fn LazyPreview(class: String, children: Element) -> Element {
    let near_screen = use_near_screen();
    let is_near = near_screen.is_near.cloned();
    if is_near {
        return rsx! {
            PreviewStage { class, {children} }
        };
    }
    rsx! {
        div {
            id: "{near_screen.region_id}",
            class: "{class}",
            "data-part-waiting": true,
        }
    }
}
