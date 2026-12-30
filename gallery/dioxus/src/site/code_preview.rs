use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::copy_button::CopyButton;

const SURFACE: &str =
    "dark bg-card text-card-foreground hairline-ring ring-border relative rounded-xl";

#[component]
pub fn CodePreview(
    #[props(into)] code: String,
    #[props(default)] class: &'static str,
    children: Element,
) -> Element {
    let classes = cn(&[SURFACE, class]);
    rsx! {
        div { class: classes,
            div { class: "absolute top-2 right-2 z-10",
                CopyButton { value: code, label: "Copy code" }
            }
            div { class: "max-h-[650px] overflow-auto rounded-[inherit]",
                div { class: "inline-block overflow-x-auto p-4 text-[13px] leading-relaxed [&_pre]:!bg-transparent",
                    {children}
                }
            }
        }
    }
}
