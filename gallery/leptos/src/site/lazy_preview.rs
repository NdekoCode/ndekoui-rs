//! A stage that draws its item only once it comes near the window, then
//! keeps it. A page of the catalogue holds every item of a group, and a
//! gallery is one program, so what stands far below costs nothing until it
//! is about to show. Until then a bare box holds the stage's place.

use leptos::html::Div;
use leptos::prelude::*;

use super::near_screen::use_near_screen;
use super::preview_stage::PreviewStage;

#[component]
pub fn LazyPreview(
    /// The stage's classes, which the box that waits for it wears too.
    #[prop(into)]
    class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let region = NodeRef::<Div>::new();
    let is_near = use_near_screen(region);
    let class = StoredValue::new(class);
    let children = StoredValue::new(children);
    let waiting_box = move || view! { <div node_ref=region class=class.get_value()></div> };
    view! {
        <Show when=move || is_near.get() fallback=waiting_box>
            <PreviewStage class=class
                .get_value()>{children.with_value(|children| children())}</PreviewStage>
        </Show>
    }
}
