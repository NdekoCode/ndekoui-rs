use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;

#[component]
pub fn Avatar01() -> Element {
    rsx! {
        Avatar { seed: "Kelly King", role: "img", aria_label: "Kelly King" }
    }
}
