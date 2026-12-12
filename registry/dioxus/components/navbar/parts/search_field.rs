use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::ui::input::Input;

fn end_padding_of(has_end: bool) -> &'static str {
    if has_end {
        return "pe-10";
    }
    ""
}

/// A search input with a magnifier at its start and, when given, a control
/// at its end.
#[component]
pub fn SearchField(
    end: Option<Element>,
    #[props(into)] class: Option<String>,
    #[props(into)] container_class: Option<String>,
) -> Element {
    let has_end = end.is_some();
    let caller_container_classes = container_class.unwrap_or_default();
    let container_classes = cn(&["relative", &caller_container_classes]);
    let caller_classes = class.unwrap_or_default();
    let input_classes = cn(&["peer ps-8", end_padding_of(has_end), &caller_classes]);
    rsx! {
        div { class: container_classes,
            Input {
                class: input_classes,
                r#type: "search",
                placeholder: "Search…",
                aria_label: "Search",
            }
            span {
                "aria-hidden": "true",
                class: "text-muted-foreground/80 pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 peer-disabled:opacity-50",
                SearchIcon { class: "size-4" }
            }
            if let Some(end) = end {
                span { class: "absolute inset-y-0 end-0 flex items-center pe-1.5", {end} }
            }
        }
    }
}
