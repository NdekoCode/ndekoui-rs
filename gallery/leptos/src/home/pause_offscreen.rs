//! A region of a page whose looping animations hold still while it is off
//! screen, as `app/_site/pause-offscreen.tsx` draws it.

use leptos::html::Div;
use leptos::prelude::*;

use crate::site::offscreen_pause::{offscreen_attribute_of, use_offscreen_pause};

#[component]
pub fn PauseOffscreen(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    let region = NodeRef::<Div>::new();
    let is_in_view = use_offscreen_pause(region);
    let offscreen = move || offscreen_attribute_of(is_in_view.get());
    view! {
        <div node_ref=region data-offscreen=offscreen class=class>
            {children()}
        </div>
    }
}
