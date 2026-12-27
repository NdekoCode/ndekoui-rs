use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::ui::input::Input;

const ROW: &str = "flex flex-wrap items-center gap-x-4 gap-y-3 py-4 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1.5 starting:opacity-0 motion-reduce:starting:translate-y-0";

#[component]
pub fn Panel(children: Element) -> Element {
    rsx! {
        section { class: "bg-card hairline-ring ring-border rounded-xl p-5", {children} }
    }
}

#[component]
pub fn RowPanel(label: &'static str, children: Element) -> Element {
    rsx! {
        ul {
            aria_label: label,
            class: "bg-card hairline-ring ring-border hairline-divide-y divide-border rounded-xl px-5",
            {children}
        }
    }
}

#[component]
pub fn PanelRow(
    lead: Element,
    #[props(into)] title: String,
    #[props(into)] line: String,
    badge: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        li { class: ROW,
            {lead}
            div { class: "min-w-0 flex-1 basis-48",
                div { class: "flex items-center gap-2",
                    p { class: "truncate text-[13px] font-medium", "{title}" }
                    {badge}
                }
                p { class: "text-muted-foreground text-xs text-pretty break-words", "{line}" }
            }
            {children}
        }
    }
}

#[component]
pub fn RowMark(children: Element) -> Element {
    rsx! {
        span { "aria-hidden": "true", class: "keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg",
            {children}
        }
    }
}

#[component]
pub fn SearchBox(label: &'static str, mut value: Signal<String>) -> Element {
    rsx! {
        div { class: "relative min-w-0 flex-1 basis-48",
            SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
            Input {
                r#type: "search",
                aria_label: label,
                placeholder: label,
                value: value(),
                on_value_change: move |next: String| value.set(next),
                class: "ps-8",
            }
        }
    }
}
