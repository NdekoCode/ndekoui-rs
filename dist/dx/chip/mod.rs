use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const DEFAULT_CHIP_COLOR: &str = "var(--primary)";

const CHIP: &str = "chip-3d inline-flex h-5 w-fit shrink-0 items-center gap-1 rounded-md px-1.5 text-xs font-medium whitespace-nowrap [&_svg:not([class*='size-'])]:size-3";

#[component]
pub fn Chip(
    #[props(into)] color: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let chip_color = color.unwrap_or_else(|| DEFAULT_CHIP_COLOR.to_string());
    let chip_style = format!("--chip:{chip_color}");
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CHIP, &caller_classes]);

    rsx! {
        span {
            "data-slot": "chip",
            style: chip_style,
            class: classes,
            ..attributes,
            {children}
        }
    }
}
