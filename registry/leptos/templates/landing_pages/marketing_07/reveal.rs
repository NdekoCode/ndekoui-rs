use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::visibility::use_seen;

use crate::components::ui::settle::Settle;

/// A section's content that settles in, item after item, the first time it
/// comes on screen.
#[component]
pub fn Reveal(class: &'static str, group_class: &'static str, children: Children) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let is_seen = use_seen(node);
    view! {
        <div node_ref=node class=class>
            <Settle is_shown=is_seen class=group_class>
                {children()}
            </Settle>
        </div>
    }
}
