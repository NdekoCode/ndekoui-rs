use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::data::{QuotePart, Slide};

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

/// The person sits at the foot of the tallest slide, so their line stays put from one quote to the
/// next.
#[component]
pub fn QuoteSlide(slide: &'static Slide) -> impl IntoView {
    let person = &slide.person;
    let parts = slide.parts.iter().map(part_view_of);
    let parts = parts.collect_view();
    view! {
        <figure class="flex h-full flex-col justify-between gap-8">
            <blockquote class="text-lg leading-8 font-medium text-pretty @2xl:text-2xl @2xl:leading-9">
                <p>{parts}</p>
            </blockquote>
            <figcaption class="flex items-center gap-3">
                <Avatar seed=person.name class="size-10" />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-sm font-medium">{person.name}</span>
                    <span class="text-muted-foreground truncate text-[13px]">
                        {person.role} ", " {person.company}
                    </span>
                </span>
                <CompanyMark seed=person.company.to_string() size=CompanyMarkSize::Lg />
            </figcaption>
        </figure>
    }
}
