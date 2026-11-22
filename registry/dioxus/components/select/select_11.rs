use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// Options gathered under frontend and backend headings.
#[component]
pub fn Select11() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Technology" }
            SelectNative { id: "{id}",
                optgroup { "label": "Frontend",
                    option { value: "react", "React" }
                    option { value: "vue", "Vue" }
                    option { value: "angular", "Angular" }
                }
                optgroup { "label": "Backend",
                    option { value: "nodejs", "Node.js" }
                    option { value: "python", "Python" }
                    option { value: "java", "Java" }
                }
            }
        }
    }
}
