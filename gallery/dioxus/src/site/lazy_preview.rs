//! A stage that draws its item only once it comes near the window, then
//! keeps it. A page of the catalogue holds every item of a group, and a
//! gallery is one program, so what stands far below costs nothing until it
//! is about to show. Until then a bare box holds the stage's place.

use dioxus::prelude::*;

use super::near_screen::use_near_screen;
use super::preview_stage::PreviewStage;

#[component]
pub fn LazyPreview(
    /// The stage's classes, which the box that waits for it wears too.
    class: String,
    children: Element,
) -> Element {
    let near_screen = use_near_screen();
    let is_near = near_screen.is_near.cloned();
    if is_near {
        return rsx! {
            PreviewStage { class, {children} }
        };
    }
    rsx! {
        div { id: "{near_screen.region_id}", class: "{class}" }
    }
}
