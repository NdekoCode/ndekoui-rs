use dioxus::prelude::*;

use crate::components::ui::copy_button::CopyButton;

/// The command that installs the product, on one line, with a button that
/// copies it.
#[component]
pub fn InstallChip(command: &'static str) -> Element {
    rsx! {
        div { class: "bg-foreground/[0.04] inline-flex h-9 max-w-full items-center gap-2 rounded-full ps-3.5 pe-1.5 font-mono text-[13px]",
            span {
                aria_hidden: "true",
                class: "text-muted-foreground select-none",
                "$"
            }
            code { class: "min-w-0 truncate", "{command}" }
            CopyButton {
                text: command,
                label: "Copy the install command",
                class: "rounded-full",
            }
        }
    }
}
