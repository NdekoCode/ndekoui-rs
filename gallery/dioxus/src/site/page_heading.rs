use dioxus::prelude::*;

use crate::home::section_heading::{SECTION_TITLE, TwoTone};

#[component]
pub fn PageHeading(
    #[props(into)] title: String,
    #[props(into)] lead: String,
    #[props(into)] description: String,
    title_chip: Option<Element>,
    action: Option<Element>,
) -> Element {
    rsx! {
        header { class: "flex flex-wrap items-end justify-between gap-x-10 gap-y-6 px-5",
            div { class: "flex max-w-2xl flex-col gap-3",
                h1 { class: SECTION_TITLE, "{title} ", {title_chip} }
                TwoTone { lead, text: description }
            }
            {action}
        }
    }
}

#[component]
pub fn GroupHeading(
    #[props(into)] id: String,
    title: &'static str,
    description: &'static str,
) -> Element {
    rsx! {
        div { class: "flex max-w-2xl flex-col gap-1 px-5",
            h2 { id, class: "scroll-mt-36 text-xl font-semibold tracking-[-0.02em] sm:text-2xl",
                "{title}"
            }
            p { class: "text-muted-foreground text-sm text-pretty", "{description}" }
        }
    }
}
