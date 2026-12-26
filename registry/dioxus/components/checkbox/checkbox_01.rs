use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

#[component]
pub fn Checkbox01() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex items-center gap-2",
            Checkbox { id: "{id}" }
            Label { r#for: "{id}", "Remember me" }
        }
    }
}
