use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const SHELL: &str = "flex w-full flex-col items-center justify-center gap-4 px-6 py-10 text-center";

const ICON_TILE: &str = "bg-foreground/[0.05] text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-xl [&_svg:not([class*='size-'])]:size-5";

const ACTIONS: &str = "flex flex-wrap items-center justify-center gap-2";

#[component]
pub fn EmptyState(
    #[props(into)] title: String,
    #[props(into)] description: Option<String>,
    icon: Option<Element>,
    #[props(into)] class: Option<String>,
    children: Option<Element>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SHELL, &caller_classes]);
    rsx! {
        div { "data-slot": "empty-state", class: classes,
            if let Some(icon) = icon {
                span { "aria-hidden": "true", class: ICON_TILE, {icon} }
            }
            div { class: "flex max-w-xs flex-col gap-1",
                p { class: "text-sm font-medium text-balance", "{title}" }
                if let Some(description) = description {
                    p { class: "text-muted-foreground text-[13px] text-pretty", "{description}" }
                }
            }
            if let Some(children) = children {
                div { class: ACTIONS, {children} }
            }
        }
    }
}
