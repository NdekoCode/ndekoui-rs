use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::LoaderIcon;

const SPINNER: &str = "text-muted-foreground inline-flex";

/// A small turning loader that screen readers announce as a status. Its
/// other attributes reach the `<span>` through `attributes`.
#[component]
pub fn Spinner(
    #[props(into)] class: Option<String>,
    /// What screen readers hear, `Loading` by default.
    #[props(into, default = "Loading".to_string())]
    label: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SPINNER, &caller_classes]);

    rsx! {
        span {
            "data-slot": "spinner",
            role: "status",
            "aria-label": label,
            class: classes,
            ..attributes,
            LoaderIcon { class: "size-4 animate-spin" }
        }
    }
}
