use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};

use super::data::handle_of;

const CARD: &str = "bg-card hairline-ring ring-border w-full max-w-xs overflow-hidden rounded-xl p-6 shadow-md shadow-black/5";

const LINE: &str = "bg-foreground/[0.07] block h-3 rounded-full";

const ARRIVE: &str = "transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0 motion-reduce:starting:translate-y-0";

#[component]
pub fn ProfileCard(
    name: Signal<String>,
    headline: Signal<String>,
    topics: Signal<Vec<&'static str>>,
) -> Element {
    let shown_name = name.read().trim().to_string();
    let shown_headline = headline.read().trim().to_string();
    let handle = handle_of(&shown_name);
    let has_name = !shown_name.is_empty();
    let has_headline = !shown_headline.is_empty();
    let has_topics = !topics.read().is_empty();
    rsx! {
        div { class: CARD,
            div { class: "flex flex-col items-center gap-4 text-center",
                if has_name {
                    Avatar { seed: shown_name.clone(), class: "size-20" }
                } else {
                    span { class: "bg-foreground/[0.06] size-20 rounded-full" }
                }
                div { class: "flex min-h-11 w-full flex-col items-center justify-center gap-1.5",
                    if has_name {
                        p { class: ARRIVE,
                            span { class: "block max-w-60 truncate text-base font-semibold", "{shown_name}" }
                            span { class: "text-muted-foreground block max-w-60 truncate text-xs", "@{handle}" }
                        }
                    } else {
                        span { class: LINE, style: "width:55%" }
                        span { class: LINE, style: "width:35%" }
                    }
                }
                div { class: "flex min-h-10 w-full flex-col items-center justify-center gap-1.5",
                    if has_headline {
                        p { class: "w-full text-[13px] text-pretty break-words", "{shown_headline}" }
                    } else {
                        span { class: LINE, style: "width:85%" }
                        span { class: LINE, style: "width:60%" }
                    }
                }
                div { class: "flex min-h-6 flex-wrap justify-center gap-1.5",
                    if has_topics {
                        for topic in topics() {
                            span { key: "{topic}", class: ARRIVE,
                                Badge { variant: BadgeVariant::Secondary, "{topic}" }
                            }
                        }
                    } else {
                        span { class: "bg-foreground/[0.07] h-5 w-14 rounded-full" }
                        span { class: "bg-foreground/[0.07] h-5 w-18 rounded-full" }
                    }
                }
            }
        }
    }
}
