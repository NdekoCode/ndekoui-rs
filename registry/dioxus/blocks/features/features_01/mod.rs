pub mod data;
pub mod feature_media;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronRightIcon, IconProps};

use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{ROWS, SECTION};
use self::feature_media::FeatureMedia;

fn is_media_first(index: i32) -> bool {
    index % 2 == 1
}

/// `class` when `is_set`, else nothing, as `is_set && class` gives `cn`.
fn class_when(is_set: bool, class: &'static str) -> &'static str {
    if is_set {
        return class;
    }
    ""
}

/// Three rows that swap sides on wide screens, each pairing a short text with
/// an invoice, a reminder list or a payment list drawn from primitives.
#[component]
pub fn Features01() -> Element {
    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto flex max-w-6xl flex-col gap-14 sm:gap-20",
                div { class: "flex max-w-2xl flex-col gap-3",
                    h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "{SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{SECTION.description}" }
                }
                ul { class: "flex flex-col gap-16 sm:gap-24",
                    for (index, row) in (0..).zip(ROWS.iter()) {
                        li {
                            key: "{index}",
                            class: "grid items-center gap-8 lg:grid-cols-2 lg:gap-16",
                            div { class: "flex flex-col items-start gap-4",
                                span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                                    {(row.icon)(IconProps::default())}
                                }
                                h3 { class: "text-xl font-semibold text-balance", "{row.title}" }
                                p { class: "text-muted-foreground max-w-md text-sm leading-relaxed text-pretty",
                                    "{row.description}"
                                }
                                Button {
                                    variant: ButtonVariant::Link,
                                    class: "h-auto px-0",
                                    href: "#",
                                    "{row.link_label}"
                                    ChevronRightIcon { class: "size-3.5" }
                                }
                            }
                            div { class: cn(&[class_when(is_media_first(index), "lg:order-first")]),
                                FeatureMedia { id: row.id }
                            }
                        }
                    }
                }
            }
        }
    }
}
