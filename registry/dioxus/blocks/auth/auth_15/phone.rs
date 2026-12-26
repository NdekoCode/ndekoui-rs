use dioxus::prelude::*;

const FRAME: &str = "bg-foreground/[0.08] hairline-ring ring-foreground/15 w-full max-w-[19.5rem] rounded-[2.75rem] p-2 transition-opacity duration-200";

const GLASS: &str =
    "bg-background relative flex h-[38rem] flex-col overflow-hidden rounded-[2.25rem]";

#[component]
pub fn Phone(label: &'static str, class: &'static str, children: Element) -> Element {
    rsx! {
        section { aria_label: label, class,
            div { class: FRAME,
                div { class: GLASS,
                    div { "aria-hidden": "true", class: "flex items-center justify-between px-7 pt-4 pb-2 text-xs font-medium tabular-nums",
                        span { "9:41" }
                        span { class: "bg-foreground h-5 w-16 rounded-full" }
                        span { class: "border-foreground/50 h-2.5 w-5 rounded-[3px] border" }
                    }
                    div { class: "flex min-h-0 flex-1 flex-col px-6 pt-4 pb-6", {children} }
                    span { "aria-hidden": "true", class: "bg-foreground/30 absolute bottom-2 left-1/2 h-1 w-24 -translate-x-1/2 rounded-full" }
                }
            }
        }
    }
}
