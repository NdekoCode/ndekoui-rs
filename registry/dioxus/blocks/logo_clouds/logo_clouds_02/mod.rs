pub mod data;
pub mod mark_shape;

use dioxus::prelude::*;

use self::data::{MARKS, SECTION};
use self::mark_shape::MarkShape;

/// A short line on the left and six drawn marks with fictional names in one
/// row, two columns on phones.
#[component]
pub fn LogoClouds02() -> Element {
    rsx! {
        section { class: "px-4 py-12 sm:px-6 sm:py-16 lg:px-8",
            div { class: "mx-auto flex max-w-6xl flex-col gap-6",
                div { class: "grid gap-8 lg:grid-cols-[13rem_minmax(0,1fr)] lg:items-center lg:gap-12",
                    h2 { class: "text-sm font-medium text-balance", "{SECTION.title}" }
                    ul { class: "grid grid-cols-2 gap-x-6 gap-y-8 sm:grid-cols-3 lg:flex lg:items-center lg:justify-between",
                        for mark in MARKS.iter() {
                            li {
                                key: "{mark.name}",
                                class: "text-foreground/55 flex items-center gap-2",
                                MarkShape { shape: mark.shape }
                                span { class: "text-sm font-semibold whitespace-nowrap",
                                    "{mark.name}"
                                }
                            }
                        }
                    }
                }
                p { class: "text-muted-foreground text-xs", "{SECTION.note}" }
            }
        }
    }
}
