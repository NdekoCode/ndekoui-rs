use dioxus::prelude::*;
use ndekoui_dioxus::cn;

/// The mark of Fernhollow, the product the section belongs to.
#[component]
pub fn FernhollowMark(class: &'static str) -> Element {
    let classes = cn(&["size-6 shrink-0", class]);

    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "fill": "currentColor",
            "aria-hidden": "true",
            "focusable": "false",
            class: classes,
            path {
                "d": "M12 20V5",
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "1.75",
                "stroke-linecap": "round",
            }
            path { "d": "M12 16.2Q7.6 16.4 5.2 12.6Q9.7 12.3 12 16.2Z" }
            path { "d": "M12 13.2Q16.4 13.4 18.8 9.6Q14.3 9.3 12 13.2Z" }
            path { "d": "M12 10.2Q8.7 10.3 6.9 6.9Q10.3 6.7 12 10.2Z" }
            path { "d": "M12 7.2Q14.9 7.3 16.3 3.9Q13.3 3.8 12 7.2Z" }
        }
    }
}
