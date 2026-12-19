use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::company_mark::CompanyMark;

use super::data::{Quote, QuotePart, ThemeChoice};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Emphasis {
    Even,
    Marked,
    Quiet,
}

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex flex-col gap-5 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BLOCKQUOTE: &str = "text-sm leading-6 text-pretty transition-colors duration-300";

/// A flat tint drawn as an image, so its size can grow from the start of the phrase on every line
/// it wraps to. The browser paints a mark yellow by default: its own colour is cleared.
const PHRASE: &str = "from-primary/15 to-primary/15 -mx-0.5 rounded-[3px] bg-transparent bg-linear-to-r bg-no-repeat box-decoration-clone px-0.5 font-medium transition-[background-size,color] duration-500 ease-(--ease-out-strong) motion-reduce:transition-colors";

/// Quotes are static: two are the same when they are the same one.
impl PartialEq for Quote {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn emphasis_of(quote: &Quote, theme: ThemeChoice) -> Emphasis {
    let ThemeChoice::Theme(theme_id) = theme else {
        return Emphasis::Even;
    };
    if quote.theme == theme_id {
        return Emphasis::Marked;
    }
    Emphasis::Quiet
}

fn text_class_of(emphasis: Emphasis) -> &'static str {
    match emphasis {
        Emphasis::Even | Emphasis::Marked => "text-foreground",
        Emphasis::Quiet => "text-muted-foreground",
    }
}

fn phrase_class_of(emphasis: Emphasis) -> &'static str {
    match emphasis {
        Emphasis::Even => "text-primary-ink [background-size:0%_100%]",
        Emphasis::Marked => "text-primary-ink [background-size:100%_100%]",
        Emphasis::Quiet => "text-muted-foreground [background-size:0%_100%]",
    }
}

fn part_view_of(part: &'static QuotePart, emphasis: Emphasis) -> Element {
    match part {
        QuotePart::Phrase(text) => {
            let look = phrase_class_of(emphasis);
            let class = cn(&[PHRASE, look]);
            rsx! {
                mark { class, "{text}" }
            }
        }
        QuotePart::Brand { brand, text } => rsx! {
            span { class: "whitespace-nowrap",
                BrandTile {
                    brand: *brand,
                    size: BrandTileSize::Sm,
                    class: "me-1 align-[-3px]",
                }
                "{text}"
            }
        },
        QuotePart::Text(text) => rsx! { "{text}" },
    }
}

/// One quote: its words, the phrase its theme lights, and who said it.
#[component]
pub fn QuoteCard(quote: &'static Quote, theme: ThemeChoice) -> Element {
    let emphasis = emphasis_of(quote, theme);
    let person = &quote.person;
    let tone = text_class_of(emphasis);
    let blockquote_class = cn(&[BLOCKQUOTE, tone]);
    rsx! {
        figure { class: CARD,
            blockquote { class: blockquote_class,
                p {
                    for part in quote.parts.iter() {
                        {part_view_of(part, emphasis)}
                    }
                }
            }
            figcaption { class: "flex items-center gap-3",
                Avatar { seed: person.name }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] font-medium", "{person.name}" }
                    span { class: "text-muted-foreground truncate text-xs",
                        "{person.role}, {person.company}"
                    }
                }
                CompanyMark { seed: person.company }
            }
        }
    }
}
