use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const SKELETON: &str = "bg-foreground/[0.06] animate-pulse rounded-md";

#[component]
pub fn Skeleton(
    #[props(into)] class: Option<String>,
    #[props(default = true)] aria_hidden: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SKELETON, &caller_classes]);
    let hidden = aria_hidden.to_string();

    rsx! {
        div {
            "data-slot": "skeleton",
            "aria-hidden": hidden,
            class: classes,
            ..attributes,
            {children}
        }
    }
}
