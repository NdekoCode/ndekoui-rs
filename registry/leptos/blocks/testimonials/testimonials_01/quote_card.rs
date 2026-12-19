use leptos::prelude::*;
use ndekoui_leptos::cn;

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

fn part_view_of(part: &'static QuotePart, emphasis: Memo<Emphasis>) -> AnyView {
    match part {
        QuotePart::Phrase(text) => {
            let class = move || {
                let look = phrase_class_of(emphasis.get());
                cn(&[PHRASE, look])
            };
            view! { <mark class=class>{*text}</mark> }.into_any()
        }
        QuotePart::Brand { brand, text } => view! {
            <span class="whitespace-nowrap">
                <BrandTile brand=*brand size=BrandTileSize::Sm class="me-1 align-[-3px]" />
                {*text}
            </span>
        }
        .into_any(),
        QuotePart::Text(text) => (*text).into_any(),
    }
}

/// One quote: its words, the phrase its theme lights, and who said it.
#[component]
pub fn QuoteCard(quote: &'static Quote, #[prop(into)] theme: Signal<ThemeChoice>) -> impl IntoView {
    let emphasis = Memo::new(move |_| emphasis_of(quote, theme.get()));
    let person = &quote.person;
    let blockquote_class = move || {
        let tone = text_class_of(emphasis.get());
        cn(&[BLOCKQUOTE, tone])
    };
    let parts = quote.parts.iter().map(|part| part_view_of(part, emphasis));
    let parts = parts.collect_view();
    view! {
        <figure class=CARD>
            <blockquote class=blockquote_class>
                <p>{parts}</p>
            </blockquote>
            <figcaption class="flex items-center gap-3">
                <Avatar seed=person.name />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] font-medium">{person.name}</span>
                    <span class="text-muted-foreground truncate text-xs">
                        {person.role} ", " {person.company}
                    </span>
                </span>
                <CompanyMark seed=person.company.to_string() />
            </figcaption>
        </figure>
    }
}
