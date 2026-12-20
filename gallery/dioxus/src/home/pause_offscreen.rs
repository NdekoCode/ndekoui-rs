//! A region of a page whose looping animations hold still while it is off
//! screen, as `app/_site/pause-offscreen.tsx` draws it.

use dioxus::prelude::*;

use crate::site::offscreen_pause::{offscreen_attribute_of, use_offscreen_pause};

#[component]
pub fn PauseOffscreen(class: Option<&'static str>, children: Element) -> Element {
    let pause = use_offscreen_pause();
    let is_in_view = pause.is_in_view;
    let offscreen = offscreen_attribute_of(is_in_view());
    rsx! {
        div { id: pause.region_id, "data-offscreen": offscreen, class,
            {children}
        }
    }
}
