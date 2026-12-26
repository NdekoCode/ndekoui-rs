use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::LoaderIcon;

const SPINNER: &str = "text-muted-foreground inline-flex";

#[component]
pub fn Spinner(
    #[props(into)] class: Option<String>,
    #[props(into, default = "Loading".to_string())] label: String,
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
