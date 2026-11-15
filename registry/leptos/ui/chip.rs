use leptos::prelude::*;
use ndekoui_leptos::cn;

const DEFAULT_CHIP_COLOR: &str = "var(--primary)";

const CHIP: &str = "chip-3d inline-flex h-5 w-fit shrink-0 items-center gap-1 rounded-md px-1.5 text-xs font-medium whitespace-nowrap [&_svg:not([class*='size-'])]:size-3";

/// A 3D label in any colour, for assigned values. Its other attributes
/// reach the `<span>` through `attr:`.
#[component]
pub fn Chip(
    /// Any CSS colour: a token such as `var(--success)` or a colour coming
    /// from your data.
    #[prop(into, optional)]
    color: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let chip_color = move || {
        let given = color.get();
        given.unwrap_or_else(|| DEFAULT_CHIP_COLOR.to_string())
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CHIP, &caller_classes])
    };

    view! {
        <span data-slot="chip" style=("--chip", chip_color) class=classes>
            {children()}
        </span>
    }
}
