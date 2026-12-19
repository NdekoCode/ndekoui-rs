use leptos::prelude::*;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{QuotePart, Story};

fn part_view_of(part: &'static QuotePart) -> AnyView {
    match part {
        QuotePart::Brand { brand, text } => view! {
            <span class="whitespace-nowrap">
                <BrandTile brand=*brand size=BrandTileSize::Md class="me-1.5 align-[-0.15em]" />
                {*text}
            </span>
        }
        .into_any(),
        QuotePart::Text(text) => (*text).into_any(),
    }
}

/// A customer's story in their words, with who they are below it.
#[component]
pub fn StoryQuote(story: &'static Story) -> impl IntoView {
    let person = &story.person;
    let parts = story.parts.iter().map(part_view_of);
    let parts = parts.collect_view();
    view! {
        <figure class="flex flex-col gap-6">
            <blockquote class="text-xl leading-snug font-medium text-pretty @4xl:text-[1.75rem] @4xl:leading-[1.3]">
                <p>{parts}</p>
            </blockquote>
            <figcaption class="flex flex-col gap-0.5">
                <span class="text-sm font-medium">{person.name}</span>
                <span class="text-muted-foreground text-[13px]">
                    {person.role} ", " {person.company}
                </span>
            </figcaption>
        </figure>
    }
}
