use dioxus::prelude::*;

use crate::components::ui::settle::Settle;

/// A section's content that settles in, item after item, the first time it
/// comes on screen.
#[component]
pub fn Reveal(class: &'static str, group_class: &'static str, children: Element) -> Element {
    let mut is_seen = use_signal(|| false);
    rsx! {
        div {
            class,
            onvisible: move |event| {
                let is_on_screen = event.is_intersecting().unwrap_or_default();
                if is_on_screen {
                    is_seen.set(true);
                }
            },
            Settle { is_shown: is_seen(), class: group_class, {children} }
        }
    }
}
