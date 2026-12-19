use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::data::{QuotePart, Slide};

/// Slides are static: two are the same when they are the same one.
impl PartialEq for Slide {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn part_view_of(part: &'static QuotePart) -> Element {
    match part {
        QuotePart::Brand { brand, text } => rsx! {
            span { class: "whitespace-nowrap",
                BrandTile {
                    brand: *brand,
                    size: BrandTileSize::Md,
                    class: "me-1.5 align-[-0.15em]",
                }
                "{text}"
            }
        },
        QuotePart::Text(text) => rsx! { "{text}" },
    }
}

/// The person sits at the foot of the tallest slide, so their line stays put from one quote to the
/// next.
#[component]
pub fn QuoteSlide(slide: &'static Slide) -> Element {
    let person = &slide.person;
    rsx! {
        figure { class: "flex h-full flex-col justify-between gap-8",
            blockquote { class: "text-lg leading-8 font-medium text-pretty @2xl:text-2xl @2xl:leading-9",
                p {
                    for part in slide.parts.iter() {
                        {part_view_of(part)}
                    }
                }
            }
            figcaption { class: "flex items-center gap-3",
                Avatar { seed: person.name, class: "size-10" }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-sm font-medium", "{person.name}" }
                    span { class: "text-muted-foreground truncate text-[13px]",
                        "{person.role}, {person.company}"
                    }
                }
                CompanyMark { seed: person.company, size: CompanyMarkSize::Lg }
            }
        }
    }
}
