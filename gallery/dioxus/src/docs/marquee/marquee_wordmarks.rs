//! The wordmarks of ndekoui's Marquee page, as
//! `app/docs/marquee/marquee-wordmarks.tsx` draws them.

use dioxus::prelude::*;

use crate::components::core::marquee::Marquee;

struct Wordmark {
    name: &'static str,
    mark: &'static str,
}

const WORDMARKS: [Wordmark; 7] = [
    Wordmark {
        name: "Larkspur",
        mark: "size-4 rounded-full bg-current",
    },
    Wordmark {
        name: "Oakbridge",
        mark: "size-4 rounded-[4px] bg-current",
    },
    Wordmark {
        name: "Sundial",
        mark: "size-4 rounded-full hairline-ring ring-current",
    },
    Wordmark {
        name: "Kestrel",
        mark: "size-3.5 rotate-45 rounded-[3px] bg-current",
    },
    Wordmark {
        name: "Fernwick",
        mark: "h-4 w-2.5 rounded-full bg-current",
    },
    Wordmark {
        name: "Pinecrest",
        mark: "h-4 w-1.5 rounded-full bg-current",
    },
    Wordmark {
        name: "Marrow & Co",
        mark: "size-4 rounded-sm hairline-ring ring-current",
    },
];

fn wordmark_item(wordmark: Wordmark) -> Element {
    rsx! {
        div {
            key: "{wordmark.name}",
            class: "flex items-center gap-2",
            span {
                "aria-hidden": "true",
                class: wordmark.mark,
            }
            span {
                class: "text-xl font-semibold whitespace-nowrap",
                {wordmark.name}
            }
        }
    }
}

#[component]
pub fn MarqueeWordmarks() -> Element {
    rsx! {
        Marquee {
            gap: 48.0,
            class: "text-muted-foreground w-full py-10",
            {WORDMARKS.into_iter().map(wordmark_item)}
        }
    }
}
