use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;

/// A round avatar: a gradient drawn from the name, covered by the photo when
/// there is one.
#[component]
pub fn Avatar01() -> Element {
    rsx! {
        Avatar { seed: "Kelly King", role: "img", aria_label: "Kelly King" }
    }
}
