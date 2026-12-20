use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::animated_size::AnimatedSize;

fn chevron_class_of(is_open: bool) -> String {
    let is_closed = !is_open;
    let closed_class = is_closed.then_some("-rotate-90");
    let closed_classes = closed_class.unwrap_or_default();
    cn(&[
        "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)",
        closed_classes,
    ])
}

/// A section of the side rail, folded or unfolded from its title.
#[component]
pub fn RailSection(title: &'static str, children: Element) -> Element {
    let mut is_open = use_signal(|| true);
    let content_id = use_id();
    let is_expanded = is_open();
    let toggle = move |_: MouseEvent| {
        let was_open = *is_open.peek();
        is_open.set(!was_open);
    };
    rsx! {
        section { class: "hairline-b border-border py-3 @5xl:px-5",
            button {
                r#type: "button",
                aria_expanded: "{is_expanded}",
                aria_controls: "{content_id}",
                onclick: toggle,
                class: "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex h-7 w-full cursor-pointer items-center justify-between rounded-md text-xs font-medium outline-none focus-visible:ring-[3px]",
                "{title}"
                ChevronDownIcon { class: chevron_class_of(is_expanded) }
            }
            AnimatedSize {
                div { id: content_id.clone(),
                    if is_expanded {
                        div { class: "pt-1 pb-1", {children} }
                    }
                }
            }
        }
    }
}
