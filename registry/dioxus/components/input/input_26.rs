use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, SearchIcon};

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const FIELD_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute inset-y-0 end-1 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

/// A search icon before the query and a submit arrow after it.
#[component]
pub fn Input26() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Search" }
            div { class: "relative",
                Input {
                    class: "peer ps-8 pe-8",
                    r#type: "search",
                    placeholder: "Search projects",
                }
                span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center peer-disabled:opacity-50",
                    SearchIcon { class: "size-4" }
                }
                button {
                    r#type: "submit",
                    class: FIELD_BUTTON,
                    aria_label: "Search",
                    ArrowRightIcon { class: "size-4" }
                }
            }
        }
    }
}
