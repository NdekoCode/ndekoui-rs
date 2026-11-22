use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A disabled first option asks for a choice until one is made.
#[component]
pub fn Select02() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Team size" }
            SelectNative { id: "{id}",
                option { value: "", disabled: true, selected: true, "Pick a team size" }
                option { value: "small", "1 to 5 people" }
                option { value: "medium", "6 to 10 people" }
                option { value: "large", "More than 10 people" }
            }
        }
    }
}
