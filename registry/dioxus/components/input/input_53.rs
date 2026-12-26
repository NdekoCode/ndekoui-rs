use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

#[component]
pub fn Input53() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Account ID" }
            Input {
                class: "read-only:bg-foreground/[0.04] dark:read-only:bg-foreground/[0.02] read-only:shadow-none",
                default_value: "acct_8f3k2m9q",
                readonly: true,
            }
        }
    }
}
