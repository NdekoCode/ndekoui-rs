use dioxus::prelude::*;

use super::data::PerkId;

/// The line mark of a perk: a price tag, a speech bubble or a stack of
/// coins.
#[component]
pub fn PerkMark(perk: PerkId, class: &'static str) -> Element {
    match perk {
        PerkId::Price => rsx! {
            svg {
                "aria-hidden": "true",
                "viewBox": "0 0 24 24",
                "focusable": "false",
                class,
                path {
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "1.75",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "d": "M3.5 12.2V5.5a2 2 0 0 1 2-2h6.7a2 2 0 0 1 1.4.6l6.3 6.3a2 2 0 0 1 0 2.8l-6.7 6.7a2 2 0 0 1-2.8 0l-6.3-6.3a2 2 0 0 1-.6-1.4Z",
                }
                circle {
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "1.75",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "cx": "8.2",
                    "cy": "8.2",
                    "r": "1.3",
                }
                path {
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "1.75",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "d": "m11 14 3-3",
                }
            }
        },
        PerkId::Call => rsx! {
            svg {
                "aria-hidden": "true",
                "viewBox": "0 0 24 24",
                "focusable": "false",
                class,
                path {
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "1.75",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "d": "M20 11.5a7.5 7.5 0 0 1-11 6.6L4 19.5l1.4-4.4A7.5 7.5 0 1 1 20 11.5Z",
                }
                path {
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "1.75",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "d": "M9 11.5h.01M12.5 11.5h.01M16 11.5h.01",
                }
            }
        },
        PerkId::Credits => rsx! {
            svg {
                "aria-hidden": "true",
                "viewBox": "0 0 24 24",
                "focusable": "false",
                class,
                ellipse {
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "1.75",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "cx": "12",
                    "cy": "6.5",
                    "rx": "6.5",
                    "ry": "2.8",
                }
                path {
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "1.75",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "d": "M5.5 6.5v5.2c0 1.5 2.9 2.8 6.5 2.8s6.5-1.3 6.5-2.8V6.5",
                }
                path {
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "1.75",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "d": "M5.5 11.7v5.1c0 1.5 2.9 2.7 6.5 2.7s6.5-1.2 6.5-2.7v-5.1",
                }
            }
        },
    }
}
