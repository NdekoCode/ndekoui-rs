use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const SKELETON: &str = "bg-foreground/[0.06] animate-pulse rounded-md";

/// A light placeholder while content loads, hidden from screen readers.
/// Its other attributes reach the `<div>` through `attributes`.
#[component]
pub fn Skeleton(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SKELETON, &caller_classes]);

    rsx! {
        div {
            "data-slot": "skeleton",
            "aria-hidden": "true",
            class: classes,
            ..attributes,
            {children}
        }
    }
}
