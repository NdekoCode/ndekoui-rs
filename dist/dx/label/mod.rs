use dioxus::prelude::*;
use ndekoui_dioxus::cn;

pub const LABEL_RECIPE: &str = "flex select-none items-center gap-2 text-[13px] font-medium leading-none text-foreground peer-disabled:cursor-not-allowed peer-disabled:opacity-50 peer-data-disabled:cursor-not-allowed peer-data-disabled:opacity-50 group-data-disabled:pointer-events-none group-data-disabled:opacity-50";

#[component]
pub fn Label(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes, extends = label)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LABEL_RECIPE, &caller_classes]);

    rsx! {
        label {
            "data-slot": "label",
            class: classes,
            ..attributes,
            {children}
        }
    }
}
