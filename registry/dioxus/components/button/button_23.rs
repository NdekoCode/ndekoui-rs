use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn menu_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

/// Three lines that fold into a cross when the menu opens.
#[component]
pub fn Button23() -> Element {
    let mut is_open = use_signal(|| false);
    let aria_label = menu_label_of(is_open());
    let toggle_menu = move |_| is_open.toggle();
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Icon,
            onclick: toggle_menu,
            aria_expanded: "{is_open()}",
            aria_label: "{aria_label}",
            svg {
                width: "16",
                height: "16",
                "viewBox": "0 0 24 24",
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "1.75",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                "aria-hidden": "true",
                path {
                    "d": "M4 12L20 12",
                    class: "origin-center -translate-y-[7px] transition-[translate,rotate] duration-300 ease-(--ease-out-strong) group-aria-expanded/button:translate-x-0 group-aria-expanded/button:translate-y-0 group-aria-expanded/button:rotate-[315deg]",
                }
                path {
                    "d": "M4 12H20",
                    class: "origin-center transition-[rotate] duration-300 ease-(--ease-out-strong) group-aria-expanded/button:rotate-45",
                }
                path {
                    "d": "M4 12H20",
                    class: "origin-center translate-y-[7px] transition-[translate,rotate] duration-300 ease-(--ease-out-strong) group-aria-expanded/button:translate-y-0 group-aria-expanded/button:rotate-[135deg]",
                }
            }
        }
    }
}
