//! A value to paste somewhere else, on one line, with the button that copies
//! it, as `app/mcp/_components/copy-field.tsx` draws it.

use dioxus::prelude::*;

use super::copy_button::CopyButton;

#[component]
pub fn CopyField(#[props(into)] value: String, #[props(into)] label: String) -> Element {
    rsx! {
        div { class: "bg-foreground/[0.04] flex min-w-0 items-center gap-2 rounded-lg py-1 ps-3 pe-1",
            code { class: "min-w-0 flex-1 truncate font-mono text-xs", "{value}" }
            CopyButton { value, label }
        }
    }
}
