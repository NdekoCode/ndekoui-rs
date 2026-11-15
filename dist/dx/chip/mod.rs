use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const DEFAULT_CHIP_COLOR: &str = "var(--primary)";

const CHIP: &str = "chip-3d inline-flex h-5 w-fit shrink-0 items-center gap-1 rounded-md px-1.5 text-xs font-medium whitespace-nowrap [&_svg:not([class*='size-'])]:size-3";

/// A 3D label in any colour, for assigned values. Its other attributes
/// reach the `<span>` through `attributes`.
#[component]
pub fn Chip(
    /// Any CSS colour: a token such as `var(--success)` or a colour coming
    /// from your data.
    #[props(into)]
    color: Option<String>,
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
